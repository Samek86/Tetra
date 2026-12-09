//! Jump from another app's Open or Save dialog to a folder Tetra already has open.
//!
//! The chord (`Ctrl+Alt+G` unless Keyboard shortcuts changes it) is registered only while a
//! foreign `#32770` file dialog is the foreground window, so it never takes those keys anywhere
//! else. Navigation types the folder into the filename edit and presses Enter. `SetWindowText`
//! and `WM_COMMAND` do not update the dialog's own navigation state. A directory path moves the
//! dialog and leaves it open. A timer then puts the previous filename back when it was a name
//! or a filter, not a folder path.
//!
//! The decision functions are Maguro's (`Samek86/grids`, `src/dialogjump.rs`). The watcher that
//! calls them lives in `platform/windows/dialog_jump.rs`, on its own thread, because GPUI does
//! not deliver `WM_HOTKEY`.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::collections::HashSet;
use std::path::Path;

use gpui::App;
#[cfg(windows)]
use gpui::Entity;

use crate::settings::SettingsStore;

/// The command whose key this is (`commands.rs`).
pub(crate) const COMMAND_ID: &str = "dialog_jump";

gpui::actions!(
    dialog_jump,
    [
        /// Open a Tetra folder in the file dialog in front.
        JumpToFolder
    ]
);

/// Common-item dialog filename combo (`cmb13`). The nested Edit carries the same id.
const FILENAME_ID: i32 = 0x47C;
/// Older `#32770` dialogs use `edt1`.
const EDT1_ID: i32 = 0x480;
/// Save dialog filename Edit. It sits in an id-less ComboBox inside a FloatNotifySink.
/// The address-bar toolbar uses this id too, so the id alone is not enough.
const SAVE_NAME_ID: i32 = 0x3E9;
/// A dialog just shown may not have its filename box yet. Look again this many times.
const DLG_RETRIES: u8 = 5;

/// Register the dialog chord only when the setting is on, a file dialog of another process is
/// in front (or the last foreground event still names one), and the chord has a modifier. A
/// bare key is refused.
pub(crate) const fn should_register_hotkey(
    setting_on: bool,
    file_dialog: bool,
    bare_chord: bool,
) -> bool {
    setting_on && file_dialog && !bare_chord
}

/// `#32770` with a filename box, belonging to another process. A plain message box has no name box.
pub(crate) fn looks_like_file_dialog(
    class: &str,
    self_pid: u32,
    window_pid: u32,
    has_name_box: bool,
) -> bool {
    class == "#32770" && window_pid != 0 && window_pid != self_pid && has_name_box
}

/// How good a filename box this control is (lower is better). Open's Edit is best. Save's Edit
/// counts only in its ComboBox / FloatNotifySink place, so the address-bar toolbar's id 1001
/// does not.
pub(crate) fn name_box_rank(class: &str, id: i32, parent: &str, grand: &str) -> Option<u8> {
    match (class, id) {
        ("Edit", FILENAME_ID | EDT1_ID) => Some(0),
        ("Edit", SAVE_NAME_ID) if parent == "ComboBox" && grand == "FloatNotifySink" => Some(1),
        (_, FILENAME_ID | EDT1_ID) => Some(2),
        _ => None,
    }
}

/// A foreground event always remembers that window and gives the filename box five looks.
pub(crate) const fn note_foreground_retries() -> u8 {
    DLG_RETRIES
}

/// Which window the hotkey should type into. The foreground window wins. `Seen` covers the
/// gap where the event named the dialog before `GetForegroundWindow` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogSource {
    /// `GetForegroundWindow` is the file dialog.
    Foreground,
    /// The last foreground event still names a live file dialog.
    Seen,
    /// Nothing to type into.
    None,
}

/// [`DialogSource`] for the two facts the watcher has.
pub(crate) fn dialog_source(fg_dialog: bool, seen_dialog: bool) -> DialogSource {
    if fg_dialog {
        DialogSource::Foreground
    } else if seen_dialog {
        DialogSource::Seen
    } else {
        DialogSource::None
    }
}

/// Facts the watch plan can decide from, without a window handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one fact per window the plan looks at"
)]
pub(crate) struct DialogSnap {
    /// Settings › General has dialog jump on.
    pub setting_on: bool,
    /// The chord has a modifier and a virtual-key code.
    pub chord_ok: bool,
    /// `GetForegroundWindow` is a foreign file dialog (name box present).
    pub fg_dialog: bool,
    /// That window's class is `#32770`.
    pub fg_32770: bool,
    /// A foreground event stored a window.
    pub seen_set: bool,
    /// `IsWindow` still says that window exists.
    pub seen_alive: bool,
    /// That window's class is `#32770`.
    pub seen_32770: bool,
    /// Name-box recheck: `seen` currently has a filename box and is a foreign dialog.
    pub seen_name: bool,
    /// Looks left for a `#32770` whose filename box is not built yet.
    pub retries: u8,
}

/// What one pass of the watch should do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per thing the watch pass changes"
)]
pub(crate) struct DialogPlan {
    /// Register or keep the dialog hotkey.
    pub want_hotkey: bool,
    /// `seen` is closed, not a dialog, or the retries ran out with no name box.
    pub clear_seen: bool,
    /// Looks still left after this pass.
    pub retries: u8,
    /// Store `retries` (a foreground event or a retry tick). The 400 ms watch does not.
    pub write_retries: bool,
    /// Arm the 200 ms retry timer.
    pub arm_retry: bool,
}

/// `count_retry` is false for the 400 ms watch. That pass still keeps a hotkey when `seen`
/// is a live file dialog whose foreground report has not caught up, and it still clears a
/// dead window, but it does not spend one of the five looks.
pub(crate) fn plan_watch(snap: DialogSnap, count_retry: bool) -> DialogPlan {
    let seen_dialog = snap.seen_set && snap.seen_alive && snap.seen_name;
    let seen_building = snap.seen_set && snap.seen_alive && snap.seen_32770 && !snap.seen_name;
    let fg_building = snap.fg_32770 && !snap.fg_dialog;
    let want = should_register_hotkey(
        snap.setting_on,
        snap.fg_dialog || seen_dialog,
        !snap.chord_ok,
    );
    // A dead window, or a finished foreground that is not a dialog, forgets
    // what it was watching. A dialog still building its name box keeps the
    // retries it has left.
    let clear_seen = snap.seen_set
        && (!snap.seen_alive || !(seen_dialog || (seen_building && snap.retries > 0)));
    let pending = !want && (fg_building || (seen_building && !clear_seen));
    let retry = snap.setting_on && snap.chord_ok && pending && snap.retries > 0;
    let retries = if retry && count_retry {
        snap.retries - 1
    } else {
        snap.retries
    };
    DialogPlan {
        want_hotkey: want,
        clear_seen,
        retries,
        write_retries: count_retry,
        arm_retry: count_retry && retry,
    }
}

/// What gets typed. A drive root keeps its slash. Every other folder drops a trailing slash.
pub(crate) fn jump_text(path: &str) -> String {
    let s = path.trim().replace('/', "\\");
    let bytes = s.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        let rest = s[3..].trim_start_matches('\\').trim_end_matches('\\');
        if rest.is_empty() {
            return s[..3].to_string();
        }
        return format!("{}{rest}", &s[..3]);
    }
    s.trim_end_matches('\\').to_string()
}

/// Case-insensitive key for collapsing the same folder listed twice.
pub(crate) fn dedupe_key(path: &str) -> String {
    jump_text(path).to_ascii_lowercase()
}

/// Drives, folders and shares. Not shell places like This PC or the Recycle Bin.
pub(crate) fn is_fs(path: &str) -> bool {
    path.get(1..3) == Some(":\\") || path.starts_with(r"\\")
}

/// A typed name or a filter goes back into the box. An empty box, or a folder path, stays.
pub(crate) fn should_restore(previous: &str) -> bool {
    let t = previous.trim();
    !t.is_empty() && !is_fs(t)
}

/// One menu row: the folder's own name, a tab, then the path (cut at 200 characters).
pub(crate) fn menu_label(path: &str) -> String {
    let leaf = folder_leaf(path);
    let full: String = path.chars().take(200).collect();
    let full = if path.chars().count() > 200 {
        format!("{full}…")
    } else {
        full
    };
    let shown = if leaf.is_empty() {
        full
    } else {
        format!("{leaf}\t{full}")
    };
    shown.replace('&', "&&")
}

/// The last path component. `C:\` is `C:`. A trailing slash is ignored.
fn folder_leaf(path: &str) -> String {
    let t = path.trim_end_matches(['\\', '/']);
    t.rsplit(['\\', '/']).next().unwrap_or("").to_owned()
}

/// A folder a file dialog can open: a drive path or `\\server\share`, not a share or distro
/// list (`\\server`, `\\wsl$`), not a path that goes through an archive, and not a shell place.
pub(crate) fn is_jump_folder(path: &str) -> bool {
    if !is_fs(path) {
        return false;
    }
    // `\\server` and `\\wsl$` list shares or distros. A folder inside one does not.
    if arke_core::net::bare_server(Path::new(path)).is_some() {
        return false;
    }
    !has_archive_component(path)
}

/// Split on both slashes so a Linux test sees the same components Windows does.
fn has_archive_component(path: &str) -> bool {
    path.split(['\\', '/'])
        .any(|part| !part.is_empty() && arke_core::archive::archive_kind(part).is_some())
}

/// One pane's current folder, as the jump list considers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct JumpPane {
    /// `display_path`, or empty when the pane has none.
    pub path: String,
    /// Search results, not the folder itself.
    pub searching: bool,
    /// A page (Home, Settings, the Recycle Bin, What's new, the welcome page) covers this pane.
    pub covered: bool,
}

/// One tab's panes, active pane first when the list is built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct JumpTab {
    /// Every pane, in pane order.
    pub panes: Vec<JumpPane>,
    /// The pane the tab is showing.
    pub active: usize,
}

/// One window's tabs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct JumpWindow {
    /// Every tab, in tab order.
    pub tabs: Vec<JumpTab>,
    /// The tab the window is showing.
    pub active: usize,
}

fn push_path(out: &mut Vec<String>, seen: &mut HashSet<String>, path: &str) {
    let shown = jump_text(path);
    if !is_jump_folder(&shown) || !seen.insert(dedupe_key(&shown)) {
        return;
    }
    out.push(shown);
}

fn push_tab(out: &mut Vec<String>, seen: &mut HashSet<String>, tab: &JumpTab) {
    // A page covers the tab: the folder under it is not what is open.
    if tab.panes.is_empty() || tab.panes.iter().any(|pane| pane.covered) {
        return;
    }
    let active = tab.active.min(tab.panes.len() - 1);
    if !tab.panes[active].searching {
        push_path(out, seen, &tab.panes[active].path);
    }
    for (i, pane) in tab.panes.iter().enumerate() {
        if i != active && !pane.searching {
            push_path(out, seen, &pane.path);
        }
    }
}

fn push_window(out: &mut Vec<String>, seen: &mut HashSet<String>, window: &JumpWindow) {
    if window.tabs.is_empty() {
        return;
    }
    let active = window.active.min(window.tabs.len() - 1);
    push_tab(out, seen, &window.tabs[active]);
    for (i, tab) in window.tabs.iter().enumerate() {
        if i != active {
            push_tab(out, seen, tab);
        }
    }
}

/// Active window first, then its active tab's active pane, the other panes, the other tabs,
/// then the other windows. Duplicates collapse. Virtual places, share lists, archives, search
/// results and page-covered tabs are left out.
pub(crate) fn ordered_folders(windows: &[JumpWindow], front: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    if windows.is_empty() {
        return out;
    }
    let front = if front < windows.len() { front } else { 0 };
    push_window(&mut out, &mut seen, &windows[front]);
    for (i, window) in windows.iter().enumerate() {
        if i != front {
            push_window(&mut out, &mut seen, window);
        }
    }
    out
}

/// Folders open right now, front window first. The watcher reads a copy of this.
#[cfg(windows)]
pub(crate) fn snapshot(cx: &mut App) -> Vec<String> {
    let front = crate::app_windows::last_window(cx);
    let mut handles: Vec<_> = cx
        .windows()
        .into_iter()
        .filter_map(|window| window.downcast::<crate::workspace::Workspace>())
        .collect();
    if let Some(front) = front {
        handles.sort_by_key(|handle| *handle != front);
    }
    let windows: Vec<JumpWindow> = handles
        .into_iter()
        .filter_map(|handle| {
            handle
                .update(cx, |workspace, _, cx| workspace.folders_for_dialog_jump(cx))
                .ok()
        })
        .collect();
    ordered_folders(&windows, 0)
}

/// The chord and the switches the watcher registers from. Shift alone counts, as in Maguro:
/// the key is registered only while a dialog is in front. The Shortcuts page still refuses a
/// global chord with no Ctrl, Alt or Win, so a hand-edited Shift chord is the only way here.
#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per modifier, plus the two switches"
)]
pub(crate) struct Policy {
    /// Settings › General has dialog jump on.
    pub enabled: bool,
    /// Shortcut recording has the chord for a moment.
    pub capturing: bool,
    /// Control is part of the chord.
    pub ctrl: bool,
    /// Alt is part of the chord.
    pub alt: bool,
    /// Shift is part of the chord.
    pub shift: bool,
    /// The Windows key is part of the chord.
    pub win: bool,
    /// Virtual-key code, or 0 when the chord cannot be a global key.
    pub vk: u32,
}

#[cfg(windows)]
fn policy_of(store: &Entity<SettingsStore>, capturing: bool, cx: &App) -> Policy {
    let settings = &store.read(cx).settings;
    let key = crate::commands::find(COMMAND_ID).and_then(|command| {
        crate::commands::keys_of(command, &settings.shortcuts)
            .into_iter()
            .next()
            .and_then(|key| crate::commands::canonical(&key))
    });
    let parsed = key
        .as_deref()
        .and_then(crate::platform::hotkey::Chord::parse);
    let (ctrl, alt, shift, win, vk) = match parsed {
        Some(chord) => (
            chord.ctrl,
            chord.alt,
            chord.shift,
            chord.win,
            crate::platform::hotkey::virtual_key(&chord.key).unwrap_or(0),
        ),
        None => (false, false, false, false, 0),
    };
    Policy {
        enabled: settings.dialog_jump,
        capturing,
        ctrl,
        alt,
        shift,
        win,
        vk,
    }
}

/// A chord Maguro would register: a virtual key plus Ctrl, Alt, Shift or Win.
#[cfg(windows)]
pub(crate) fn chord_usable(policy: &Policy) -> bool {
    policy.vk != 0 && (policy.ctrl || policy.alt || policy.shift || policy.win)
}

/// Gives the key back while a shortcut is recorded, and registers it again when recording ends.
/// No-op until the watcher is installed, so tests that record a shortcut do not start it.
pub(crate) fn set_capturing(on: bool, cx: &mut App) {
    #[cfg(windows)]
    {
        if SESSION.get().is_none() {
            return;
        }
        CAPTURING.store(on, std::sync::atomic::Ordering::Relaxed);
        push_policy(cx);
    }
    #[cfg(not(windows))]
    {
        let _ = (on, cx);
    }
}

/// The command palette's "Jump to a folder in a file dialog". The watcher no-ops when no
/// dialog is in front.
pub(crate) fn jump_now() {
    #[cfg(windows)]
    if let Some(session) = SESSION.get() {
        session.nudge();
    }
}

/// Ends the watcher thread. A second call does nothing.
pub(crate) fn stop() {
    #[cfg(windows)]
    if let Some(session) = SESSION.get() {
        session.stop();
    }
}

/// Starts the watcher and keeps it in step with the setting and the shortcut. Once, from
/// startup, and not from a bench run. Tests never reach here.
pub(crate) fn follow(store: &Entity<SettingsStore>, cx: &mut App) {
    #[cfg(windows)]
    install(store, cx);
    #[cfg(not(windows))]
    {
        let _ = (store, cx);
    }
}

#[cfg(windows)]
fn install(store: &Entity<SettingsStore>, cx: &mut App) {
    let (tx, rx) = flume::bounded::<()>(1);
    let folders = snapshot(cx);
    let policy = policy_of(store, false, cx);
    let watch = crate::platform::dialog_jump::start(folders, tx, policy);
    // Startup calls this once. A second call would leave a spare thread running.
    if let Err(spare) = SESSION.set(watch) {
        spare.stop();
        return;
    }
    cx.spawn(async move |cx| {
        while rx.recv_async().await.is_ok() {
            while rx.try_recv().is_ok() {}
            let folders = cx.update(snapshot);
            if let Some(session) = SESSION.get() {
                session.set_folders(folders);
            }
        }
    })
    .detach();
    cx.observe(store, |store, cx| push_policy_from(&store, cx))
        .detach();
}

#[cfg(windows)]
fn push_policy(cx: &App) {
    let Some(store) = SettingsStore::try_global(cx) else {
        return;
    };
    push_policy_from(&store, cx);
}

#[cfg(windows)]
fn push_policy_from(store: &Entity<SettingsStore>, cx: &App) {
    let Some(session) = SESSION.get() else {
        return;
    };
    let capturing = CAPTURING.load(std::sync::atomic::Ordering::Relaxed);
    session.set_policy(policy_of(store, capturing, cx));
}

#[cfg(windows)]
static SESSION: std::sync::OnceLock<crate::platform::dialog_jump::Watch> =
    std::sync::OnceLock::new();

#[cfg(windows)]
static CAPTURING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_follows_the_dialog_and_never_a_bare_key() {
        assert!(!should_register_hotkey(false, true, false));
        assert!(!should_register_hotkey(true, false, false));
        assert!(!should_register_hotkey(true, true, true));
        assert!(!looks_like_file_dialog("#32770", 4, 4, true));
        assert!(!looks_like_file_dialog("#32770", 4, 9, false));
        assert!(!looks_like_file_dialog("Notepad", 4, 9, true));
        assert!(!looks_like_file_dialog("#32770", 4, 0, true));
        assert!(looks_like_file_dialog("#32770", 4, 9, true));
        let dialog = looks_like_file_dialog("#32770", 4, 9, true);
        assert!(should_register_hotkey(true, dialog, false));
    }

    #[test]
    fn name_box_rank_picks_open_then_save_and_skips_the_address_bar() {
        let open = name_box_rank("Edit", FILENAME_ID, "ComboBox", "ComboBoxEx32");
        let older = name_box_rank("Edit", EDT1_ID, "#32770", "");
        let save = name_box_rank("Edit", SAVE_NAME_ID, "ComboBox", "FloatNotifySink");
        let combo = name_box_rank("ComboBox", FILENAME_ID, "ComboBoxEx32", "#32770");
        let toolbar = name_box_rank(
            "ToolbarWindow32",
            SAVE_NAME_ID,
            "Breadcrumb Parent",
            "msctls_progress32",
        );
        let loose = name_box_rank("Edit", SAVE_NAME_ID, "#32770", "");
        let address = name_box_rank("Edit", 0xA205, "ComboBox", "ComboBoxEx32");
        assert_eq!(open, Some(0));
        assert_eq!(older, Some(0));
        assert_eq!(save, Some(1));
        assert_eq!(combo, Some(2));
        assert_eq!(toolbar, None);
        assert_eq!(loose, None);
        assert_eq!(address, None);
        let ranks = [toolbar, address, loose, save, combo, open];
        assert_eq!(ranks.into_iter().flatten().min(), Some(0));
        assert_eq!([toolbar, loose, save].into_iter().flatten().min(), Some(1));
        assert_eq!([toolbar, address, loose].into_iter().flatten().min(), None);
    }

    #[test]
    fn seen_and_retries_follow_the_foreground_event() {
        assert_eq!(note_foreground_retries(), DLG_RETRIES);
        assert_eq!(dialog_source(true, true), DialogSource::Foreground);
        assert_eq!(dialog_source(false, true), DialogSource::Seen);
        assert_eq!(dialog_source(false, false), DialogSource::None);

        let building = |retries| DialogSnap {
            setting_on: true,
            chord_ok: true,
            fg_dialog: false,
            fg_32770: true,
            seen_set: true,
            seen_alive: true,
            seen_32770: true,
            seen_name: false,
            retries,
        };
        let mut retries = note_foreground_retries();
        for i in 0..DLG_RETRIES {
            let plan = plan_watch(building(retries), true);
            assert!(plan.arm_retry, "look {i}");
            assert!(plan.write_retries);
            assert!(!plan.want_hotkey);
            assert!(!plan.clear_seen);
            assert_eq!(plan.retries, retries - 1);
            retries = plan.retries;
        }
        assert_eq!(retries, 0);
        let done = plan_watch(building(0), true);
        assert!(!done.arm_retry);
        assert!(done.clear_seen);
        assert!(!done.want_hotkey);
    }

    #[test]
    fn a_lagging_foreground_keeps_the_hotkey_until_the_dialog_is_gone() {
        let lagged = DialogSnap {
            setting_on: true,
            chord_ok: true,
            fg_dialog: false,
            fg_32770: false,
            seen_set: true,
            seen_alive: true,
            seen_32770: true,
            seen_name: true,
            retries: DLG_RETRIES,
        };
        let kept = plan_watch(lagged, false);
        assert!(kept.want_hotkey);
        assert!(!kept.clear_seen);
        assert!(!kept.arm_retry);
        assert!(!kept.write_retries);
        assert_eq!(kept.retries, DLG_RETRIES);
        let registered = plan_watch(lagged, true);
        assert!(registered.want_hotkey && !registered.arm_retry);
        assert_eq!(registered.retries, DLG_RETRIES);

        let closed = plan_watch(
            DialogSnap {
                seen_alive: false,
                seen_32770: false,
                seen_name: false,
                fg_dialog: false,
                fg_32770: false,
                ..lagged
            },
            false,
        );
        assert!(closed.clear_seen);
        assert!(!closed.want_hotkey);
        assert!(!closed.arm_retry);

        let notepad = plan_watch(
            DialogSnap {
                seen_alive: true,
                seen_32770: false,
                seen_name: false,
                fg_dialog: false,
                fg_32770: false,
                ..lagged
            },
            true,
        );
        assert!(notepad.clear_seen);
        assert!(!notepad.want_hotkey);

        let fg = plan_watch(
            DialogSnap {
                fg_dialog: true,
                fg_32770: true,
                seen_alive: false,
                seen_name: false,
                ..lagged
            },
            true,
        );
        assert!(fg.want_hotkey);
        assert!(fg.clear_seen);
        assert!(!fg.arm_retry);

        let off = plan_watch(
            DialogSnap {
                setting_on: false,
                ..lagged
            },
            true,
        );
        assert!(!off.want_hotkey && !off.arm_retry && !off.clear_seen);
        let bare = plan_watch(
            DialogSnap {
                chord_ok: false,
                ..lagged
            },
            true,
        );
        assert!(!bare.want_hotkey && !bare.arm_retry);
    }

    #[test]
    fn jump_text_keeps_a_drive_root_and_drops_other_slashes() {
        assert_eq!(
            jump_text(r"C:\WORK\pgtest\jump-a\"),
            r"C:\WORK\pgtest\jump-a"
        );
        assert_eq!(jump_text(r"C:\"), r"C:\");
        assert_eq!(jump_text(r"C:\\"), r"C:\");
        assert_eq!(
            jump_text("C:/WORK/pgtest/jump-b/"),
            r"C:\WORK\pgtest\jump-b"
        );
        assert_eq!(
            dedupe_key(r"C:\WORK\pgtest\jump-a\"),
            dedupe_key(r"c:\work\pgtest\jump-a")
        );
        assert_eq!(jump_text(r"\\server\share\"), r"\\server\share");
    }

    #[test]
    fn restore_keeps_names_and_filters_not_folders() {
        assert!(!should_restore(""));
        assert!(!should_restore("   "));
        assert!(should_restore("notes.txt"));
        assert!(should_restore("*.txt"));
        assert!(!should_restore(r"C:\WORK\pgtest\jump-a"));
        assert!(!should_restore(r"\\server\share"));
        assert_eq!(menu_label(r"C:\A & B"), "A && B\tC:\\A && B");
    }

    fn pane(path: &str) -> JumpPane {
        JumpPane {
            path: path.to_owned(),
            searching: false,
            covered: false,
        }
    }

    fn window(tabs: Vec<JumpTab>, active: usize) -> JumpWindow {
        JumpWindow { tabs, active }
    }

    #[test]
    fn folders_start_at_the_active_pane_and_skip_virtual_places() {
        let front = window(
            vec![
                JumpTab {
                    active: 1,
                    panes: vec![
                        pane(r"C:\WORK\pgtest\jump-a\"),
                        pane(r"C:\WORK\pgtest\jump-b"),
                    ],
                },
                JumpTab {
                    active: 0,
                    panes: vec![pane(r"D:\only")],
                },
            ],
            0,
        );
        let other = window(
            vec![JumpTab {
                active: 0,
                panes: vec![pane(r"c:\work\pgtest\jump-b"), pane(r"\\server\share")],
            }],
            0,
        );
        assert_eq!(
            ordered_folders(&[front.clone(), other.clone()], 0),
            vec![
                r"C:\WORK\pgtest\jump-b".to_owned(),
                r"C:\WORK\pgtest\jump-a".to_owned(),
                r"D:\only".to_owned(),
                r"\\server\share".to_owned(),
            ]
        );
        assert_eq!(
            ordered_folders(&[front, other], 1),
            vec![
                r"c:\work\pgtest\jump-b".to_owned(),
                r"\\server\share".to_owned(),
                r"C:\WORK\pgtest\jump-a".to_owned(),
                r"D:\only".to_owned(),
            ]
        );
        assert!(ordered_folders(&[], 3).is_empty());
        let virtual_only = window(
            vec![JumpTab {
                active: 0,
                panes: vec![pane("::{20D04FE0-3AEA-1069-A2D8-08002B30309D}")],
            }],
            0,
        );
        assert!(ordered_folders(&[virtual_only], 0).is_empty());
    }

    #[test]
    fn tetra_skips_pages_search_share_lists_and_archives() {
        let skipped = window(
            vec![JumpTab {
                active: 0,
                panes: vec![
                    pane(r"\\server"),
                    pane(r"\\server\"),
                    pane(r"\\wsl$"),
                    pane(r"\\wsl.localhost\"),
                    pane("shell:Desktop"),
                    pane(r"C:\docs\notes.zip"),
                    pane(r"C:\docs\notes.zip\inside"),
                    JumpPane {
                        path: r"C:\search".into(),
                        searching: true,
                        covered: false,
                    },
                ],
            }],
            0,
        );
        assert!(ordered_folders(&[skipped], 0).is_empty());
        let covered = window(
            vec![JumpTab {
                active: 0,
                panes: vec![
                    JumpPane {
                        path: r"C:\under-home".into(),
                        searching: false,
                        covered: true,
                    },
                    pane(r"C:\beside"),
                ],
            }],
            0,
        );
        assert!(
            ordered_folders(&[covered], 0).is_empty(),
            "a page covers the whole tab"
        );
        let wsl = window(
            vec![JumpTab {
                active: 0,
                panes: vec![pane(r"\\wsl$\Ubuntu\home")],
            }],
            0,
        );
        assert_eq!(
            ordered_folders(&[wsl], 0),
            vec![r"\\wsl$\Ubuntu\home".to_owned()]
        );
    }

    #[test]
    fn chord_usable_accepts_any_modifier() {
        #[cfg(windows)]
        {
            let bare = Policy {
                enabled: true,
                capturing: false,
                ctrl: false,
                alt: false,
                shift: false,
                win: false,
                vk: 0x47,
            };
            assert!(!chord_usable(&bare));
            assert!(chord_usable(&Policy {
                shift: true,
                ..bare
            }));
            assert!(chord_usable(&Policy {
                ctrl: true,
                alt: true,
                vk: 0x47,
                ..bare
            }));
        }
    }
}
