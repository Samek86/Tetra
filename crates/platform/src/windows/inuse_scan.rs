//! Supplement to the Restart Manager: walk the system handle table and each process's loaded
//! modules, so a folder itself, a child file, or a mapped DLL still names its holder.
//!
//! Adapted from wholock-rs (MIT, Stein Gu) for the scan, path matching, timeouts and process
//! identity, and from filelocksmith-rs (MIT, Caelan Sayler) for the simpler handle walk.
//! See THIRD_PARTY_NOTICES.md.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use windows::Wdk::Foundation::{NtQueryObject, OBJECT_INFORMATION_CLASS};
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows::Win32::Foundation::{DUPLICATE_SAME_ACCESS, HANDLE, UNICODE_STRING};
use windows::Win32::Storage::FileSystem::{FILE_TYPE_DISK, GetFileType};
use windows::Win32::System::ProcessStatus::{EnumProcessModules, GetModuleFileNameExW};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, PROCESS_DUP_HANDLE, PROCESS_QUERY_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};
use windows::core::Owned;

use crate::lock_check::{self, path_matches};
use crate::types::LockHolder;

/// How long one `NtQueryObject` may take before the probe is abandoned.
const PROBE_TIMEOUT: Duration = Duration::from_millis(250);
/// Abandoned probe threads kept at most, so a hung object cannot pile them up.
const MAX_ABANDONED: usize = 8;
/// SystemExtendedHandleInformation.
const SYSTEM_EXTENDED_HANDLE_INFORMATION: SYSTEM_INFORMATION_CLASS = SYSTEM_INFORMATION_CLASS(0x40);
/// ObjectNameInformation.
const OBJECT_NAME_INFORMATION: OBJECT_INFORMATION_CLASS = OBJECT_INFORMATION_CLASS(1);
/// ObjectTypeInformation.
const OBJECT_TYPE_INFORMATION: OBJECT_INFORMATION_CLASS = OBJECT_INFORMATION_CLASS(2);

#[repr(C)]
struct SystemHandleInformationEx {
    number_of_handles: usize,
    _reserved: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SystemHandleTableEntryInfoEx {
    _object: *mut core::ffi::c_void,
    unique_process_id: usize,
    handle_value: usize,
    _granted_access: u32,
    _creator_back_trace_index: u16,
    object_type_index: u16,
    _handle_attributes: u32,
    _reserved: u32,
}

#[repr(C)]
struct ObjectNamePrefix {
    name: UNICODE_STRING,
}

/// Turns on SeDebugPrivilege when the token has it, so more processes can be opened.
pub(crate) fn enable_debug_privilege() {
    use windows::Win32::Foundation::LUID;
    use windows::Win32::Security::{
        AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED,
        TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
    };
    use windows::Win32::System::Threading::OpenProcessToken;
    use windows::core::PCWSTR;

    let mut token = HANDLE::default();
    // SAFETY: GetCurrentProcess is a pseudo handle that must not be closed.
    let current = unsafe { GetCurrentProcess() };
    // SAFETY: current is this process; token is a valid out pointer.
    let opened = unsafe { OpenProcessToken(current, TOKEN_ADJUST_PRIVILEGES, &raw mut token) };
    if opened.is_err() {
        return;
    }
    // SAFETY: OpenProcessToken returned a new handle that only this function holds.
    let token = unsafe { Owned::new(token) };
    let mut luid = LUID::default();
    let name: Vec<u16> = "SeDebugPrivilege\0".encode_utf16().collect();
    // SAFETY: name is NUL-terminated; luid is a valid out pointer.
    let looked =
        unsafe { LookupPrivilegeValueW(PCWSTR::null(), PCWSTR(name.as_ptr()), &raw mut luid) };
    if looked.is_err() {
        return;
    }
    let privileges = TOKEN_PRIVILEGES {
        PrivilegeCount: 1,
        Privileges: [LUID_AND_ATTRIBUTES {
            Luid: luid,
            Attributes: SE_PRIVILEGE_ENABLED,
        }],
    };
    // SAFETY: token is open with TOKEN_ADJUST_PRIVILEGES; privileges is a valid buffer.
    let _ =
        unsafe { AdjustTokenPrivileges(*token, false, Some(&raw const privileges), 0, None, None) };
}

/// Holders found by walking handles and loaded modules for `path`, and whether part of
/// the walk was cut short.
pub(crate) fn scan(path: &Path, files: &[PathBuf], dirs: &[PathBuf]) -> (Vec<LockHolder>, bool) {
    enable_debug_privilege();
    let is_dir = path.is_dir();
    let target = path.to_string_lossy();
    let kernel = kernel_name(path).or_else(|| kernel_target(path));
    let mut found: Vec<LockHolder> = Vec::new();
    let mut incomplete = false;
    match handle_table() {
        Ok(table) => {
            let (holders, cut) = scan_handles(
                &table,
                path,
                &target,
                is_dir,
                kernel.as_deref(),
                files,
                dirs,
            );
            found.extend(holders);
            incomplete |= cut;
        }
        Err(()) => incomplete = true,
    }
    found.extend(scan_modules(path, &target, is_dir, files));
    (lock_check::dedupe_by_pid(found), incomplete)
}

fn scan_handles(
    table: &[SystemHandleTableEntryInfoEx],
    path: &Path,
    target: &str,
    is_dir: bool,
    kernel: Option<&str>,
    files: &[PathBuf],
    dirs: &[PathBuf],
) -> (Vec<LockHolder>, bool) {
    let mut found = Vec::new();
    let mut openable: HashMap<u32, bool> = HashMap::new();
    let mut abandoned = 0usize;
    // Only File objects can hold a path. Probing every handle in the system (tokens,
    // threads, events…) with a thread each would take minutes; the type index of a file
    // handle of our own identifies the File type for this boot.
    let file_type = file_type_index(table);
    for entry in table {
        if file_type.is_some_and(|kind| entry.object_type_index != kind) {
            continue;
        }
        let Ok(pid) = u32::try_from(entry.unique_process_id) else {
            continue;
        };
        if pid == 0 {
            continue;
        }
        let can_open = *openable
            .entry(pid)
            .or_insert_with(|| open_dup(pid).is_some());
        if !can_open {
            continue;
        }
        if abandoned >= MAX_ABANDONED {
            break;
        }
        match probe_handle(pid, entry.handle_value, PROBE_TIMEOUT) {
            Probe::TimedOut => {
                abandoned += 1;
            }
            Probe::Name(name) => {
                if let Some(locked) = matched_path(&name, path, target, is_dir, kernel, files, dirs)
                {
                    found.push(holder_for(pid, locked, entry.handle_value as u64));
                }
            }
            Probe::Skip => {}
        }
    }
    (found, abandoned >= MAX_ABANDONED)
}

/// The object type index of File handles, read from a file handle of our own in `table`.
fn file_type_index(table: &[SystemHandleTableEntryInfoEx]) -> Option<u16> {
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::core::PCWSTR;
    let exe = std::env::current_exe().ok()?;
    let wide = arke_core::wide(&exe);
    // SAFETY: wide is NUL-terminated; attributes-only access with full sharing.
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES::default(),
            None,
        )
    }
    .ok()?;
    // SAFETY: CreateFileW returned a new handle that only this function holds.
    let handle = unsafe { Owned::new(handle) };
    let value = (*handle).0 as usize;
    table
        .iter()
        .find(|entry| {
            entry.unique_process_id == std::process::id() as usize && entry.handle_value == value
        })
        .map(|entry| entry.object_type_index)
}

enum Probe {
    Name(String),
    Skip,
    TimedOut,
}

fn probe_handle(pid: u32, handle_value: usize, timeout: Duration) -> Probe {
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("lock-probe".into())
        .spawn(move || {
            let _ = tx.send(probe_handle_blocking(pid, handle_value));
        });
    if spawned.is_err() {
        return Probe::Skip;
    }
    match rx.recv_timeout(timeout) {
        Ok(Some(name)) => Probe::Name(name),
        Ok(None) => Probe::Skip,
        Err(_) => Probe::TimedOut,
    }
}

fn probe_handle_blocking(pid: u32, handle_value: usize) -> Option<String> {
    let process = open_dup(pid)?;
    let dup = duplicate(*process, handle_value)?;
    if !is_disk_file(*dup) {
        return None;
    }
    object_name(*dup)
}

fn duplicate(process: HANDLE, handle_value: usize) -> Option<Owned<HANDLE>> {
    use windows::Win32::Foundation::DuplicateHandle;
    let mut local = HANDLE::default();
    let source = HANDLE(handle_value as *mut _);
    // SAFETY: GetCurrentProcess is a pseudo handle that must not be closed.
    let current = unsafe { GetCurrentProcess() };
    // SAFETY: process is open with PROCESS_DUP_HANDLE; local is a valid out pointer.
    let ok = unsafe {
        DuplicateHandle(
            process,
            source,
            current,
            &raw mut local,
            0,
            false,
            DUPLICATE_SAME_ACCESS,
        )
    };
    if ok.is_err() || local.is_invalid() {
        return None;
    }
    // SAFETY: DuplicateHandle returned a new handle that only the caller holds.
    Some(unsafe { Owned::new(local) })
}

fn is_disk_file(handle: HANDLE) -> bool {
    // SAFETY: handle is a live duplicated handle.
    let kind = unsafe { GetFileType(handle) };
    if kind != FILE_TYPE_DISK {
        return false;
    }
    object_type(handle).is_some_and(|name| name == "File")
}

fn object_type(handle: HANDLE) -> Option<String> {
    query_object_string(handle, OBJECT_TYPE_INFORMATION)
}

fn object_name(handle: HANDLE) -> Option<String> {
    query_object_string(handle, OBJECT_NAME_INFORMATION)
}

fn query_object_string(handle: HANDLE, class: OBJECT_INFORMATION_CLASS) -> Option<String> {
    let mut buffer = vec![0u8; 1024];
    loop {
        let mut needed = 0u32;
        // SAFETY: handle is live; buffer is writable for its length; needed is a valid out pointer.
        let status = unsafe {
            NtQueryObject(
                Some(handle),
                class,
                Some(buffer.as_mut_ptr().cast()),
                u32::try_from(buffer.len()).unwrap_or(u32::MAX),
                Some(&raw mut needed),
            )
        };
        if status.is_ok() {
            return unicode_from_buffer(&buffer);
        }
        let needed = needed as usize;
        if needed > buffer.len() && needed <= 1024 * 1024 {
            buffer.resize(needed, 0);
            continue;
        }
        return None;
    }
}

fn unicode_from_buffer(buffer: &[u8]) -> Option<String> {
    if buffer.len() < size_of::<ObjectNamePrefix>() {
        return None;
    }
    // SAFETY: NtQueryObject wrote an OBJECT_NAME_INFORMATION / OBJECT_TYPE_INFORMATION whose
    // first field is a UNICODE_STRING pointing into the same buffer. read_unaligned because
    // Vec<u8> may be unaligned for this struct.
    let prefix = unsafe { buffer.as_ptr().cast::<ObjectNamePrefix>().read_unaligned() };
    if prefix.name.Buffer.is_null() || prefix.name.Length == 0 {
        return None;
    }
    // The string must lie inside the buffer the kernel filled; never trust the pointer
    // and length blindly.
    let start = buffer.as_ptr() as usize;
    let at = prefix.name.Buffer.0 as usize;
    let bytes = prefix.name.Length as usize;
    if at < start
        || at
            .checked_add(bytes)
            .is_none_or(|end| end > start + buffer.len())
    {
        return None;
    }
    let len = bytes / size_of::<u16>();
    // SAFETY: Buffer and Length come from NtQueryObject and stay valid while `buffer` lives.
    let wide = unsafe { std::slice::from_raw_parts(prefix.name.Buffer.0, len) };
    Some(String::from_utf16_lossy(wide))
}

fn matched_path(
    name: &str,
    path: &Path,
    target: &str,
    is_dir: bool,
    kernel: Option<&str>,
    files: &[PathBuf],
    dirs: &[PathBuf],
) -> Option<PathBuf> {
    if path_matches(target, name, is_dir) {
        return Some(path.to_path_buf());
    }
    if let Some(kernel) = kernel
        && path_matches(kernel, name, is_dir)
    {
        // Name the child inside the folder, not just the folder itself.
        if is_dir {
            let kernel_norm = lock_check::normalize_path(kernel);
            let name_norm = lock_check::normalize_path(name);
            if name_norm.len() > kernel_norm.len()
                && name_norm.is_char_boundary(kernel_norm.len())
                && name_norm
                    .to_lowercase()
                    .starts_with(&kernel_norm.to_lowercase())
            {
                let rel = name_norm[kernel_norm.len()..].trim_start_matches('\\');
                if !rel.is_empty() && !rel.split('\\').any(|part| part == "..") {
                    return Some(path.join(rel));
                }
            }
        }
        return Some(path.to_path_buf());
    }
    for file in files {
        let shown = file.to_string_lossy();
        if path_matches(&shown, name, false) {
            return Some(file.clone());
        }
    }
    for dir in dirs {
        let shown = dir.to_string_lossy();
        if path_matches(&shown, name, true) {
            return Some(dir.clone());
        }
    }
    // No suffix guessing: `\Device\HarddiskVolume4\WORK\a.txt` is a different drive's
    // file than `C:\WORK\a.txt`, and naming its holder would end an innocent program.
    // Kernel names are matched exactly through `kernel` above.
    None
}

/// Whether handle `value` in `process` still points at `locked` (or inside it, for a
/// folder). Checked again right before a force-close, because a handle value can be
/// reused for a different file after the scan that listed it.
pub(crate) fn handle_points_at(process: HANDLE, value: u64, locked: &Path) -> bool {
    let Ok(value) = usize::try_from(value) else {
        return false;
    };
    let Some(dup) = duplicate(process, value) else {
        return false;
    };
    if !is_disk_file(*dup) {
        return false;
    }
    let Some(name) = object_name(*dup) else {
        return false;
    };
    let is_dir = locked.is_dir();
    let target = locked.to_string_lossy();
    if path_matches(&target, &name, is_dir) {
        return true;
    }
    let kernel = kernel_name(locked).or_else(|| kernel_target(locked));
    kernel.is_some_and(|kernel| path_matches(&kernel, &name, is_dir))
}

/// The kernel name of `path` built from its drive's device mapping, for when the path
/// itself cannot be opened (a holder denied sharing). UNC paths map under `\Device\Mup`.
fn kernel_target(path: &Path) -> Option<String> {
    let text = lock_check::normalize_path(&path.to_string_lossy());
    if let Some(rest) = text.strip_prefix(r"\\") {
        return Some(format!(r"\Device\Mup\{rest}"));
    }
    let bytes = text.as_bytes();
    if bytes.len() < 2 || bytes[1] != b':' || !bytes[0].is_ascii_alphabetic() {
        return None;
    }
    let drive = &text[..2];
    let device = query_dos_device(drive)?;
    let rest = text[2..].trim_start_matches('\\');
    if rest.is_empty() {
        Some(device)
    } else {
        Some(format!(r"{device}\{rest}"))
    }
}

fn query_dos_device(drive: &str) -> Option<String> {
    use windows::Win32::Storage::FileSystem::QueryDosDeviceW;
    use windows::core::PCWSTR;
    let wide: Vec<u16> = drive.encode_utf16().chain([0]).collect();
    let mut buffer = vec![0u16; 1024];
    // SAFETY: wide is NUL-terminated; buffer is writable for its length.
    let len = unsafe { QueryDosDeviceW(PCWSTR(wide.as_ptr()), Some(&mut buffer)) };
    if len == 0 {
        return None;
    }
    // The result is a list of NUL-terminated strings; the first is the device path.
    let end = buffer.iter().position(|&unit| unit == 0)?;
    let device = String::from_utf16_lossy(&buffer[..end]);
    device.starts_with(r"\Device\").then_some(device)
}

fn kernel_name(path: &Path) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::core::PCWSTR;
    let wide = arke_core::wide(path);
    // SAFETY: wide is NUL-terminated; attributes-only access with full sharing.
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            // No OPEN_REPARSE_POINT: a junction or symlink folder is checked as the
            // folder it points at, whose contents are what holders have open.
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
    }
    .ok()?;
    // SAFETY: CreateFileW returned a new handle that only this function holds.
    let handle = unsafe { Owned::new(handle) };
    object_name(*handle)
}

fn handle_table() -> Result<Vec<SystemHandleTableEntryInfoEx>, ()> {
    let mut buffer: Vec<u8> = Vec::new();
    for _ in 0..8 {
        let mut needed = 0u32;
        let len = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
        let ptr = if buffer.is_empty() {
            core::ptr::null_mut()
        } else {
            buffer.as_mut_ptr().cast()
        };
        // SAFETY: ptr is null for the size probe or points at `len` writable bytes.
        let status = unsafe {
            NtQuerySystemInformation(
                SYSTEM_EXTENDED_HANDLE_INFORMATION,
                ptr,
                len,
                &raw mut needed,
            )
        };
        if status.is_ok() {
            return parse_table(&buffer);
        }
        let needed = needed as usize;
        if needed > buffer.len() && needed <= 256 * 1024 * 1024 {
            buffer.resize(needed.saturating_add(64 * 1024), 0);
            continue;
        }
        return Err(());
    }
    Err(())
}

fn parse_table(buffer: &[u8]) -> Result<Vec<SystemHandleTableEntryInfoEx>, ()> {
    let header = size_of::<SystemHandleInformationEx>();
    if buffer.len() < header {
        return Err(());
    }
    // SAFETY: buffer is at least the header size; read_unaligned because Vec<u8> may be unaligned
    // for this struct.
    let count = unsafe {
        buffer
            .as_ptr()
            .cast::<SystemHandleInformationEx>()
            .read_unaligned()
            .number_of_handles
    };
    let entry = size_of::<SystemHandleTableEntryInfoEx>();
    let bytes = count.checked_mul(entry).ok_or(())?;
    if header
        .checked_add(bytes)
        .is_none_or(|need| need > buffer.len())
    {
        return Err(());
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let at = header + i * entry;
        // SAFETY: `at + entry` is within `buffer` by the check above.
        let ptr = unsafe { buffer.as_ptr().add(at) };
        // SAFETY: `ptr` is inside `buffer` and `read_unaligned` does not require alignment.
        let item = unsafe { ptr.cast::<SystemHandleTableEntryInfoEx>().read_unaligned() };
        out.push(item);
    }
    Ok(out)
}

fn open_dup(pid: u32) -> Option<Owned<HANDLE>> {
    // SAFETY: query of another process's handles; no pointers.
    let process = unsafe { OpenProcess(PROCESS_DUP_HANDLE, false, pid) }.ok()?;
    // SAFETY: OpenProcess returned a new handle that only the caller holds.
    Some(unsafe { Owned::new(process) })
}

fn scan_modules(path: &Path, target: &str, is_dir: bool, files: &[PathBuf]) -> Vec<LockHolder> {
    let pids = process_ids();
    let mut found = Vec::new();
    for pid in pids {
        if pid == 0 {
            continue;
        }
        for module in module_paths(pid) {
            let hit = path_matches(target, &module, is_dir)
                || files
                    .iter()
                    .any(|file| path_matches(&file.to_string_lossy(), &module, false));
            if hit {
                found.push(holder_for(pid, path.to_path_buf(), 0));
                break;
            }
        }
    }
    found
}

fn process_ids() -> Vec<u32> {
    use windows::Win32::System::ProcessStatus::EnumProcesses;
    let mut buf = vec![0u32; 1024];
    loop {
        let mut needed = 0u32;
        let bytes = u32::try_from(buf.len() * size_of::<u32>()).unwrap_or(u32::MAX);
        // SAFETY: buf is writable for `bytes` bytes; needed is a valid out pointer.
        let ok = unsafe { EnumProcesses(buf.as_mut_ptr(), bytes, &raw mut needed) };
        if ok.is_err() {
            return Vec::new();
        }
        let count = needed as usize / size_of::<u32>();
        if count < buf.len() {
            buf.truncate(count);
            return buf;
        }
        buf.resize(buf.len() * 2, 0);
    }
}

fn module_paths(pid: u32) -> Vec<String> {
    // SAFETY: query and VM read so module names can be listed.
    let Ok(process) =
        (unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid) })
    else {
        return Vec::new();
    };
    // SAFETY: OpenProcess returned a new handle that only this function holds.
    let process = unsafe { Owned::new(process) };
    let mut modules = vec![windows::Win32::Foundation::HMODULE::default(); 256];
    let mut count = 0usize;
    // A process can load more than 256 modules; grow until the list fits.
    for _ in 0..5 {
        let mut needed = 0u32;
        let bytes = u32::try_from(modules.len() * size_of::<windows::Win32::Foundation::HMODULE>())
            .unwrap_or(u32::MAX);
        // SAFETY: modules is writable for `bytes`; process is open.
        let ok =
            unsafe { EnumProcessModules(*process, modules.as_mut_ptr(), bytes, &raw mut needed) };
        if ok.is_err() {
            return Vec::new();
        }
        count = needed as usize / size_of::<windows::Win32::Foundation::HMODULE>();
        if count <= modules.len() {
            break;
        }
        modules.resize(count, windows::Win32::Foundation::HMODULE::default());
    }
    let count = count.min(modules.len());
    let mut paths = Vec::new();
    for module in modules.into_iter().take(count) {
        let mut buf = [0u16; 1024];
        // SAFETY: buf is writable; process is open.
        let len = unsafe { GetModuleFileNameExW(Some(*process), Some(module), &mut buf) };
        if len == 0 {
            continue;
        }
        paths.push(String::from_utf16_lossy(&buf[..len as usize]));
    }
    paths
}

fn holder_for(pid: u32, locked_path: PathBuf, handle: u64) -> LockHolder {
    let exe = super::inuse::exe_name(pid).unwrap_or_default();
    let app = exe.clone();
    let created = creation_time(pid).unwrap_or(0);
    let user = process_user(pid).unwrap_or_default();
    let is_self = pid == std::process::id();
    let is_system = lock_check::is_protected(pid, &exe, is_self);
    LockHolder {
        app,
        exe,
        pid,
        created,
        user,
        locked_path,
        is_self,
        is_system,
        handles: if handle == 0 {
            Vec::new()
        } else {
            vec![handle]
        },
    }
}

pub(crate) fn creation_time(pid: u32) -> Option<u64> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::GetProcessTimes;
    let process = open_query(pid)?;
    let (mut created, mut exited, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: the handle is open with query access; the out pointers are valid.
    unsafe {
        GetProcessTimes(
            *process,
            &raw mut created,
            &raw mut exited,
            &raw mut kernel,
            &raw mut user,
        )
    }
    .ok()?;
    Some((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
}

fn open_query(pid: u32) -> Option<Owned<HANDLE>> {
    // SAFETY: query-only access; no pointers.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    // SAFETY: OpenProcess returned a new handle that only the caller holds.
    Some(unsafe { Owned::new(process) })
}

pub(crate) fn process_user(pid: u32) -> Option<String> {
    use windows::Win32::Security::{
        LookupAccountSidW, SID_NAME_USE, TOKEN_QUERY, TOKEN_USER, TokenUser,
    };
    use windows::Win32::System::Threading::OpenProcessToken;
    use windows::core::{PCWSTR, PWSTR};

    let process = open_query(pid)?;
    let mut token = HANDLE::default();
    // SAFETY: process is open; token is a valid out pointer.
    unsafe { OpenProcessToken(*process, TOKEN_QUERY, &raw mut token) }.ok()?;
    // SAFETY: OpenProcessToken returned a new handle that only this function holds.
    let token = unsafe { Owned::new(token) };
    let mut needed = 0u32;
    // SAFETY: size probe; token is open.
    let _ = unsafe {
        windows::Win32::Security::GetTokenInformation(*token, TokenUser, None, 0, &raw mut needed)
    };
    if needed == 0 {
        return None;
    }
    let mut buf = vec![0u8; needed as usize];
    // SAFETY: buf is writable for `needed` bytes; token is open.
    unsafe {
        windows::Win32::Security::GetTokenInformation(
            *token,
            TokenUser,
            Some(buf.as_mut_ptr().cast()),
            needed,
            &raw mut needed,
        )
    }
    .ok()?;
    // SAFETY: GetTokenInformation wrote a TOKEN_USER at the start of buf. read_unaligned
    // because Vec<u8> may be unaligned for this struct.
    let user = unsafe { buf.as_ptr().cast::<TOKEN_USER>().read_unaligned() };
    let mut name = [0u16; 256];
    let mut domain = [0u16; 256];
    let mut name_len = u32::try_from(name.len()).unwrap_or(0);
    let mut domain_len = u32::try_from(domain.len()).unwrap_or(0);
    let mut kind = SID_NAME_USE::default();
    // SAFETY: SID comes from the token; name and domain buffers are writable.
    unsafe {
        LookupAccountSidW(
            PCWSTR::null(),
            user.User.Sid,
            Some(PWSTR(name.as_mut_ptr())),
            &raw mut name_len,
            Some(PWSTR(domain.as_mut_ptr())),
            &raw mut domain_len,
            &raw mut kind,
        )
    }
    .ok()?;
    Some(String::from_utf16_lossy(&name[..name_len as usize]))
}
