//! Volume serial and file id for one path, and opening a file by that id.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, ExtendedFileIdType, FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_ID_128,
    FILE_ID_DESCRIPTOR, FILE_ID_DESCRIPTOR_0, FILE_ID_INFO, FILE_NAME_NORMALIZED,
    FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_STANDARD_INFO,
    FileBasicInfo, FileIdInfo, FileStandardInfo, GETFINALPATHNAMEBYHANDLE_FLAGS,
    GetFileInformationByHandleEx, GetFinalPathNameByHandleW, OPEN_EXISTING, OpenFileById,
    VOLUME_NAME_DOS,
};
use windows::core::{Owned, PCWSTR};

use crate::file_id::{FileIdentity, IdHit, parse_fid};

/// Open `path` and read the id, size, and last-write time. A missing or unsupported file comes
/// back with `vol` and `fid` unset.
pub(crate) fn read(path: &Path) -> FileIdentity {
    let wide = arke_core::wide(&arke_core::path::verbatim(path));
    // SAFETY: wide is NUL-terminated; attributes-only access with full sharing disturbs no one.
    let Ok(handle) = (unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
    }) else {
        return FileIdentity::default();
    };
    // SAFETY: CreateFileW returned a new handle that only this function holds.
    let handle = unsafe { Owned::new(handle) };
    read_handle(*handle)
}

fn read_handle(handle: HANDLE) -> FileIdentity {
    let mut id = FILE_ID_INFO::default();
    // SAFETY: handle is open; id is writable for the size passed.
    let id_ok = unsafe {
        GetFileInformationByHandleEx(
            handle,
            FileIdInfo,
            (&raw mut id).cast(),
            std::mem::size_of::<FILE_ID_INFO>() as u32,
        )
    }
    .is_ok();
    let mut standard = FILE_STANDARD_INFO::default();
    // SAFETY: handle is open; standard is writable for the size passed.
    let standard_ok = unsafe {
        GetFileInformationByHandleEx(
            handle,
            FileStandardInfo,
            (&raw mut standard).cast(),
            std::mem::size_of::<FILE_STANDARD_INFO>() as u32,
        )
    }
    .is_ok();
    let mut basic = FILE_BASIC_INFO::default();
    // SAFETY: handle is open; basic is writable for the size passed.
    let basic_ok = unsafe {
        GetFileInformationByHandleEx(
            handle,
            FileBasicInfo,
            (&raw mut basic).cast(),
            std::mem::size_of::<FILE_BASIC_INFO>() as u32,
        )
    }
    .is_ok();
    let mut out = FileIdentity::default();
    if id_ok {
        out.vol = Some(format!("{:016X}", id.VolumeSerialNumber));
        out.fid = Some(fid_hex(&id.FileId.Identifier));
    }
    if standard_ok {
        out.dir = standard.Directory;
        if standard.EndOfFile >= 0 {
            out.size = Some(standard.EndOfFile as u64);
        }
    }
    if basic_ok && basic.LastWriteTime > 0 {
        out.mtime = Some(basic.LastWriteTime as u64);
    }
    out
}

fn fid_hex(bytes: &[u8; 16]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut s = String::with_capacity(32);
    for b in bytes {
        s.push(char::from(HEX[usize::from(b >> 4)]));
        s.push(char::from(HEX[usize::from(b & 0xf)]));
    }
    s
}

/// Open `root` (a directory such as `C:\`) and look up `fid_hex` with `OpenFileById`.
pub(crate) fn lookup(root: &str, fid_hex: &str) -> IdHit {
    if root.is_empty() || fid_hex.trim().is_empty() {
        return IdHit::Unreachable;
    }
    let Some(fid) = parse_fid(fid_hex) else {
        return IdHit::Unreachable;
    };
    let wide = arke_core::wide(&arke_core::path::verbatim(Path::new(root)));
    // SAFETY: wide is NUL-terminated; this opens the volume root for attributes only.
    let Ok(hint) = (unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
    }) else {
        return IdHit::Unreachable;
    };
    // SAFETY: CreateFileW returned a new handle that only this function holds.
    let hint = unsafe { Owned::new(hint) };
    let desc = FILE_ID_DESCRIPTOR {
        dwSize: std::mem::size_of::<FILE_ID_DESCRIPTOR>() as u32,
        Type: ExtendedFileIdType,
        Anonymous: FILE_ID_DESCRIPTOR_0 {
            ExtendedFileId: FILE_ID_128 { Identifier: fid },
        },
    };
    let hint_handle = *hint;
    // SAFETY: desc is a valid FILE_ID_DESCRIPTOR; hint_handle is an open volume root.
    let opened = unsafe {
        OpenFileById(
            hint_handle,
            &raw const desc,
            FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            FILE_FLAG_BACKUP_SEMANTICS,
        )
    };
    let file = match opened {
        Ok(handle) if handle.is_invalid() => return IdHit::Gone,
        Ok(handle) => {
            // SAFETY: OpenFileById returned a new handle that only this function holds.
            unsafe { Owned::new(handle) }
        }
        Err(err) => return id_error(&err),
    };
    drop(hint);
    match final_path(*file) {
        Some(path) => IdHit::Found(path),
        None => IdHit::Gone,
    }
}

fn final_path(handle: HANDLE) -> Option<String> {
    let mut buf = vec![0u16; 1024];
    let path = loop {
        // SAFETY: handle is valid; buf is writable for the call.
        let len = unsafe {
            GetFinalPathNameByHandleW(
                handle,
                &mut buf,
                GETFINALPATHNAMEBYHANDLE_FLAGS(FILE_NAME_NORMALIZED.0 | VOLUME_NAME_DOS.0),
            )
        } as usize;
        if len == 0 {
            break None;
        }
        if len < buf.len() {
            break Some(OsString::from_wide(&buf[..len]));
        }
        if len > 32 * 1024 {
            break None;
        }
        buf.resize(len + 1, 0);
    };
    let path = path?.to_string_lossy().into_owned();
    let dos = dos_from_final(&path);
    (dos.len() >= 2 && (dos.as_bytes().get(1) == Some(&b':') || dos.starts_with(r"\\")))
        .then_some(dos)
}

fn dos_from_final(path: &str) -> String {
    if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{unc}");
    }
    path.strip_prefix(r"\\?\").unwrap_or(path).to_string()
}

fn id_error(err: &windows::core::Error) -> IdHit {
    // Win32 facility HRESULTs keep the code in the low 16 bits.
    let code = err.code().0.cast_unsigned() & 0xFFFF;
    if code == 2 || code == 3 || code == 87 || code == 1168 {
        IdHit::Gone
    } else {
        IdHit::Unreachable
    }
}
