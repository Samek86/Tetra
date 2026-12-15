//! Alt+Z, from any program, while Tetra is running: the path on the clipboard.
//!
//! A folder opens in a new tab of the window used last (or a window, when none is open) and that
//! window comes forward. A file opens with its default app and Tetra stays where it is. A file
//! that would run (a program, a script, a shortcut) is not opened: its folder opens with it
//! selected, so a copied installer can't run from Alt+Z. Anything else — not a path, or a path
//! that is not there — brings the window forward and says so.
//! The same shape as Maguro (`Samek86/grids`, `src/cliphot.rs` and `src/clippath.rs`).
//!
//! The key is the command [`COMMAND_ID`] (Alt+Z unless changed in Keyboard shortcuts) and is
//! registered with the system, like [`crate::global_hotkey`]. Settings › General turns it off.
//! A key another program already has is logged and tried again every few seconds, so it starts
//! working once that program lets it go. Tetra keeps running either way.
//! While a shortcut is being recorded the key is given back, so the recording can see it.

use std::any::Any;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, Entity, Global};
use rust_i18n::t;

use crate::clippath::{self, ClipPlan, Probe};
use crate::explorer::Services;
use crate::platform::hotkey::{Chord, HotkeyError};
use crate::settings::SettingsStore;
use crate::shell::Shell;
/// The command whose key this is (`commands.rs`).
pub(crate) const COMMAND_ID: &str = "open_clipboard_path";

gpui::actions!(
    clipboard_hotkey,
    [
        /// Open the folder or file path on the clipboard.
        OpenClipboardPath
    ]
);

/// What registers a key with the system: [`SystemBackend`], or a fake in tests.
pub(crate) trait Backend {
    fn register(
        &self,
        chord: &Chord,
        presses: flume::Sender<()>,
    ) -> Result<Box<dyn Any>, HotkeyError>;
}

/// The operating system's global keys.
pub(crate) struct SystemBackend;

impl Backend for SystemBackend {
    #[cfg(windows)]
    fn register(
        &self,
        chord: &Chord,
        presses: flume::Sender<()>,
    ) -> Result<Box<dyn Any>, HotkeyError> {
        crate::platform::hotkey::register(chord, presses).map(|r| Box::new(r) as Box<dyn Any>)
    }

    #[cfg(not(windows))]
    fn register(&self, _: &Chord, _: flume::Sender<()>) -> Result<Box<dyn Any>, HotkeyError> {
        Err(HotkeyError::Unsupported)
    }
}

/// The key registered now, why a key that was asked for isn't, and whether shortcut recording
/// has the key for a moment. Changed through `cx.global_mut`. The backend stays here so
/// recording can register the key again.
#[derive(Default)]
pub(crate) struct State {
    chord: Option<String>,
    registration: Option<Box<dyn Any>>,
    failed: Option<(String, HotkeyError)>,
    /// Shortcut recording is waiting for a key: the hotkey is unregistered until it ends.
    capturing: bool,
    /// A retry is already waiting. One is enough while the key stays taken.
    retrying: bool,
    backend: Option<Rc<dyn Backend>>,
    presses: Option<flume::Sender<()>>,
}

impl Global for State {}

/// Why `chord` (a stored spelling) is not registered, when it was asked for and failed.
pub(crate) fn failure(chord: &str, cx: &App) -> Option<HotkeyError> {
    let state = cx.try_global::<State>()?;
    state
        .failed
        .as_ref()
        .filter(|(failed, _)| failed == chord)
        .map(|(_, err)| err.clone())
}

/// Gives the key back while a shortcut is recorded, and registers it again when recording ends.
pub(crate) fn set_capturing(on: bool, cx: &mut App) {
    if !cx.has_global::<State>() {
        return;
    }
    if cx.global::<State>().capturing == on {
        return;
    }
    cx.global_mut::<State>().capturing = on;
    if let Some(store) = SettingsStore::try_global(cx) {
        sync(&store, cx);
    }
}

/// Keeps the registration in step with the setting and the shortcut. Each press runs `on_press`.
/// Once per process, UI thread.
pub(crate) fn follow(
    store: &Entity<SettingsStore>,
    backend: Rc<dyn Backend>,
    on_press: impl Fn(&mut App) + 'static,
    cx: &mut App,
) {
    let (tx, rx) = flume::bounded::<()>(4);
    cx.spawn(async move |cx| {
        while rx.recv_async().await.is_ok() {
            cx.update(&on_press);
        }
    })
    .detach();
    cx.set_global(State {
        backend: Some(backend),
        presses: Some(tx),
        ..State::default()
    });
    cx.on_app_quit(|cx| {
        if cx.has_global::<State>() {
            cx.global_mut::<State>().registration = None;
        }
        async {}
    })
    .detach();
    let follow_setting = |store: &Entity<SettingsStore>, cx: &mut App| {
        sync(store, cx);
    };
    follow_setting(store, cx);
    cx.observe(store, move |store, cx| follow_setting(&store, cx))
        .detach();
}

/// Registers, replaces or gives back the key to match the setting and the shortcut.
fn sync(store: &Entity<SettingsStore>, cx: &mut App) {
    let (enabled, key) = {
        let settings = &store.read(cx).settings;
        let key = crate::commands::find(COMMAND_ID).and_then(|command| {
            crate::commands::keys_of(command, &settings.shortcuts)
                .into_iter()
                .next()
                .and_then(|key| crate::commands::canonical(&key))
        });
        (settings.clipboard_hotkey, key)
    };
    let capturing = cx.try_global::<State>().is_some_and(|s| s.capturing);
    let wanted = (enabled && !capturing).then_some(key).flatten();
    let state = cx.global::<State>();
    // Already holding this key, or already not holding one we don't want.
    if state.chord == wanted && state.failed.is_none() {
        return;
    }
    let state = cx.global_mut::<State>();
    state.registration = None;
    state.failed = None;
    state.chord.clone_from(&wanted);
    let Some(wanted) = wanted else {
        if enabled && !capturing {
            log::info!("clipboard hotkey: no key, not registered");
        }
        return;
    };
    let (presses, backend) = {
        let state = cx.global::<State>();
        let Some((presses, backend)) = state
            .presses
            .clone()
            .zip(state.backend.as_ref().map(Rc::clone))
        else {
            return;
        };
        (presses, backend)
    };
    let result = Chord::parse(&wanted)
        .filter(Chord::has_command_modifier)
        .ok_or(HotkeyError::Unsupported)
        .and_then(|chord| backend.register(&chord, presses));
    let state = cx.global_mut::<State>();
    match result {
        Ok(registration) => {
            log::info!("clipboard hotkey: {wanted} registered");
            state.registration = Some(registration);
        }
        Err(err) => {
            // Another program already has the key: say so, and ask again later.
            log::warn!("clipboard hotkey: {wanted} not registered: {err}");
            state.failed = Some((wanted, err.clone()));
            if err == HotkeyError::Taken {
                arm_retry(cx);
            }
        }
    }
}

/// Asks again a few seconds later, while the key was taken. One wait at a time.
fn arm_retry(cx: &mut App) {
    if cx.global::<State>().retrying {
        return;
    }
    cx.global_mut::<State>().retrying = true;
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(3)).await;
        cx.update(|cx| {
            if !cx.has_global::<State>() {
                return;
            }
            cx.global_mut::<State>().retrying = false;
            let again = cx
                .global::<State>()
                .failed
                .as_ref()
                .is_some_and(|(_, err)| *err == HotkeyError::Taken)
                && !cx.global::<State>().capturing;
            if again && let Some(store) = SettingsStore::try_global(cx) {
                sync(&store, cx);
            }
        });
    })
    .detach();
}

/// Alt+Z, or whatever key the shortcut is now: read the clipboard off the UI thread and open it.
pub(crate) fn open(cx: &mut App, services: &Services) {
    let services = services.clone();
    let (tx, rx) = flume::bounded(1);
    crate::explorer::spawn_thread("clipboard-path", move || {
        let _ = tx.send(read_plan());
    });
    cx.spawn(async move |cx| {
        if let Ok(plan) = rx.recv_async().await {
            cx.update(|cx| apply(cx, &services, plan));
        }
    })
    .detach();
}

/// What the clipboard asked for, after parsing and looking at the path.
fn read_plan() -> Option<ClipPlan> {
    let (drop, text) = read_clipboard();
    let path = clippath::choose_clip(drop.as_deref(), text.as_deref(), expand_env)?;
    clippath::plan(&path, probe_path(&path))
}

/// The first dropped file and the Unicode text. A clipboard that will not open is empty.
fn read_clipboard() -> (Option<String>, Option<String>) {
    match crate::platform::sys::clipboard_drop_and_text() {
        Ok(pair) => pair,
        Err(err) => {
            log::info!("clipboard path: could not read the clipboard: {err}");
            (None, None)
        }
    }
}

/// `%USERPROFILE%` and the like, as Windows expands them. A `~` is left as it is.
fn expand_env(src: &str) -> String {
    crate::platform::sys::expand_environment(src)
}

/// A UNC path or a mapped drive is a folder without a stat: asking the disk can sit on the
/// redirector. Anything else is a directory, a file, or missing.
fn probe_path(path: &str) -> Probe {
    if skips_stat(path) {
        return Probe::Skip;
    }
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => Probe::Dir,
        Ok(_) => Probe::File,
        Err(_) => Probe::Missing,
    }
}

/// `\\server\share`, `\\?\UNC\...`, or a mapped drive letter. No network access.
/// `\\?\UNC\` is named here: the platform treats `\\?\` as a local extended path.
fn skips_stat(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() >= 8 && bytes[..8].eq_ignore_ascii_case(br"\\?\UNC\") {
        return true;
    }
    crate::platform::sys::is_network_path(std::path::Path::new(path))
}

/// Opens a plan the caller already decided. Alt+Z reads the clipboard and then calls this;
/// tests hand in the plan so they don't need the system clipboard.
#[cfg(test)]
pub(crate) fn open_plan(cx: &mut App, services: &Services, plan: Option<ClipPlan>) {
    apply(cx, services, plan);
}

fn apply(cx: &mut App, services: &Services, plan: Option<ClipPlan>) {
    match plan {
        Some(ClipPlan::Folder(folder)) => show_folder(cx, services, PathBuf::from(folder)),
        Some(ClipPlan::Reveal { folder, name }) => {
            reveal_file(cx, services, PathBuf::from(folder), name);
        }
        Some(ClipPlan::File(file)) => launch_file(cx, services, PathBuf::from(file)),
        None => show_miss(cx, services),
    }
}

/// A new tab in the window used last, then that window in front. No window yet: one opens on
/// the folder, the same way a second launch does.
fn show_folder(cx: &mut App, services: &Services, folder: PathBuf) {
    if let Some(host) = crate::app_windows::last_window(cx) {
        let shown = host.update(cx, |workspace, window, cx| {
            // Restore before the tab is built, so a minimized window has a real size, then
            // again after: opening the folder can give the foreground back.
            crate::app_windows::bring_to_front(window, None);
            workspace.open_clipboard_folder(folder.clone(), Vec::new(), window, cx);
            crate::app_windows::bring_to_front(window, None);
        });
        if shown.is_ok() {
            cx.activate(true);
            return;
        }
    }
    let now = std::time::Instant::now();
    crate::app_windows::open_in_front(cx, services, Some(folder), None, now, now);
}

/// A program, script or shortcut from the clipboard: its folder in a new tab, with it selected,
/// never `Shell::open`. No window yet: one opens on the folder with the file selected.
fn reveal_file(cx: &mut App, services: &Services, folder: PathBuf, name: String) {
    if let Some(host) = crate::app_windows::last_window(cx) {
        let shown = host.update(cx, |workspace, window, cx| {
            // Same order as `show_folder`: a minimized window needs its size before the tab.
            crate::app_windows::bring_to_front(window, None);
            workspace.open_clipboard_folder(
                folder.clone(),
                vec![Arc::from(name.as_str())],
                window,
                cx,
            );
            crate::app_windows::bring_to_front(window, None);
        });
        if shown.is_ok() {
            cx.activate(true);
            return;
        }
    }
    crate::open_request::open_target(
        cx,
        services,
        arke_core::takeover::Target::Folder(folder),
        std::slice::from_ref(&name),
        None,
    );
}

/// The shell's default handler. Tetra does not come forward. A failure does, with the miss note.
fn launch_file(cx: &mut App, services: &Services, path: PathBuf) {
    let shell = Arc::clone(&services.shell);
    let services = services.clone();
    let (tx, rx) = flume::bounded(1);
    crate::explorer::spawn_thread("clipboard-open", move || {
        let _ = tx.send(Shell::open(shell.as_ref(), &path, None));
    });
    cx.spawn(async move |cx| {
        let failed = !matches!(rx.recv_async().await, Ok(Ok(())));
        if failed {
            cx.update(|cx| show_miss(cx, &services));
        }
    })
    .detach();
}

/// The window comes forward and the active pane says the clipboard had nothing to open.
fn show_miss(cx: &mut App, services: &Services) {
    let text = t!("clipboard.path_missing").into_owned();
    log::info!("clipboard path: {text}");
    if note(cx, text.clone()) {
        return;
    }
    let now = std::time::Instant::now();
    crate::app_windows::open_in_front(cx, services, None, None, now, now);
    let _ = note(cx, text);
}

fn note(cx: &mut App, text: String) -> bool {
    let Some(host) = crate::app_windows::last_window(cx) else {
        return false;
    };
    let shown = host.update(cx, |workspace, window, cx| {
        crate::app_windows::bring_to_front(window, None);
        workspace.note_clipboard_miss(text, cx);
    });
    if shown.is_ok() {
        cx.activate(true);
    }
    shown.is_ok()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use gpui::TestAppContext;

    use super::*;

    #[derive(Default)]
    struct Fake {
        taken: RefCell<Vec<String>>,
        live: Rc<RefCell<Vec<String>>>,
        presses: RefCell<Option<flume::Sender<()>>>,
    }

    struct Held {
        live: Rc<RefCell<Vec<String>>>,
        key: String,
    }

    impl Drop for Held {
        fn drop(&mut self) {
            self.live.borrow_mut().retain(|k| *k != self.key);
        }
    }

    fn spell(chord: &Chord) -> String {
        format!(
            "{}{}{}{}{}",
            u8::from(chord.ctrl),
            u8::from(chord.alt),
            u8::from(chord.shift),
            u8::from(chord.win),
            chord.key
        )
    }

    impl Backend for Rc<Fake> {
        fn register(
            &self,
            chord: &Chord,
            presses: flume::Sender<()>,
        ) -> Result<Box<dyn Any>, HotkeyError> {
            let key = spell(chord);
            if self.taken.borrow().contains(&key) {
                return Err(HotkeyError::Taken);
            }
            self.live.borrow_mut().push(key.clone());
            *self.presses.borrow_mut() = Some(presses);
            Ok(Box::new(Held {
                live: Rc::clone(&self.live),
                key,
            }))
        }
    }

    fn start(cx: &mut TestAppContext) -> (Rc<Fake>, Rc<std::cell::Cell<u32>>) {
        let fake = Rc::new(Fake::default());
        let pressed = Rc::new(std::cell::Cell::new(0));
        cx.update(|cx| {
            let store = SettingsStore::init(None, cx);
            let counted = Rc::clone(&pressed);
            follow(
                &store,
                Rc::new(Rc::clone(&fake)),
                move |_| counted.set(counted.get() + 1),
                cx,
            );
        });
        (fake, pressed)
    }

    fn set_enabled(on: bool, cx: &mut TestAppContext) {
        cx.update(|cx| {
            SettingsStore::global(cx).update(cx, |store, cx| {
                store.update(|s| s.clipboard_hotkey = on, cx);
            });
        });
        cx.run_until_parked();
    }

    fn set_key(key: Option<&str>, cx: &mut TestAppContext) {
        cx.update(|cx| {
            SettingsStore::global(cx).update(cx, |store, cx| {
                store.update(
                    |s| match key {
                        Some(key) => {
                            s.shortcuts
                                .insert(COMMAND_ID.to_owned(), vec![key.to_owned()]);
                        }
                        None => {
                            s.shortcuts.insert(COMMAND_ID.to_owned(), Vec::new());
                        }
                    },
                    cx,
                );
            });
        });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn alt_z_is_registered_until_the_setting_is_off(cx: &mut TestAppContext) {
        let (fake, _) = start(cx);
        assert_eq!(*fake.live.borrow(), ["0100z"], "Alt+Z by default");
        set_enabled(false, cx);
        assert!(
            fake.live.borrow().is_empty(),
            "the setting gives the key back"
        );
        set_enabled(true, cx);
        assert_eq!(*fake.live.borrow(), ["0100z"]);
    }

    #[gpui::test]
    fn a_changed_shortcut_replaces_the_key(cx: &mut TestAppContext) {
        let (fake, _) = start(cx);
        set_key(Some("ctrl-alt-f"), cx);
        assert_eq!(*fake.live.borrow(), ["1100f"]);
        set_key(None, cx);
        assert!(
            fake.live.borrow().is_empty(),
            "a cleared shortcut registers nothing"
        );
    }

    #[gpui::test]
    fn a_press_runs_the_handler(cx: &mut TestAppContext) {
        let (fake, pressed) = start(cx);
        let sender = fake
            .presses
            .borrow()
            .clone()
            .expect("the key is registered");
        sender.send(()).unwrap();
        cx.run_until_parked();
        assert_eq!(pressed.get(), 1);
    }

    #[gpui::test]
    fn a_key_another_program_has_is_logged_and_not_kept(cx: &mut TestAppContext) {
        let (fake, _) = start(cx);
        fake.taken.borrow_mut().push("0100z".to_owned());
        // Already registered before the key was marked taken: drop it and ask again.
        set_key(Some("alt-z"), cx);
        // The default is alt-z, so storing the same key is not a change. Force a replace.
        set_key(Some("ctrl-alt-z"), cx);
        set_key(Some("alt-z"), cx);
        assert!(fake.live.borrow().is_empty());
        cx.update(|cx| {
            assert_eq!(failure("alt-z", cx), Some(HotkeyError::Taken));
        });
        set_key(Some("ctrl-alt-g"), cx);
        cx.update(|cx| assert_eq!(failure("alt-z", cx), None));
        assert_eq!(*fake.live.borrow(), ["1100g"]);
    }

    #[gpui::test]
    fn a_key_taken_at_startup_registers_once_it_is_free(cx: &mut TestAppContext) {
        let fake = Rc::new(Fake::default());
        fake.taken.borrow_mut().push("0100z".to_owned());
        cx.update(|cx| {
            let store = SettingsStore::init(None, cx);
            follow(&store, Rc::new(Rc::clone(&fake)), |_| {}, cx);
        });
        cx.run_until_parked();
        assert!(fake.live.borrow().is_empty(), "taken at startup");
        cx.update(|cx| assert_eq!(failure("alt-z", cx), Some(HotkeyError::Taken)));
        fake.taken.borrow_mut().clear();
        cx.executor().advance_clock(Duration::from_secs(3));
        cx.run_until_parked();
        assert_eq!(*fake.live.borrow(), ["0100z"]);
        cx.update(|cx| assert_eq!(failure("alt-z", cx), None));
    }

    #[gpui::test]
    fn recording_a_shortcut_gives_the_key_back(cx: &mut TestAppContext) {
        let (fake, _) = start(cx);
        cx.update(|cx| set_capturing(true, cx));
        assert!(fake.live.borrow().is_empty());
        cx.update(|cx| set_capturing(false, cx));
        assert_eq!(*fake.live.borrow(), ["0100z"]);
    }
}
