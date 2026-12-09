// Derived from Samek86/grids (Maguro), MIT, © 2026 efww
//! The folders pinned to Quick Access in File Explorer.
//!
//! Reading them is Arke's (#45). Pinning and unpinning follow Maguro: `pintohome` on the
//! folder, and `unpinfromhome` on the Quick Access child (the filesystem item does not offer it).

use std::path::PathBuf;

/// Reads the folders pinned to Quick Access (`System.Home.IsPinned`) from the Quick Access shell
/// folder. `None` if it cannot be read; an item whose pin state is unknown is skipped. Needs a
/// background thread.
pub fn read_pins() -> Option<Vec<PathBuf>> {
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::System::SystemServices::{SFGAO_FOLDER, SFGAO_STREAM};
    use windows::Win32::UI::Shell::PropertiesSystem::PSGetPropertyKeyFromName;
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, IEnumShellItems, IShellItem, IShellItem2, SHCreateItemFromParsingName,
        SIGDN_FILESYSPATH,
    };
    use windows::core::{Interface, w};

    let _com = super::fileops::Com::init().ok()?;
    // Every call below runs on this thread, where COM is initialized, on interfaces freshly
    // obtained here; the strings Windows returns are copied before being freed.
    let mut pinned_key = PROPERTYKEY::default();
    // SAFETY: as above; the name is a NUL-terminated literal and the key a valid out pointer.
    let looked_up =
        unsafe { PSGetPropertyKeyFromName(w!("System.Home.IsPinned"), &raw mut pinned_key) };
    if let Err(e) = looked_up {
        log::debug!("no System.Home.IsPinned property: {e:?}");
        return None;
    }
    // SAFETY: as above; the name is a NUL-terminated literal.
    let home: IShellItem = unsafe {
        SHCreateItemFromParsingName(w!("shell:::{679f85cb-0220-4080-b29b-5540cc05aab6}"), None)
    }
    .ok()?;
    // SAFETY: as above.
    let items = unsafe { home.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) }.ok()?;
    let mut found = Vec::new();
    let mut checked = 0usize;
    let mut known = 0usize;
    loop {
        let mut slot = [None];
        let mut fetched = 0u32;
        // SAFETY: as above; slot has room for the one item asked for.
        let next = unsafe { items.Next(&mut slot, Some(&raw mut fetched)) };
        if next.is_err() || fetched == 0 {
            break;
        }
        let Some(item) = slot[0].take() else {
            break;
        };
        checked += 1;
        // Only file system folders (not Zip files, which also report as folders).
        // SAFETY: as above.
        let Ok(attrs) = (unsafe { item.GetAttributes(SFGAO_FOLDER | SFGAO_STREAM) }) else {
            continue;
        };
        if attrs.0 & SFGAO_FOLDER.0 == 0 || attrs.0 & SFGAO_STREAM.0 != 0 {
            continue;
        }
        let Ok(details) = item.cast::<IShellItem2>() else {
            continue;
        };
        // SAFETY: as above; the key outlives the call.
        let Ok(is_pinned) = (unsafe { details.GetBool(std::ptr::from_ref(&pinned_key)) }) else {
            continue;
        };
        known += 1;
        if !is_pinned.as_bool() {
            continue;
        }
        // SAFETY: as above.
        let Ok(name) = (unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }) else {
            continue;
        };
        // SAFETY: a NUL-terminated string the call allocated.
        let path = unsafe { name.to_string() }.ok();
        // SAFETY: allocated with CoTaskMemAlloc for this caller; copied above and not used after
        // this.
        unsafe { CoTaskMemFree(Some(name.0 as *const _)) };
        if let Some(path) = path.filter(|p| !p.is_empty()) {
            found.push(PathBuf::from(path));
        }
    }
    // Items were there but none could tell whether it is pinned: the property is not
    // available here, so this is not "nothing is pinned".
    if checked > 0 && known == 0 && found.is_empty() {
        return None;
    }
    Some(found)
}

/// Pins `path` to Quick Access (`pintohome` on the folder). Background thread.
pub fn pin_folder(path: &std::path::Path) -> bool {
    let Some(text) = path.to_str().filter(|text| !text.is_empty()) else {
        return false;
    };
    if super::fileops::Com::init().is_err() {
        return false;
    }
    // SAFETY: COM is initialized on this thread. `text` outlives the call.
    unsafe { execute_verb(text, "pintohome") }
}

/// Unpins `path` (`unpinfromhome` on its Quick Access child, not on the folder itself).
/// Background thread.
pub fn unpin_folder(path: &std::path::Path) -> bool {
    let Some(text) = path.to_str().filter(|text| !text.is_empty()) else {
        return false;
    };
    if super::fileops::Com::init().is_err() {
        return false;
    }
    // SAFETY: COM is initialized on this thread. `text` outlives the call.
    unsafe { unpin_child(text) }
}

/// `ShellExecuteEx` of `verb` on a filesystem path.
unsafe fn execute_verb(path: &str, verb: &str) -> bool {
    use windows::Win32::UI::Shell::{
        SEE_MASK_FLAG_NO_UI, SEE_MASK_INVOKEIDLIST, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
        ShellExecuteExW,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::{HSTRING, PCWSTR};

    let file = HSTRING::from(path);
    let verb = HSTRING::from(verb);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_INVOKEIDLIST | SEE_MASK_FLAG_NO_UI,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: the string pointers live for the call. The verb is a shell command name.
    unsafe { ShellExecuteExW(&raw mut info) }.is_ok()
}

/// The Quick Access child whose filesystem path is `path`, then `unpinfromhome` on that child.
unsafe fn unpin_child(path: &str) -> bool {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, BHID_SFUIObject, CMF_NORMAL, CMINVOKECOMMANDINFO, IContextMenu,
        IEnumShellItems, IShellItem, SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
    };
    use windows::Win32::UI::WindowsAndMessaging::{CreatePopupMenu, DestroyMenu, SW_HIDE};
    use windows::core::{Interface, PCSTR, w};

    // SAFETY: the parsing name is a NUL-terminated literal. The item is used only on this thread.
    let Ok(root) = (unsafe {
        SHCreateItemFromParsingName::<_, IShellItem>(
            w!("shell:::{679f85cb-0220-4080-b29b-5540cc05aab6}"),
            None,
        )
    }) else {
        return false;
    };
    // SAFETY: enumerates children of the item just created, on this thread.
    let Ok(items) = (unsafe { root.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) })
    else {
        return false;
    };
    let wanted = tidy(path);
    for _ in 0..256 {
        let mut slot = [None];
        let mut fetched = 0u32;
        // SAFETY: slot holds the one item requested.
        let next = unsafe { items.Next(&mut slot, Some(&raw mut fetched)) };
        if next.is_err() || fetched == 0 {
            break;
        }
        let Some(child) = slot[0].take() else {
            break;
        };
        // SAFETY: the display name is allocated for this caller and freed below.
        let Ok(name) = (unsafe { child.GetDisplayName(SIGDN_FILESYSPATH) }) else {
            continue;
        };
        // SAFETY: a NUL-terminated string the call allocated.
        let shown = unsafe { name.to_string() }.unwrap_or_default();
        // SAFETY: allocated with CoTaskMemAlloc; copied above and not used after this.
        unsafe { CoTaskMemFree(Some(name.0 as *const _)) };
        if tidy(&shown) != wanted {
            continue;
        }
        // SAFETY: the context menu is built and destroyed on this thread before the item is dropped.
        let Ok(menu) = (unsafe { child.BindToHandler::<_, IContextMenu>(None, &BHID_SFUIObject) })
        else {
            return false;
        };
        // SAFETY: an empty popup, destroyed below.
        let Ok(popup) = (unsafe { CreatePopupMenu() }) else {
            return false;
        };
        // SAFETY: popup is valid; command ids span 1..=0x7FFF.
        let queried = unsafe { menu.QueryContextMenu(popup, 0, 1, 0x7FFF, CMF_NORMAL) }.is_ok();
        let verb = "unpinfromhome\0";
        let info = CMINVOKECOMMANDINFO {
            cbSize: size_of::<CMINVOKECOMMANDINFO>() as u32,
            // CMIC_MASK_FLAG_NO_UI: don't show an error dialog.
            fMask: 0x400,
            lpVerb: PCSTR(verb.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        // SAFETY: info is fully initialized; lpVerb points at the stack string for the call.
        let ran = queried && unsafe { menu.InvokeCommand(&raw const info) }.is_ok();
        // SAFETY: popup was created above.
        let _ = unsafe { DestroyMenu(popup) };
        return ran;
    }
    false
}

fn tidy(path: &str) -> String {
    let trimmed = path.trim().trim_end_matches(['\\', '/']);
    if trimmed.ends_with(':') {
        format!("{}\\", trimmed.to_ascii_lowercase())
    } else {
        trimmed.to_ascii_lowercase()
    }
}
