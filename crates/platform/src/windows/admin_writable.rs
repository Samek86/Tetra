//! Whether a copy of Arke may register its COM class machine-wide, or start itself with
//! administrator approval to do so: only when the exe and its folder are writable by
//! administrators alone (an all-users install), never when a standard user could replace the
//! exe or plant a DLL beside it (a per-user install). The decision itself is
//! `arke_core::folder_handler::machine::admin_write_only`; this reads the owners and DACLs it
//! judges, and refuses anything it cannot read, a link anywhere in the path, and a path that
//! is not on a local drive.

use std::path::Path;

use arke_core::folder_handler::machine::{Ace, Guard, admin_write_only, is_local_drive_path};
use arke_core::wide;
use windows::Win32::Foundation::{ERROR_SUCCESS, HLOCAL};
use windows::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
use windows::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, DACL_SECURITY_INFORMATION, GetAce, GetLengthSid, INHERIT_ONLY_ACE,
    IsValidSid, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
};
use windows::core::{Owned, PCWSTR};

/// Whether `exe` and its folder are writable by administrators alone, and no folder above
/// them lets a standard user replace them. Anything unreadable is a no.
pub fn exe_admin_write_only(exe: &Path) -> bool {
    if !is_local_drive_path(&exe.to_string_lossy()) {
        return false;
    }
    let Some(dir) = exe.parent() else {
        return false;
    };
    // The exe and its folder themselves, then every folder above the folder, root included.
    // A link at any of them is a no: what it points at is another place, with another owner,
    // and the link itself sits in a folder whose permissions were not the ones checked.
    let itself = [exe, dir];
    let ancestors: Vec<&Path> = dir.ancestors().skip(1).collect();
    for path in itself.iter().copied().chain(ancestors.iter().copied()) {
        match std::fs::symlink_metadata(path) {
            Ok(meta) if !meta.file_type().is_symlink() => {}
            _ => return false,
        }
    }
    itself.iter().all(|path| check(path, Guard::Itself))
        && ancestors.iter().all(|path| check(path, Guard::Ancestor))
}

/// One file or folder's owner and DACL, judged by [`admin_write_only`].
fn check(path: &Path, guard: Guard) -> bool {
    let Some((owner, dacl)) = owner_and_dacl(path) else {
        return false;
    };
    admin_write_only(owner.as_deref(), dacl.as_deref(), guard)
}

/// The owner SID (as text) and DACL entries of `path`; the DACL is `None` when the object has
/// none (everyone may write), and the whole answer is `None` when anything could not be read
/// or understood.
fn owner_and_dacl(path: &Path) -> Option<(Option<String>, Option<Vec<Ace>>)> {
    let name = wide(path.as_os_str());
    let mut owner = PSID::default();
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: name is NUL-terminated and valid for the call; the three out pointers are valid.
    let status = unsafe {
        GetNamedSecurityInfoW(
            PCWSTR(name.as_ptr()),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            Some(&raw mut owner),
            None,
            Some(&raw mut dacl),
            None,
            &raw mut descriptor,
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    // SAFETY: GetNamedSecurityInfoW allocated the descriptor for this function; LocalFree'd on
    // drop, after the owner and DACL inside it are read below.
    let _memory = unsafe { Owned::new(HLOCAL(descriptor.0)) };
    // On success owner points to a SID inside the descriptor, or is null.
    let owner = (!owner.is_invalid())
        .then(|| super::elevation::sid_text(owner))
        .flatten();
    if dacl.is_null() {
        return Some((owner, None));
    }
    // SAFETY: dacl points to an ACL inside the descriptor, alive until _memory drops.
    let acl = unsafe { &*dacl };
    // SAFETY: acl is the valid ACL above, alive until _memory drops.
    let entries = unsafe { aces(acl) }?;
    Some((owner, Some(entries)))
}

/// The entries of `acl`, or `None` when one is not a plain allow or deny entry this can read:
/// an entry it cannot interpret must not be waved through.
///
/// # Safety
/// `acl` is a valid ACL, alive for the call.
unsafe fn aces(acl: &ACL) -> Option<Vec<Ace>> {
    // ACCESS_ALLOWED_ACE_TYPE and ACCESS_DENIED_ACE_TYPE; the windows crate names neither.
    const ALLOWED: u8 = 0;
    const DENIED: u8 = 1;
    let mut out = Vec::new();
    for index in 0..u32::from(acl.AceCount) {
        let mut raw: *mut core::ffi::c_void = std::ptr::null_mut();
        // SAFETY: acl is valid (the caller's word) and raw is a valid out pointer.
        unsafe { GetAce(acl, index, &raw mut raw) }.ok()?;
        if raw.is_null() {
            return None;
        }
        // SAFETY: GetAce returned an entry of acl, starting with its ACE_HEADER.
        let header = unsafe { &*raw.cast::<windows::Win32::Security::ACE_HEADER>() };
        let allow = match header.AceType {
            ALLOWED => true,
            DENIED => false,
            _ => return None,
        };
        // An allow or deny entry is a header, a mask, then the SID; anything shorter, or a
        // SID that runs past the entry, is not one this can judge.
        let size = usize::from(header.AceSize);
        if size < size_of::<ACCESS_ALLOWED_ACE>() {
            return None;
        }
        // SAFETY: the entry is at least an ACCESS_ALLOWED_ACE long, checked above; the deny
        // entry has the same layout.
        let entry = unsafe { &*raw.cast::<ACCESS_ALLOWED_ACE>() };
        let sid = PSID((&raw const entry.SidStart).cast_mut().cast());
        // SAFETY: sid points into the entry, within the size checked above.
        if !unsafe { IsValidSid(sid) }.as_bool() {
            return None;
        }
        // SAFETY: the SID is valid, checked above.
        let sid_len = unsafe { GetLengthSid(sid) } as usize;
        if size_of::<ACCESS_ALLOWED_ACE>() - size_of::<u32>() + sid_len > size {
            return None;
        }
        // The SID is valid and lies within the entry, checked above.
        let sid = super::elevation::sid_text(sid)?;
        out.push(Ace {
            sid,
            mask: entry.Mask,
            allow,
            inherit_only: header.AceFlags & INHERIT_ONLY_ACE.0 as u8 != 0,
        });
    }
    Some(out)
}
