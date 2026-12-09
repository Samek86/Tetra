//! Find `excel.exe` and open workbooks with `/r`, and replace a tidy result in place.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.

use std::path::{Path, PathBuf};

use windows::Win32::Storage::FileSystem::{
    MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::Win32::UI::Shell::{SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

use crate::excel::{self, APP_PATHS};
use crate::platform::excel::OpenReadonly;
use arke_core::wide::wide;

/// Open each path read-only. A missing Excel launches nothing.
pub(crate) fn open_readonly(paths: &[PathBuf]) -> OpenReadonly {
    if paths.is_empty() {
        return OpenReadonly::Started;
    }
    let Some(exe) = find_excel() else {
        return OpenReadonly::Missing;
    };
    // SAFETY: this background thread initializes an STA for ShellExecuteEx, then releases it.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let mut failed = false;
    for path in paths {
        let args = excel::readonly_args(&path.to_string_lossy());
        if !launch(&exe, &args) {
            failed = true;
        }
    }
    if com.is_ok() {
        // SAFETY: pairs with the successful CoInitializeEx above.
        unsafe { CoUninitialize() }
    }
    if failed {
        OpenReadonly::Failed
    } else {
        OpenReadonly::Started
    }
}

/// Read-only App Paths lookup. `RegGetValueW` does not create or change a key.
fn find_excel() -> Option<String> {
    let mut raw = Vec::new();
    for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        for sub in APP_PATHS {
            let value = reg_default(root, sub);
            if !value.is_empty() {
                raw.push(value);
            }
        }
    }
    excel::pick_excel(&raw, excel::path_is_file)
}

/// The default value of an App Paths key, with environment variables expanded.
fn reg_default(root: windows::Win32::System::Registry::HKEY, key: &str) -> String {
    let key = wide(key);
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
    let mut bytes = 0u32;
    // SAFETY: `key` is NUL-terminated; this call only reads the size. A null value name is
    // the key's default value.
    let sized = unsafe {
        RegGetValueW(
            root,
            PCWSTR(key.as_ptr()),
            PCWSTR::null(),
            flags,
            None,
            None,
            Some(&raw mut bytes),
        )
    };
    if sized.is_err() || bytes < 2 {
        return String::new();
    }
    let mut buf = vec![0u16; (bytes as usize) / 2 + 1];
    // SAFETY: `buf` holds at least `bytes` bytes; `key` is NUL-terminated.
    let read = unsafe {
        RegGetValueW(
            root,
            PCWSTR(key.as_ptr()),
            PCWSTR::null(),
            flags,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&raw mut bytes),
        )
    };
    if read.is_err() {
        return String::new();
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

/// `excel.exe /r "path"`. False when the shell could not start it.
fn launch(exe: &str, params: &str) -> bool {
    let file = wide(exe);
    let args = wide(params);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: u32::try_from(size_of::<SHELLEXECUTEINFOW>()).unwrap_or(0),
        // NOASYNC: return only when the launch has been handed off. This thread then exits.
        fMask: SEE_MASK_NOASYNC,
        lpVerb: w!("open"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: the wide strings live until this function returns, which is after the call.
    unsafe { ShellExecuteExW(&raw mut info) }.is_ok()
}

/// Move `from` onto `to`, replacing `to` and flushing the directory entry.
pub(crate) fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    let src = wide(from.as_os_str());
    let dst = wide(to.as_os_str());
    // SAFETY: both paths are NUL-terminated and live until the call returns.
    unsafe {
        MoveFileExW(
            PCWSTR(src.as_ptr()),
            PCWSTR(dst.as_ptr()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    }
    .map_err(io_error)
}

/// A Win32 `HRESULT` as the system error it names, so a sharing violation stays 32.
fn io_error(err: windows::core::Error) -> std::io::Error {
    let code = u32::from_ne_bytes(err.code().0.to_ne_bytes());
    // Facility 7 is Win32: the low 16 bits are the system error.
    let win32 = if (code >> 16) & 0x7FF == 7 {
        i32::try_from(code & 0xFFFF).unwrap_or(err.code().0)
    } else {
        err.code().0
    };
    std::io::Error::from_raw_os_error(win32)
}
