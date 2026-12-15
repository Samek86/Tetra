//! The dialog-jump watcher, on a thread of its own.
//!
//! GPUI does not deliver `WM_HOTKEY`, and a menu shown from the UI thread loses the foreground
//! right `WM_HOTKEY` gave the thread that registered the key. This thread installs the foreground
//! hook, registers `Ctrl+Alt+G` only while a foreign file dialog is in front, shows the folder
//! menu, and types the path. Maguro does the same work on its UI thread (`src/dialogjump.rs`).
//!
//! The hotkey id is 1. Maguro uses 2 because 1 on that thread is Win+Shift+E; nothing else is
//! registered here.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use arke_core::wide;
use parking_lot::Mutex;
use windows::Win32::Foundation::{
    ERROR_HOTKEY_ALREADY_REGISTERED, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, TRUE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    AttachThreadInput, GetCurrentProcessId, GetCurrentThreadId,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Controls::EM_SETSEL;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
    RegisterHotKey, SendInput, SetFocus, UnregisterHotKey, VIRTUAL_KEY, VK_RETURN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    EVENT_SYSTEM_FOREGROUND, EnumChildWindows, GUITHREADINFO, GetClassNameW, GetDlgCtrlID,
    GetForegroundWindow, GetGUIThreadInfo, GetMessageW, GetParent, GetWindowRect,
    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IDC_ARROW, IsWindow, KillTimer,
    LoadCursorW, MF_STRING, MSG, PM_NOREMOVE, PeekMessageW, PostMessageW, PostThreadMessageW,
    RegisterClassW, SW_SHOW, SendMessageW, SetForegroundWindow, SetTimer, SetWindowTextW,
    ShowWindow, TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, TPM_TOPALIGN, TrackPopupMenu,
    TranslateMessage, WINEVENT_OUTOFCONTEXT, WM_APP, WM_HOTKEY, WM_NULL, WM_QUIT, WM_TIMER,
    WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{BOOL, Owned, PCWSTR, w};

use crate::dialog_jump::{
    DialogSnap, DialogSource, Policy, chord_usable, dedupe_key, dialog_source, jump_text,
    looks_like_file_dialog, menu_label, name_box_rank, note_foreground_retries, plan_watch,
    should_restore,
};

const WATCH_MS: u32 = 400;
const RETRY_MS: u32 = 200;
const RESTORE_MS: u32 = 200;
const RESTORE_TICKS: u8 = 12;
const TIMER_WATCH: usize = 1;
const TIMER_RETRY: usize = 2;
const TIMER_RESTORE: usize = 3;
/// The one hotkey this thread registers.
const HOTKEY_ID: i32 = 1;
const WM_POLICY: u32 = WM_APP;
const WM_JUMP: u32 = WM_APP + 1;

struct Shared {
    policy: Mutex<Policy>,
    folders: Mutex<Vec<String>>,
    thread: AtomicU32,
    refresh: flume::Sender<()>,
}

/// The watcher. Dropping it does not end the thread; [`Watch::stop`] does, and startup's quit
/// path calls it. A second stop does nothing.
pub(crate) struct Watch {
    shared: Arc<Shared>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

/// Starts the watcher. `folders` is the list until the UI thread sends a newer one on
/// `refresh`. `policy` is what the first pass registers from.
pub(crate) fn start(folders: Vec<String>, refresh: flume::Sender<()>, policy: Policy) -> Watch {
    let shared = Arc::new(Shared {
        policy: Mutex::new(policy),
        folders: Mutex::new(folders),
        thread: AtomicU32::new(0),
        refresh,
    });
    let (ready_tx, ready_rx) = flume::bounded(1);
    let thread_shared = Arc::clone(&shared);
    let spawned = std::thread::Builder::new()
        .name("dialog-jump".into())
        .spawn(move || thread_main(thread_shared, &ready_tx));
    let thread = match spawned {
        Ok(thread) => {
            // The thread has a queue before this returns, so a policy posted next is not lost.
            let _ = ready_rx.recv_timeout(Duration::from_secs(2));
            Some(thread)
        }
        Err(err) => {
            log::warn!("dialog jump: could not start its thread: {err}");
            None
        }
    };
    Watch {
        shared,
        thread: Mutex::new(thread),
    }
}

impl Watch {
    /// Replaces the chord and the switches, and wakes the watcher to apply them.
    pub(crate) fn set_policy(&self, policy: Policy) {
        *self.shared.policy.lock() = policy;
        self.wake(WM_POLICY);
    }

    /// Replaces the folder list. The next menu reads it; nothing is woken.
    pub(crate) fn set_folders(&self, folders: Vec<String>) {
        *self.shared.folders.lock() = folders;
    }

    /// The command palette asked for the menu. No dialog in front: the watcher does nothing.
    pub(crate) fn nudge(&self) {
        self.wake(WM_JUMP);
    }

    /// Posts quit and joins the thread. A second call does nothing.
    pub(crate) fn stop(&self) {
        let id = self.shared.thread.swap(0, Ordering::AcqRel);
        if id != 0 {
            // SAFETY: `id` is the watcher thread, or a thread that has already ended.
            let posted = unsafe { PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0)) };
            if let Err(err) = posted {
                log::warn!("dialog jump: could not stop its thread: {err}");
            }
        }
        let thread = self.thread.lock().take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }

    fn wake(&self, message: u32) {
        let id = self.shared.thread.load(Ordering::Acquire);
        if id == 0 {
            return;
        }
        // SAFETY: `id` is the watcher thread. A thread that already ended makes this fail.
        let _ = unsafe { PostThreadMessageW(id, message, WPARAM(0), LPARAM(0)) };
    }
}

struct Engine {
    shared: Arc<Shared>,
    hook: HWINEVENTHOOK,
    live: bool,
    vk: u32,
    mods: u32,
    logged_fail: bool,
    pending: Option<Pending>,
    seen: HWND,
    retries: u8,
    /// The menu pumps messages on this thread. A nested hotkey returns.
    busy: bool,
}

#[derive(Clone)]
struct Pending {
    dialog: HWND,
    previous: String,
    folder: String,
    left: u8,
}

struct Best {
    rank: u8,
    hwnd: HWND,
}

#[derive(Clone, Copy)]
struct WinLook {
    alive: bool,
    class_32770: bool,
    foreign_name: bool,
}

impl WinLook {
    const fn dead() -> Self {
        Self {
            alive: false,
            class_32770: false,
            foreign_name: false,
        }
    }
}

thread_local! {
    static STATE: RefCell<Option<Engine>> = const { RefCell::new(None) };
}

fn with_engine<R>(f: impl FnOnce(&mut Engine) -> R) -> Option<R> {
    STATE.with(|state| state.borrow_mut().as_mut().map(f))
}

fn thread_main(shared: Arc<Shared>, ready: &flume::Sender<()>) {
    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid out pointer; `PM_NOREMOVE` leaves the queue as it is.
    let _ = unsafe { PeekMessageW(&raw mut msg, None, 0, 0, PM_NOREMOVE) };
    // SAFETY: no arguments.
    let id = unsafe { GetCurrentThreadId() };
    shared.thread.store(id, Ordering::Release);
    STATE.with(|state| {
        *state.borrow_mut() = Some(Engine {
            shared: Arc::clone(&shared),
            hook: HWINEVENTHOOK::default(),
            live: false,
            vk: 0,
            mods: 0,
            logged_fail: false,
            pending: None,
            seen: HWND::default(),
            retries: 0,
            busy: false,
        });
    });
    ensure_class();
    ensure_hook();
    arm_timer(TIMER_WATCH, WATCH_MS);
    reconcile(true);
    let _ = ready.send(());
    loop {
        // SAFETY: `msg` is a valid out pointer for this thread's own queue.
        let got = unsafe { GetMessageW(&raw mut msg, None, 0, 0) };
        if got.0 <= 0 {
            break;
        }
        dispatch(&msg);
    }
    cleanup();
}

fn dispatch(msg: &MSG) {
    match msg.message {
        WM_HOTKEY | WM_JUMP => on_hotkey(),
        WM_POLICY => reconcile(true),
        WM_TIMER => on_timer(msg.wParam.0),
        _ => {
            // SAFETY: `msg` came from `GetMessageW`.
            let _ = unsafe { TranslateMessage(&raw const *msg) };
            // SAFETY: `msg` came from `GetMessageW`.
            unsafe { DispatchMessageW(&raw const *msg) };
        }
    }
}

fn cleanup() {
    drop_hotkey();
    kill_timer(TIMER_WATCH);
    kill_timer(TIMER_RETRY);
    kill_timer(TIMER_RESTORE);
    let hook = with_engine(|engine| engine.hook).unwrap_or_default();
    if !hook.is_invalid() {
        // SAFETY: the hook this thread installed.
        let _ = unsafe { UnhookWinEvent(hook) };
    }
    STATE.with(|state| {
        state.borrow_mut().take();
    });
}

fn ensure_hook() {
    let invalid = with_engine(|engine| engine.hook.is_invalid()).unwrap_or(true);
    if !invalid {
        return;
    }
    // SAFETY: an out-of-context hook. Windows calls `on_foreground` on this thread, which has a
    // message loop, and loads nothing into other processes. Tetra's own windows are not skipped:
    // when one of them comes forward the key has to be given back.
    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };
    if hook.is_invalid() {
        log::warn!("dialog jump: cannot watch the foreground window");
    }
    with_engine(|engine| engine.hook = hook);
}

/// # Safety
/// Called by Windows on the watcher thread. `hwnd` is the window that came forward, or null
/// when Windows did not name one.
unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    let seen = if missing(hwnd) { foreground() } else { hwnd };
    with_engine(|engine| {
        engine.seen = seen;
        engine.retries = note_foreground_retries();
    });
    reconcile(true);
}

fn reconcile(count_retry: bool) {
    let Some(shared) = with_engine(|engine| Arc::clone(&engine.shared)) else {
        return;
    };
    let policy = *shared.policy.lock();
    let fg = foreground();
    let (seen, retries) =
        with_engine(|engine| (engine.seen, engine.retries)).unwrap_or_else(|| (HWND::default(), 0));
    let fg_look = look_at(fg);
    let seen_set = !missing(seen);
    let seen_look = if !seen_set {
        WinLook::dead()
    } else if seen == fg {
        fg_look
    } else {
        look_at(seen)
    };
    let plan = plan_watch(
        DialogSnap {
            setting_on: policy.enabled,
            chord_ok: chord_usable(&policy),
            fg_dialog: fg_look.foreign_name,
            fg_32770: fg_look.class_32770,
            seen_set,
            seen_alive: seen_look.alive,
            seen_32770: seen_look.class_32770,
            seen_name: seen_look.foreign_name,
            retries,
        },
        count_retry,
    );
    with_engine(|engine| {
        if plan.clear_seen && engine.seen == seen {
            engine.seen = HWND::default();
        }
        if plan.write_retries {
            engine.retries = plan.retries;
        }
    });
    apply(&policy, plan.want_hotkey);
    if plan.arm_retry {
        arm_timer(TIMER_RETRY, RETRY_MS);
    }
    if policy.enabled && (fg_look.class_32770 || seen_set) {
        let _ = shared.refresh.try_send(());
    }
}

fn apply(policy: &Policy, want: bool) {
    let mods = hotkey_mods(policy);
    let usable = chord_usable(policy) && policy.enabled && !policy.capturing;
    if !want || !usable {
        drop_hotkey();
        return;
    }
    let same = with_engine(|engine| engine.live && engine.vk == policy.vk && engine.mods == mods)
        .unwrap_or(false);
    if same {
        return;
    }
    drop_hotkey();
    with_engine(|engine| engine.logged_fail = false);
    let modifiers = HOT_KEY_MODIFIERS(mods);
    // SAFETY: this thread's queue exists. The key is posted here, and dropped again by
    // `drop_hotkey` or when the thread ends.
    let registered = unsafe { RegisterHotKey(None, HOTKEY_ID, modifiers, policy.vk) };
    match registered {
        Ok(()) => {
            with_engine(|engine| {
                engine.live = true;
                engine.vk = policy.vk;
                engine.mods = mods;
                engine.logged_fail = false;
            });
        }
        Err(err) => {
            let taken = err.code() == ERROR_HOTKEY_ALREADY_REGISTERED.to_hresult();
            let first = with_engine(|engine| {
                let first = !engine.logged_fail;
                engine.logged_fail = true;
                engine.live = false;
                first
            })
            .unwrap_or(false);
            if first {
                log::warn!(
                    "dialog jump: the chord is not registered ({}); {}",
                    err,
                    if taken {
                        "another program has it"
                    } else {
                        "RegisterHotKey failed"
                    }
                );
            }
        }
    }
}

fn hotkey_mods(policy: &Policy) -> u32 {
    let mut mods = MOD_NOREPEAT.0;
    if policy.ctrl {
        mods |= MOD_CONTROL.0;
    }
    if policy.alt {
        mods |= MOD_ALT.0;
    }
    if policy.shift {
        mods |= MOD_SHIFT.0;
    }
    if policy.win {
        mods |= MOD_WIN.0;
    }
    mods
}

fn drop_hotkey() {
    let live = with_engine(|engine| engine.live).unwrap_or(false);
    if live {
        // SAFETY: the key this thread registered, or one already gone.
        let _ = unsafe { UnregisterHotKey(None, HOTKEY_ID) };
    }
    with_engine(|engine| {
        engine.live = false;
        engine.vk = 0;
        engine.mods = 0;
    });
}

fn on_timer(id: usize) {
    if id == TIMER_RETRY {
        kill_timer(TIMER_RETRY);
        reconcile(true);
    } else if id == TIMER_WATCH {
        // Do not spend a retry, and do not drop a key `seen` just registered.
        reconcile(false);
    } else if id == TIMER_RESTORE {
        restore_tick();
    }
}

fn arm_timer(id: usize, ms: u32) {
    // SAFETY: a thread timer, so `WM_TIMER` arrives on this thread.
    let _ = unsafe { SetTimer(None, id, ms, None) };
}

fn kill_timer(id: usize) {
    // SAFETY: a thread timer this thread set, or one that was never set.
    let _ = unsafe { KillTimer(None, id) };
}

/// One press. The menu pumps this thread's queue, so a nested call returns. The borrow of the
/// thread state is not held across the menu: the foreground hook runs during it.
fn on_hotkey() {
    let busy = with_engine(|engine| engine.busy).unwrap_or(true);
    if busy {
        return;
    }
    with_engine(|engine| engine.busy = true);
    let _guard = BusyGuard;
    let Some(shared) = with_engine(|engine| Arc::clone(&engine.shared)) else {
        return;
    };
    let policy = *shared.policy.lock();
    if !policy.enabled || policy.capturing {
        return;
    }
    let fg = foreground();
    let seen = with_engine(|engine| engine.seen).unwrap_or_default();
    let fg_look = look_at(fg);
    let seen_look = if missing(seen) {
        WinLook::dead()
    } else {
        look_at(seen)
    };
    let dialog = match dialog_source(
        fg_look.foreign_name,
        seen_look.alive && seen_look.foreign_name,
    ) {
        DialogSource::Foreground => Some(fg),
        DialogSource::Seen => Some(seen),
        DialogSource::None => None,
    };
    let Some(dialog) = dialog else {
        reconcile(true);
        return;
    };
    let folders = shared.folders.lock().clone();
    if folders.is_empty() {
        return;
    }
    if let Some(path) = popup(dialog, &folders) {
        let _ = navigate(dialog, &path);
    }
}

struct BusyGuard;

impl Drop for BusyGuard {
    fn drop(&mut self) {
        with_engine(|engine| engine.busy = false);
    }
}

fn popup(dialog: HWND, folders: &[String]) -> Option<String> {
    if folders.is_empty() || missing(dialog) {
        return None;
    }
    ensure_class();
    let pt = menu_origin(dialog);
    let host = popup_host(pt)?;
    // SAFETY: the menu host this thread just created. Foreground rights came with `WM_HOTKEY`.
    let _ = unsafe { SetForegroundWindow(host) };
    let pick = show_menu(host, pt, folders);
    destroy_window(host);
    pick.and_then(|id| folders.get(id.wrapping_sub(1)).cloned())
}

fn show_menu(host: HWND, pt: POINT, folders: &[String]) -> Option<usize> {
    // SAFETY: a new popup menu; nothing is passed.
    let Ok(menu) = (unsafe { CreatePopupMenu() }) else {
        return None;
    };
    // SAFETY: the menu was just created and only this function holds it.
    let menu = unsafe { Owned::new(menu) };
    for (i, path) in folders.iter().enumerate() {
        let label = wide(menu_label(path));
        // SAFETY: the menu is ours; `label` is NUL-terminated and lives for the call.
        let _ = unsafe { AppendMenuW(*menu, MF_STRING, i + 1, PCWSTR(label.as_ptr())) };
    }
    // SAFETY: the menu and the host are ours. The call returns once the menu closes.
    let chosen = unsafe {
        TrackPopupMenu(
            *menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_LEFTALIGN | TPM_TOPALIGN,
            pt.x,
            pt.y,
            None,
            host,
            None,
        )
    };
    // SAFETY: wakes the menu's loop so it returns. The host is ours.
    let _ = unsafe { PostMessageW(Some(host), WM_NULL, WPARAM(0), LPARAM(0)) };
    let id = chosen.0;
    (id > 0).then_some(id as usize)
}

fn popup_host(pt: POINT) -> Option<HWND> {
    let instance = instance()?;
    // SAFETY: a 1×1 topmost popup of the class registered above. It has to be allowed to
    // activate: a no-activate owner shows the menu but arrows and Enter never choose a row.
    let created = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            w!("TetraDlgJump"),
            w!(""),
            WS_POPUP,
            pt.x,
            pt.y,
            1,
            1,
            None,
            None,
            Some(instance),
            None,
        )
    };
    let Ok(created) = created else {
        return None;
    };
    if missing(created) {
        return None;
    }
    // SAFETY: the window just created.
    let _ = unsafe { ShowWindow(created, SW_SHOW) };
    Some(created)
}

fn destroy_window(hwnd: HWND) {
    // SAFETY: a window this thread created.
    let _ = unsafe { DestroyWindow(hwnd) };
}

fn menu_origin(dialog: HWND) -> POINT {
    let mut rc = RECT::default();
    // SAFETY: `rc` is a valid out pointer.
    if unsafe { GetWindowRect(dialog, &raw mut rc) }.is_err() {
        return POINT { x: 40, y: 40 };
    }
    let mut x = rc.left + 16;
    let mut y = rc.top + 40;
    let mut info = MONITORINFO {
        cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).unwrap_or(0),
        ..MONITORINFO::default()
    };
    // SAFETY: the monitor nearest the dialog; `info.cbSize` is set.
    let monitor: HMONITOR = unsafe { MonitorFromWindow(dialog, MONITOR_DEFAULTTONEAREST) };
    // SAFETY: `info` is a valid out pointer with `cbSize` set.
    let on_monitor = unsafe { GetMonitorInfoW(monitor, &raw mut info) }.as_bool();
    if on_monitor {
        let work = info.rcWork;
        if x > work.right - 80 {
            x = work.right - 80;
        }
        if y > work.bottom - 80 {
            y = work.bottom - 80;
        }
        if x < work.left {
            x = work.left;
        }
        if y < work.top {
            y = work.top;
        }
    }
    POINT { x, y }
}

fn navigate(dialog: HWND, path: &str) -> bool {
    if missing(dialog) || !window_alive(dialog) {
        return false;
    }
    let Some(edit) = filename_edit(dialog) else {
        return false;
    };
    let previous = window_text(edit);
    let typed = jump_text(path);
    if typed.is_empty() {
        return false;
    }
    // The dialog was found before the menu opened. Capture its PID now, then check it again
    // after focusing: an HWND can be reused by an unrelated window in the meantime.
    let pid = window_pid(dialog);
    if pid == 0 || class_of(dialog) != "#32770" {
        return false;
    }
    let thread = window_thread(dialog);
    // SAFETY: no arguments.
    let mine = unsafe { GetCurrentThreadId() };
    let attached = thread != 0 && thread != mine && attach_input(mine, thread, true);
    focus_edit(dialog, edit);
    if !dialog_ready(dialog, edit, pid) {
        if attached {
            let _ = attach_input(mine, thread, false);
        }
        return false;
    }
    let typed_ok = type_text(&typed);
    let mut enter_ok = false;
    if typed_ok {
        // The dialog has to take the characters before Enter. Same-batch Enter can hit the
        // menu host instead of the edit.
        std::thread::sleep(Duration::from_millis(60));
        focus_edit(dialog, edit);
        if dialog_ready(dialog, edit, pid) {
            enter_ok = tap_enter();
        }
    }
    if attached {
        let _ = attach_input(mine, thread, false);
    }
    if typed_ok && should_restore(&previous) {
        schedule_restore(dialog, previous, typed);
    }
    typed_ok && enter_ok
}

/// The dialog is still the file dialog that was found, is in front, and its filename edit has
/// the keyboard focus. `SendInput` goes to the focused window, so this gates every batch.
fn dialog_ready(dialog: HWND, edit: HWND, pid: u32) -> bool {
    window_alive(dialog)
        && class_of(dialog) == "#32770"
        && window_pid(dialog) == pid
        && foreground() == dialog
        && focused_window() == edit
}

/// The window with keyboard focus on the foreground thread, or null when there is none.
fn focused_window() -> HWND {
    let mut info = GUITHREADINFO {
        cbSize: u32::try_from(std::mem::size_of::<GUITHREADINFO>()).unwrap_or(0),
        ..GUITHREADINFO::default()
    };
    // SAFETY: `info` is a valid out pointer with `cbSize` set; thread 0 is the foreground thread.
    if unsafe { GetGUIThreadInfo(0, &raw mut info) }.is_err() {
        return HWND::default();
    }
    info.hwndFocus
}

fn focus_edit(dialog: HWND, edit: HWND) {
    // A blank key lets this thread move the foreground back to the dialog after the menu.
    let nudge = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0::default(),
    };
    let _ = send_inputs(&[nudge]);
    // SAFETY: the dialog the path is typed into.
    let _ = unsafe { SetForegroundWindow(dialog) };
    // SAFETY: its filename edit.
    let _ = unsafe { SetFocus(Some(edit)) };
    // SAFETY: select the whole filename so the typed path replaces it.
    let _ = unsafe { SendMessageW(edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1))) };
}

fn type_text(path: &str) -> bool {
    let mut inputs = Vec::with_capacity(path.encode_utf16().count() * 2);
    for unit in path.encode_utf16() {
        inputs.push(key_unicode(unit, false));
        inputs.push(key_unicode(unit, true));
    }
    send_inputs(&inputs)
}

fn tap_enter() -> bool {
    send_inputs(&[key_vk(VK_RETURN, false), key_vk(VK_RETURN, true)])
}

fn key_unicode(unit: u16, up: bool) -> INPUT {
    let mut flags = KEYEVENTF_UNICODE;
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn key_vk(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS::default()
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send_inputs(inputs: &[INPUT]) -> bool {
    #[expect(
        clippy::cast_possible_wrap,
        reason = "size_of::<INPUT>() is a few dozen bytes"
    )]
    let size = std::mem::size_of::<INPUT>() as i32;
    // SAFETY: `inputs` is a slice of fully initialised keyboard inputs.
    let sent = unsafe { SendInput(inputs, size) };
    sent == u32::try_from(inputs.len()).unwrap_or(u32::MAX)
}

fn attach_input(mine: u32, thread: u32, on: bool) -> bool {
    // SAFETY: `mine` is this thread and `thread` is the dialog's UI thread.
    unsafe { AttachThreadInput(mine, thread, on) }.as_bool()
}

fn schedule_restore(dialog: HWND, previous: String, folder: String) {
    with_engine(|engine| {
        engine.pending = Some(Pending {
            dialog,
            previous,
            folder,
            left: RESTORE_TICKS,
        });
    });
    arm_timer(TIMER_RESTORE, RESTORE_MS);
}

fn restore_tick() {
    let Some(mut pending) = with_engine(|engine| engine.pending.clone()).flatten() else {
        kill_timer(TIMER_RESTORE);
        return;
    };
    let mut stop = !window_alive(pending.dialog);
    if !stop {
        if let Some(edit) = filename_edit(pending.dialog) {
            let now = window_text(edit);
            if now.trim() != pending.previous.trim() {
                if now.trim().is_empty() || same_dir(&now, &pending.folder) {
                    set_text(edit, &pending.previous);
                } else {
                    stop = true;
                }
            }
        }
        if !stop {
            pending.left = pending.left.saturating_sub(1);
            stop = pending.left == 0;
        }
    }
    if stop {
        with_engine(|engine| engine.pending = None);
        kill_timer(TIMER_RESTORE);
    } else {
        with_engine(|engine| engine.pending = Some(pending));
    }
}

fn same_dir(now: &str, folder: &str) -> bool {
    let now = dedupe_key(now);
    let folder = dedupe_key(folder);
    !now.is_empty() && now == folder
}

fn look_at(hwnd: HWND) -> WinLook {
    if missing(hwnd) || !window_alive(hwnd) {
        return WinLook::dead();
    }
    let class = class_of(hwnd);
    let class_32770 = class == "#32770";
    if !class_32770 {
        return WinLook {
            alive: true,
            class_32770: false,
            foreign_name: false,
        };
    }
    let foreign_name = looks_like_file_dialog(
        &class,
        our_pid(),
        window_pid(hwnd),
        filename_edit(hwnd).is_some(),
    );
    WinLook {
        alive: true,
        class_32770,
        foreign_name,
    }
}

fn filename_edit(dialog: HWND) -> Option<HWND> {
    let mut best: Option<Best> = None;
    let ptr: *mut Option<Best> = &raw mut best;
    // SAFETY: `best` stays live for the walk. The callback only writes that pointer.
    let _ = unsafe { EnumChildWindows(Some(dialog), Some(enum_filename), LPARAM(ptr as isize)) };
    best.map(|best| best.hwnd)
}

/// # Safety
/// `lp` is the `*mut Option<Best>` passed to `EnumChildWindows`, live for this call.
unsafe extern "system" fn enum_filename(hwnd: HWND, lp: LPARAM) -> BOOL {
    // SAFETY: the pointer was passed by `filename_edit` and outlives the walk.
    let best =
        unsafe { &mut *std::ptr::with_exposed_provenance_mut::<Option<Best>>(lp.0 as usize) };
    let parent = parent_of(hwnd);
    let grand = if missing(parent) {
        HWND::default()
    } else {
        parent_of(parent)
    };
    let rank = name_box_rank(
        &class_of(hwnd),
        control_id(hwnd),
        &class_of(parent),
        &class_of(grand),
    );
    if let Some(rank) = rank {
        let better = best.as_ref().is_none_or(|best| rank < best.rank);
        if better {
            *best = Some(Best { rank, hwnd });
        }
    }
    TRUE
}

fn parent_of(hwnd: HWND) -> HWND {
    // SAFETY: `hwnd` is a window the enumerator just handed us, or null, which fails.
    unsafe { GetParent(hwnd) }.unwrap_or_default()
}

fn control_id(hwnd: HWND) -> i32 {
    // SAFETY: a plain query on a window the enumerator just handed us.
    unsafe { GetDlgCtrlID(hwnd) }
}

fn window_text(hwnd: HWND) -> String {
    // SAFETY: a plain query.
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let len = usize::try_from(len).unwrap_or(0);
    let mut buf = vec![0u16; len + 1];
    // SAFETY: `buf` is writable and one unit longer than the text.
    let got = unsafe { GetWindowTextW(hwnd, &mut buf) };
    let got = usize::try_from(got).unwrap_or(0).min(buf.len());
    String::from_utf16_lossy(&buf[..got])
}

fn set_text(hwnd: HWND, text: &str) {
    let wide = wide(text);
    // SAFETY: `wide` is NUL-terminated and lives for the call.
    let _ = unsafe { SetWindowTextW(hwnd, PCWSTR(wide.as_ptr())) };
}

fn class_of(hwnd: HWND) -> String {
    if missing(hwnd) {
        return String::new();
    }
    let mut buf = [0u16; 64];
    // SAFETY: `buf` is valid and writable for the call.
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    let len = usize::try_from(len).unwrap_or(0).min(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

fn window_alive(hwnd: HWND) -> bool {
    // SAFETY: a plain query. A null handle returns false.
    unsafe { IsWindow(Some(hwnd)) }.as_bool()
}

fn window_pid(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out pointer. The returned thread id is not needed here.
    let _ = unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    pid
}

fn window_thread(hwnd: HWND) -> u32 {
    // SAFETY: a plain query. The process id is not needed.
    unsafe { GetWindowThreadProcessId(hwnd, None) }
}

fn our_pid() -> u32 {
    // SAFETY: no arguments.
    unsafe { GetCurrentProcessId() }
}

fn foreground() -> HWND {
    // SAFETY: no arguments.
    unsafe { GetForegroundWindow() }
}

fn missing(hwnd: HWND) -> bool {
    hwnd.0.is_null()
}

fn instance() -> Option<HINSTANCE> {
    // SAFETY: the module handle of this exe; nothing is passed.
    unsafe { GetModuleHandleW(None) }
        .ok()
        .map(std::convert::Into::into)
}

fn ensure_class() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let class = WNDCLASSW {
            lpfnWndProc: Some(jump_proc),
            hInstance: instance().unwrap_or_default(),
            hCursor: arrow_cursor(),
            lpszClassName: w!("TetraDlgJump"),
            ..WNDCLASSW::default()
        };
        // SAFETY: the class struct is fully initialised and the procedure is a 'static fn.
        // Registering again (a second watcher, which does not happen) fails harmlessly.
        let _ = unsafe { RegisterClassW(&raw const class) };
    });
}

fn arrow_cursor() -> windows::Win32::UI::WindowsAndMessaging::HCURSOR {
    // SAFETY: the system arrow cursor, so the menu does not show a wait cursor.
    unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default()
}

/// # Safety
/// Windows calls this as the window procedure of the menu host.
unsafe extern "system" fn jump_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: the arguments Windows passed for this window.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}
