//! Keeps the folder handler registration (`arke_core::folder_handler`) in step with the "Open
//! folders in Arke" setting, and implements `arke --restore-explorer`.
//!
//! The registry and the backup file are reached through traits, so tests drive the whole flow with
//! in-memory fakes and never touch the real registry.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::folder_handler::{self, BackupStore, FileBackup, Registry};
use gpui::{App, BorrowAppContext as _, Entity, Global};

use super::machine_class;
use crate::settings::SettingsStore;

/// Registers and unregisters Arke as the folder handler.
pub(crate) struct Handler {
    registry: Arc<dyn Registry>,
    backup: Arc<dyn BackupStore>,
    /// The exe the registered commands start.
    exe: PathBuf,
    /// Where the machine-wide class's jobs go when the setting changes (#451, #629); only the
    /// resident Arke has them.
    machine_jobs: Option<flume::Sender<machine_class::Job>>,
    /// Serialise against other Tetra processes doing the same (the real registry and
    /// backup only; tests drive fakes and take no lock).
    lock: bool,
}

/// Whether the last attempt to make the registration follow the setting failed. The log has the
/// reason; the setting stays as chosen so the failure can be shown instead of a switch that
/// silently claims success.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Status {
    /// The last registration attempt failed; the log says why.
    pub(crate) failed: bool,
}

/// The status Settings draws, changed through GPUI so the page redraws.
pub(crate) struct State {
    status: Status,
}

impl Global for State {}

/// What Settings shows about the last registration attempt.
pub(crate) fn status(cx: &App) -> Status {
    cx.try_global::<State>()
        .map_or_default(|state| state.status)
}

/// Redraws the view of `cx` when the registration status changes.
pub(crate) fn observe_status<V: 'static>(cx: &mut gpui::Context<V>) -> gpui::Subscription {
    cx.observe_global::<State>(|_, cx| cx.notify())
}

impl Handler {
    /// The real thing: this exe, the current user's registry, `%APPDATA%\Tetra`'s backup file.
    /// `None` when the exe or the settings folder is unknown, or when a test environment asks to
    /// keep the shell alone.
    pub(crate) fn real() -> Option<Self> {
        if !shell_allowed() {
            log::info!("folder handler: disabled by the environment");
            return None;
        }
        let exe = crate::paths::own_exe().ok()?;
        let dir = settings_dir()?;
        Some(
            Self::new(
                Arc::new(super::registry::UserRegistry),
                Arc::new(FileBackup(dir.join(folder_handler::BACKUP_FILE))),
                exe,
            )
            .with_lock(),
        )
    }

    pub(crate) fn new(
        registry: Arc<dyn Registry>,
        backup: Arc<dyn BackupStore>,
        exe: PathBuf,
    ) -> Self {
        Self {
            registry,
            backup,
            exe,
            machine_jobs: None,
            lock: false,
        }
    }

    /// Takes the cross-process registration lock around sync and restore.
    pub(crate) fn with_lock(mut self) -> Self {
        self.lock = true;
        self
    }

    /// The lock, when this handler needs one. `None` inside means it could not be taken
    /// and the caller must not register or restore unlocked.
    #[expect(
        clippy::option_option,
        reason = "outer None: the lock could not be taken; inner None: no lock needed"
    )]
    fn locked(&self) -> Option<Option<super::named_lock::FolderHandlerLock>> {
        if !self.lock {
            return Some(None);
        }
        super::named_lock::FolderHandlerLock::acquire().map(Some)
    }

    /// Sends the machine-wide class's jobs to `jobs` as the setting changes
    /// (`machine_class::job_after`).
    pub(crate) fn with_machine_jobs(mut self, jobs: flume::Sender<machine_class::Job>) -> Self {
        self.machine_jobs = Some(jobs);
        self
    }

    /// Makes the registry match `wanted`: on registers (or repairs) the handler, Win+E included
    /// only with `win_e`; off restores the previous values when Arke registered anything.
    /// Returns whether it succeeded; an unreadable backup fails closed and is logged.
    /// Whether the program has the name it is started by. Not when a failed update left it running
    /// as tetra.exe.kept (`exe_follow::take_name_back`): that name goes again, and what is
    /// registered with it isn't known as Tetra's own later.
    fn has_its_name(&self) -> bool {
        super::exe_follow::name_before_setup(&self.exe).is_none()
    }

    pub(crate) fn sync(&self, wanted: bool, win_e: bool) -> bool {
        if wanted && !self.has_its_name() {
            log::info!(
                "folder handler: not registered while this program is {}",
                self.exe.display()
            );
            return true;
        }
        let Some(_lock) = self.locked() else {
            log::warn!("folder handler: another Tetra is registering; not syncing now");
            return false;
        };
        if wanted {
            match folder_handler::apply_scoped(&*self.registry, &*self.backup, &self.exe, win_e) {
                Ok(done) if done.dropped > 0 || done.migrated > 0 => {
                    log::info!(
                        "folder handler: registered for {} ({} old values put back, {} Win+E values put back)",
                        self.exe.display(),
                        done.migrated,
                        done.dropped
                    );
                    true
                }
                Ok(done) if done.written == 0 => {
                    log::info!(
                        "folder handler: already registered for {}",
                        self.exe.display()
                    );
                    true
                }
                Ok(done) => {
                    log::info!(
                        "folder handler: wrote {} values ({} repaired) for {}",
                        done.written,
                        done.repaired,
                        self.exe.display()
                    );
                    true
                }
                Err(err) => {
                    log::warn!("folder handler: cannot register: {err}");
                    false
                }
            }
        } else {
            match self.backup.load() {
                Ok(Some(_)) => self.restore(),
                // No backup: still clean up a registration Tetra recognisably wrote
                // (an older Tetra's included), or folders keep opening in a Tetra
                // that may be gone.
                Ok(None) if folder_handler::leftover(&*self.registry) => self.restore(),
                Ok(None) => true,
                Err(err) => {
                    // Not "no backup": the originals are unknown, so removing Arke's values
                    // could leave the user with whatever Arke overwrote.
                    log::warn!("folder handler: cannot restore: {err}");
                    false
                }
            }
        }
    }

    /// Tetra quits for good ([`give_back_on_quit`]): when folders open in this exe, File Explorer
    /// opens them again, by the same restore as turning the setting off; the setting stays on, so
    /// the next start registers again. Another copy's registration stays.
    fn give_back(&self) {
        if !folder_handler::handled_by(&*self.registry, &self.exe) {
            return;
        }
        log::info!(
            "folder handler: Tetra quits, File Explorer opens folders until it starts again"
        );
        self.restore();
    }

    /// Puts the registry back and removes the backup.
    pub(crate) fn restore(&self) -> bool {
        let Some(_lock) = self.locked() else {
            log::warn!("folder handler: another Tetra is registering; not restoring now");
            return false;
        };
        match folder_handler::restore(&*self.registry, &*self.backup) {
            Ok(done) => {
                log::info!(
                    "folder handler: restored {} values ({} left as other programs set them, {} \
                     verbs another program has a value in kept Windows' command)",
                    done.values,
                    done.left_alone,
                    done.kept
                );
                true
            }
            Err(err) => {
                log::warn!("folder handler: cannot restore: {err}");
                false
            }
        }
    }
}

/// `%APPDATA%\Tetra`.
fn settings_dir() -> Option<PathBuf> {
    crate::settings::default_path()?
        .parent()
        .map(Path::to_path_buf)
}

/// Whether this process may change how the shell opens folders (the registration, the Win+E
/// hook); live checks and test runs turn it off through the environment.
pub(crate) fn shell_allowed() -> bool {
    // A portable copy leaves the registry alone, even to undo (#345).
    !crate::paths::is_portable() && allowed_here(|name| std::env::var_os(name).is_some())
}

/// Live checks (`ARKE_TAKEOVER_TEST_ROOT`) and `ARKE_NO_FOLDER_HANDLER` never touch the shell
/// registration; `is_set` answers whether an environment variable exists.
fn allowed_here(is_set: impl Fn(&str) -> bool) -> bool {
    !is_set("ARKE_TAKEOVER_TEST_ROOT") && !is_set("ARKE_NO_FOLDER_HANDLER")
}

/// What the folder handler's thread is asked to do.
pub(crate) enum Wish {
    /// The setting changed (or loaded): open folders in Tetra, and Win+E too.
    Setting(bool, bool),
    /// The exe is at this path now: it was renamed or moved while Tetra runs (`exe_follow.rs`).
    Moved(PathBuf),
    /// Tetra is quitting for good: folders go back to File Explorer, the setting stays as it is
    /// ([`give_back_on_quit`]). Answered once done; nothing is registered after it in this run.
    GiveBack(flume::Sender<()>),
}

/// Where the folder handler's thread takes its wishes ([`Wish`]); kept by the resident Tetra.
#[derive(Clone)]
pub(crate) struct Wishes(flume::Sender<Wish>);

impl Wishes {
    /// The exe is at `exe` now.
    pub(crate) fn moved(&self, exe: PathBuf) {
        let _ = self.0.send(Wish::Moved(exe));
    }

    /// Gives folders back to File Explorer and waits until that is done, or the thread is gone.
    pub(crate) fn give_back(&self) {
        let (done, finished) = flume::bounded(1);
        if self.0.send(Wish::GiveBack(done)).is_ok() {
            let _ = finished.recv();
        }
    }
}

impl gpui::Global for Wishes {}

/// Follows the setting for the rest of the run. The registry work happens on its own thread; only
/// the latest setting counts. At startup with the setting on, the registration is verified and
/// repaired (an exe that moved, an older Tetra's registration migrated), with it off a leftover
/// registration is undone. Returns where the rest of the wishes go.
pub(crate) fn follow_setting(
    store: &Entity<SettingsStore>,
    handler: Handler,
    cx: &mut App,
) -> Wishes {
    let (tx, rx) = flume::unbounded::<Wish>();
    let (status_tx, status_rx) = flume::unbounded::<Status>();
    cx.set_global(State {
        status: Status::default(),
    });
    crate::platform::spawn_thread("folder-handler", move || run(handler, &rx, &status_tx));
    cx.spawn(async move |cx| {
        while let Ok(status) = status_rx.recv_async().await {
            cx.update(|cx| {
                if cx.try_global::<State>().is_some() {
                    cx.update_global::<State, _>(|state, _| state.status = status);
                }
            });
        }
    })
    .detach();
    let wishes = Wishes(tx.clone());
    let mut applied: Option<(bool, bool)> = None;
    let mut follow = move |store: &SettingsStore| {
        // Before settings load the values are defaults.
        if !store.loaded {
            return;
        }
        // Not registered while Tetra doesn't stay in the background to answer, whatever the user
        // chose; the choice is kept and registers again when it is back on (#2233).
        let wanted = (
            store.settings.folders_open_in_arke(),
            store.settings.win_e_opens_arke,
        );
        if applied.replace(wanted) != Some(wanted) {
            let _ = tx.send(Wish::Setting(wanted.0, wanted.1));
        }
    };
    follow(store.read(cx));
    cx.observe(store, move |store, cx| follow(store.read(cx)))
        .detach();
    wishes
}

/// The folder handler's thread: does each wish in turn until Tetra gives folders back or quits.
/// Of the wishes waiting together, a move comes first (so the registration names the new path),
/// then the latest setting, then the give-back. Each sync reports whether it failed, for Settings.
fn run(mut handler: Handler, rx: &flume::Receiver<Wish>, status_tx: &flume::Sender<Status>) {
    // What the last sync made of the setting; `None` before the first, at startup.
    let mut last: Option<(bool, bool)> = None;
    while let Ok(first) = rx.recv() {
        let mut setting = None;
        let mut moved = None;
        let mut give_back = None;
        for wish in std::iter::once(first).chain(rx.try_iter()) {
            match wish {
                Wish::Setting(on, win_e) => setting = Some((on, win_e)),
                Wish::Moved(exe) => moved = Some(exe),
                Wish::GiveBack(done) => give_back = Some(done),
            }
        }
        let was_moved = moved.is_some();
        if let Some(exe) = moved {
            log::info!(
                "folder handler: the exe moved to {}, registering it there",
                exe.display()
            );
            handler.exe = exe;
        }
        // No setting waiting: the one in force, so a move re-registers that path.
        let setting = setting.or_else(|| last.filter(|_| was_moved));
        if let Some(wanted) = setting {
            let synced = handler.sync(wanted.0, wanted.1);
            let _ = status_tx.send(Status { failed: !synced });
            // The per-user registration first; then, on a thread of its own as it may wait for
            // an approval prompt, the machine-wide class. After a move it is only looked at:
            // writing it anew needs administrator approval, which a move doesn't ask for, and
            // Settings offers "Fix" when it misses this exe. Built only when a job is sent
            // (`or_else`: `or` would build the `Check` even when `job_after` already has one).
            let job = machine_class::job_after(last.map(|(on, _)| on), wanted.0)
                .or_else(|| (was_moved && wanted.0).then_some(machine_class::Job::Check));
            if let Some(job) = job
                && let Some(jobs) = &handler.machine_jobs
            {
                let _ = jobs.send(job);
            }
            last = Some(wanted);
        }
        if let Some(done) = give_back {
            handler.give_back();
            let _ = done.send(());
            return;
        }
    }
}

/// Keeps the registration in step with the setting ([`follow_setting`]) in every Tetra that
/// runs, resident or not (a standalone Tetra started through the folder verb keeps it repaired
/// too).
pub(crate) fn follow_registration(store: &Entity<SettingsStore>, resident: bool, cx: &mut App) {
    if crate::paths::is_portable() {
        log::info!("portable: no folder handler registration");
        // What another run of Tetra registered may name an exe that is gone, or this one from
        // before it became portable: nothing else would ever undo it, and a portable copy can't
        // even turn the setting off. Off the UI thread: a few registry reads, and the restore
        // when there is something.
        if allowed_here(|name| std::env::var_os(name).is_some())
            && let (Ok(exe), Some(roaming)) =
                (crate::paths::own_exe(), crate::paths::roaming_root())
        {
            crate::platform::spawn_thread("folder-handler-leftover", move || {
                let exists = |path: &Path| path.exists();
                clean_leftover(
                    Arc::new(super::registry::UserRegistry),
                    &roaming.join(crate::paths::APP_DIR),
                    exe,
                    &exists,
                );
            });
        }
        return;
    }
    let Some(handler) = Handler::real() else {
        return;
    };
    if !resident {
        follow_setting(store, handler, cx);
        return;
    }
    // Only the resident Tetra asks for approval to register the class machine-wide: one prompt
    // for one change, whichever window it was made in. `this_exe` reads the exe each time, so a
    // move the resident follows is what the check looks at.
    let machine = Arc::new(machine_class::SystemMachine::this_exe());
    let jobs = machine_class::start(machine, cx);
    let exe = handler.exe.clone();
    let handler = handler.with_machine_jobs(jobs);
    let wishes = follow_setting(store, handler, cx);
    // The resident Tetra runs on for days: when its exe is renamed or moved meanwhile, the
    // registration follows it, and a copy that wasn't installed gives folders back when it quits.
    let follows = wishes.clone();
    super::exe_follow::follow(
        Arc::new(arke_core::fs::RealFs),
        Arc::new(super::exe_follow::OwnImage),
        exe,
        move |moved| follows.moved(moved.to_path_buf()),
    );
    cx.set_global(wishes);
}

/// Whether a copy of Tetra gives folders back to File Explorer when it quits ([`give_back_on_quit`]):
/// one that wasn't installed (an exe run from where it was downloaded or copied to), which may be
/// moved or deleted while it isn't running, and then no folder would open. Not when an update
/// restarts it, as it comes straight back. An installed copy (the installer's, winget's, Scoop's)
/// stays where it is and keeps folders while it isn't running.
pub(crate) fn gives_back_on_quit(
    installed: bool,
    reason: Option<crate::update_quiet::QuitReason>,
) -> bool {
    !installed && reason != Some(crate::update_quiet::QuitReason::Update)
}

/// Tetra is quitting (`lib.rs`, before an update goes in): a copy that wasn't installed hands folders
/// back to File Explorer ([`gives_back_on_quit`]), by the same restore as turning the setting off,
/// which stays on, so the next start registers again. Only the resident Tetra (others never
/// registered [`Wishes`]); after the registry work that was asked for before, on its thread, and
/// waited for, as the process ends right after. A crash skips it: folders stay Tetra's. An update
/// restart does not give them back.
pub(crate) fn give_back_on_quit(reason: Option<crate::update_quiet::QuitReason>, cx: &App) {
    let installed =
        crate::update::installed_by_setup() || crate::update::package_manager().is_some();
    if !gives_back_on_quit(installed, reason) {
        return;
    }
    if let Some(wishes) = cx.try_global::<Wishes>() {
        wishes.give_back();
    }
}

/// Who the registry says handles folders and Win+E now, and whether Windows sends Win+E straight
/// to File Explorer, one line each (read only, for a bug report). Reads the registry.
pub(crate) fn describe() -> Vec<String> {
    let Ok(exe) = crate::paths::own_exe() else {
        return Vec::new();
    };
    let mut lines = folder_handler::describe(&super::registry::UserRegistry, &exe);
    // Where this is on, Win+E skips the registration and Arke takes it with a hook (#34); what
    // the check read, for a PC where Win+E skips it without the sign (#1384).
    lines.push(format!(
        "- Windows sends Win+E straight to File Explorer: {} ({})",
        super::e_hook::direct_launch_active(),
        super::e_hook::direct_launch_details()
    ));
    lines
}

/// `arke --restore-explorer`: undoes the registration and turns the setting off so it is not
/// registered again at the next start. Returns whether everything worked.
///
/// The one time a portable copy changes the registry (#345): it may be the only Arke left when
/// the one that opened folders was deleted, and then no folder opens. What it undoes is the other
/// copy's, so it goes by that one's backup and settings in `%APPDATA%\Tetra`, not its own.
pub(crate) fn restore_cli() -> bool {
    if !allowed_here(|name| std::env::var_os(name).is_some()) {
        return false;
    }
    let (Ok(exe), Some(roaming)) = (crate::paths::own_exe(), crate::paths::roaming_root()) else {
        return false;
    };
    restore_from(
        Arc::new(super::registry::UserRegistry),
        &roaming.join(crate::paths::APP_DIR),
        exe,
    )
}

/// A portable copy at `exe` starts ([`follow_registration`]): when the per-user registration names
/// a Tetra exe that is gone, or this one ([`folder_handler::leftover_exe`]), File Explorer opens
/// folders again, the way `--restore-explorer` does it: by the backup and settings of the copy
/// that registered (`dir`, `%APPDATA%\Tetra`, where a copy that isn't portable keeps them), which
/// turns that setting off, and with only Tetra's own values removed, never another program's.
/// Nothing is registered. Returns whether it restored. The log names the exe's file only.
fn clean_leftover(
    registry: Arc<dyn Registry>,
    dir: &Path,
    exe: PathBuf,
    exists: &dyn Fn(&Path) -> bool,
) -> bool {
    let Some(left) = folder_handler::leftover_exe(&*registry, &exe, exists) else {
        return false;
    };
    log::warn!(
        "portable: folders are registered to {} ({}), which a portable copy never registers: \
         File Explorer opens them again",
        left.file_name()
            .map_or_default(|name| name.to_string_lossy().into_owned()),
        if exists(&left) { "this exe" } else { "gone" }
    );
    restore_from(registry, dir, exe)
}

/// Undoes the registration by the backup in the settings folder `dir`, and only when that worked
/// turns the setting there off.
fn restore_from(registry: Arc<dyn Registry>, dir: &Path, exe: PathBuf) -> bool {
    let backup = Arc::new(FileBackup(dir.join(folder_handler::BACKUP_FILE)));
    let restored = Handler::new(registry, backup, exe).with_lock().restore();
    restored && crate::settings::turn_off_takeover(&dir.join("settings.json"))
}

/// Why File Explorer could not be made the folder handler again.
#[derive(Debug, thiserror::Error)]
pub(crate) enum RestoreError {
    /// The registry could not be put back; the log says how.
    #[error("{}", t!("uninstall.restore_handler_failed"))]
    Failed,
}

/// Makes File Explorer open folders again (the uninstaller's step). Blocking; call from a
/// background thread or the uninstaller's own process. Nothing to undo when the environment keeps
/// the shell alone or Arke never registered.
pub(crate) fn restore_folder_handler() -> Result<(), RestoreError> {
    let Some(handler) = Handler::real() else {
        return Ok(());
    };
    // The per-user backup first: when it is unreadable, nothing is removed (not even the
    // machine-wide class), so a failure leaves the machine as it was and can be retried.
    if !handler.restore() {
        return Err(RestoreError::Failed);
    }
    // What Arke registered machine-wide for this exe goes too (#451, #629): one approval prompt
    // when there is something; declined, it stays, harmless on its own.
    machine_class::remove_for_uninstall(&handler.exe);
    Ok(())
}

/// The program `exe` is gone and an update couldn't put any version back (#2169): when folders are
/// this exe's, File Explorer opens them again, or each one would fail with "Class not
/// registered". Only the per-user registration, the way turning the setting off undoes it; the
/// setting stays on, so the Tetra installed again registers itself again. Another copy's
/// registration stays.
pub(crate) fn give_back_for_missing(exe: &Path) {
    let Some(handler) = Handler::real() else {
        return;
    };
    if handler.exe.as_path() != exe || !folder_handler::handled_by(&*handler.registry, exe) {
        return;
    }
    log::warn!(
        "folder handler: {} is gone, File Explorer opens folders again",
        exe.display()
    );
    handler.restore();
}

/// Whether folders or Win+E are registered to this exe (and not to another copy of Tetra).
pub(crate) fn handled_by_this_exe() -> bool {
    Handler::real().is_some_and(|h| folder_handler::handled_by(&*h.registry, &h.exe))
}

#[cfg(test)]
mod tests {
    use super::*;
    use arke_core::folder_handler::{MemoryBackup, MemoryRegistry, RegValue};
    use gpui::TestAppContext;
    use std::time::{Duration, Instant};

    const DIR_SHELL: &str = r"Software\Classes\Directory\shell";
    const DRIVE_SHELL: &str = r"Software\Classes\Drive\shell";
    const DIR_CMD: &str = r"Software\Classes\Directory\shell\Tetra\command";
    const DRIVE_CMD: &str = r"Software\Classes\Drive\shell\Tetra\command";
    const EXPLORE_CMD: &str = r"Software\Classes\Folder\shell\explore\command";
    const STOCK_DELEGATE: &str = "{11dbb47c-a525-400b-9e80-a54615a090c0}";
    const COM_SERVER: &str =
        r"Software\Classes\CLSID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}\LocalServer32";

    fn wait_for(cx: &mut TestAppContext, what: &str, done: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !done() {
            cx.run_until_parked();
            assert!(Instant::now() < deadline, "timed out waiting for: {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn the_environment_can_keep_the_shell_alone() {
        assert!(allowed_here(|_| false));
        assert!(!allowed_here(|n| n == "ARKE_TAKEOVER_TEST_ROOT"));
        assert!(!allowed_here(|n| n == "ARKE_NO_FOLDER_HANDLER"));
    }

    /// `--restore-explorer` from another copy of Tetra (a portable one) undoes what a deleted copy
    /// registered, by that copy's backup, and turns its setting off so it doesn't come back.
    #[test]
    fn another_copy_restores_by_the_backup_and_settings_it_finds() {
        let reg = Arc::new(MemoryRegistry::default());
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        let tmp = tempfile::tempdir().unwrap();
        let settings = tmp.path().join("settings.json");
        std::fs::write(&settings, r#"{"open_folders_in_arke":true}"#).unwrap();
        let backup = FileBackup(tmp.path().join(folder_handler::BACKUP_FILE));
        let gone = Path::new(r"C:\Gone\tetra.exe");
        folder_handler::apply_scoped(&*reg, &backup, gone, true).unwrap();
        assert!(reg.text(DIR_CMD, "").is_some_and(|t| t.contains("Gone")));

        assert!(restore_from(
            Arc::clone(&reg) as Arc<dyn Registry>,
            tmp.path(),
            PathBuf::from(r"E:\usb\tetra.exe"),
        ));
        assert_eq!(reg.snapshot(), before);
        assert!(backup.load().unwrap().is_none());
        let saved = std::fs::read_to_string(&settings).unwrap();
        assert!(
            !saved.contains(r#""open_folders_in_arke": true"#),
            "{saved}"
        );
        assert!(!saved.contains(r#""open_folders_in_arke":true"#), "{saved}");
    }

    /// A portable copy starting where another run registered an exe that is gone (run from the
    /// Desktop, then moved next to its data folder): File Explorer opens folders again by that
    /// run's backup, its setting goes off, and another program's value stays. A registration of
    /// another copy that is still there is left alone, and nothing is registered either way.
    #[test]
    fn a_portable_copy_undoes_a_registration_left_for_an_exe_that_is_gone() {
        let gone = Path::new(r"C:\Users\me\Desktop\tetra.exe");
        let portable = PathBuf::from(r"D:\Tetra\tetra.exe");
        let exists = |path: &Path| path != gone;
        let reg = Arc::new(MemoryRegistry::default());
        reg.put(DIR_SHELL, "", "open");
        reg.put(r"Software\Classes\Folder\shell\other\command", "", "x");
        let before = reg.snapshot();
        let tmp = tempfile::tempdir().unwrap();
        let settings = tmp.path().join("settings.json");
        std::fs::write(&settings, r#"{"open_folders_in_arke":true}"#).unwrap();
        let backup = FileBackup(tmp.path().join(folder_handler::BACKUP_FILE));
        folder_handler::apply(&*reg, &backup, gone).unwrap();

        assert!(clean_leftover(
            Arc::clone(&reg) as Arc<dyn Registry>,
            tmp.path(),
            portable.clone(),
            &exists,
        ));
        assert_eq!(reg.snapshot(), before);
        assert!(backup.load().unwrap().is_none());
        let saved = std::fs::read_to_string(&settings).unwrap();
        assert!(
            !saved.contains(r#""open_folders_in_arke": true"#),
            "{saved}"
        );
        assert!(!saved.contains(r#""open_folders_in_arke":true"#), "{saved}");

        // Nothing left: nothing done, nothing written.
        let writes = reg.writes();
        assert!(!clean_leftover(
            Arc::clone(&reg) as Arc<dyn Registry>,
            tmp.path(),
            portable.clone(),
            &exists,
        ));
        assert_eq!(reg.writes(), writes);

        // An installed copy that is still there keeps folders.
        let installed = Path::new(r"C:\Program Files\Tetra\tetra.exe");
        folder_handler::apply(&*reg, &backup, installed).unwrap();
        let registered = reg.snapshot();
        assert!(!clean_leftover(
            Arc::clone(&reg) as Arc<dyn Registry>,
            tmp.path(),
            portable,
            &exists,
        ));
        assert_eq!(reg.snapshot(), registered);
    }

    #[gpui::test]
    fn toggling_the_setting_registers_and_restores_through_the_registry(cx: &mut TestAppContext) {
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        let exe = PathBuf::from(r"C:\Apps\Arke\tetra.exe");
        let store = cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, SettingsStore::mark_loaded);
            follow_setting(
                &store,
                Handler::new(
                    Arc::clone(&reg) as Arc<dyn Registry>,
                    Arc::clone(&backup) as Arc<dyn BackupStore>,
                    exe.clone(),
                ),
                cx,
            );
            store
        });

        // Off at the start and nothing registered: the registry is not touched.
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(reg.writes(), 0);

        cx.update(|cx| {
            store.update(cx, |s, cx| {
                s.update(
                    |st| {
                        // Tetra's default is not to keep running; the registration
                        // only follows the choice while it does (#2233).
                        st.keep_running = true;
                        st.open_folders_in_arke = true;
                    },
                    cx,
                );
            });
        });
        wait_for(cx, "registered", || {
            reg.text(DIR_CMD, "")
                .is_some_and(|t| t.contains(r"C:\Apps\Arke\tetra.exe"))
        });
        assert!(backup.load().unwrap().is_some(), "backup saved first");

        cx.update(|cx| {
            store.update(cx, |s, cx| {
                s.update(|st| st.open_folders_in_arke = false, cx);
            });
        });
        wait_for(cx, "restored", || backup.load().unwrap().is_none());
        assert_eq!(reg.snapshot(), before, "the previous default verb is back");
        assert_eq!(
            reg.snapshot(),
            before,
            "the other program's command is back"
        );
    }

    /// #2233: with "Keep running" off nothing is registered, and the user's choice stays as it was:
    /// it is registered again, with no change to the settings, when "Keep running" is back on.
    #[gpui::test]
    fn the_registration_waits_for_keep_running_and_keeps_the_choice(cx: &mut TestAppContext) {
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        reg.put(DIR_CMD, "", r#""D:\Other\fm.exe" "%1""#);
        let before = reg.snapshot();
        let store = cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, SettingsStore::mark_loaded);
            follow_setting(
                &store,
                Handler::new(
                    Arc::clone(&reg) as Arc<dyn Registry>,
                    Arc::clone(&backup) as Arc<dyn BackupStore>,
                    PathBuf::from(r"C:\Apps\Tetra\tetra.exe"),
                ),
                cx,
            );
            store
        });
        let change = |cx: &mut TestAppContext, f: fn(&mut crate::settings::Settings)| {
            cx.update(|cx| store.update(cx, |s, cx| s.update(f, cx)));
        };
        change(cx, |st| {
            // Tetra's default is not to keep running, unlike Arke's.
            st.keep_running = true;
            st.open_folders_in_arke = true;
            st.win_e_opens_arke = true;
        });
        wait_for(cx, "registered", || backup.load().unwrap().is_some());

        change(cx, |st| st.keep_running = false);
        wait_for(cx, "restored", || backup.load().unwrap().is_none());
        assert_eq!(
            reg.snapshot(),
            before,
            "the other program's command is back"
        );
        let kept = cx.update(|cx| store.read(cx).settings.clone());
        assert!(
            kept.open_folders_in_arke && kept.win_e_opens_arke,
            "the choice is kept"
        );

        change(cx, |st| st.keep_running = true);
        wait_for(cx, "registered again", || backup.load().unwrap().is_some());
    }

    /// A [`MemoryRegistry`] that keeps the whole state after every change, so a test sees each
    /// state the shell could have read in between.
    #[derive(Default)]
    struct Recording {
        reg: MemoryRegistry,
        states: parking_lot::Mutex<Vec<Vec<(String, String, String)>>>,
    }

    impl Recording {
        fn record(&self) {
            let state = self.reg.snapshot();
            self.states.lock().push(state);
        }

        /// How many recorded states `bad` holds for.
        fn count(&self, bad: impl Fn(&[(String, String, String)]) -> bool) -> usize {
            self.states.lock().iter().filter(|state| bad(state)).count()
        }
    }

    /// A value in a [`MemoryRegistry::snapshot`], where keys and names are lower case.
    fn value<'a>(state: &'a [(String, String, String)], key: &str, name: &str) -> Option<&'a str> {
        let key = key.to_lowercase();
        state
            .iter()
            .find(|(k, n, _)| *k == key && n == name)
            .map(|(_, _, text)| text.as_str())
    }

    /// A class's default verb names Tetra while Tetra's verb has no command: opening a
    /// folder then would fail.
    fn default_verb_without_a_command(state: &[(String, String, String)]) -> bool {
        [(DIR_SHELL, DIR_CMD), (DRIVE_SHELL, DRIVE_CMD)]
            .iter()
            .any(|(shell, command)| {
                value(state, shell, "") == Some("Tetra") && value(state, command, "").is_none()
            })
    }

    impl Registry for Recording {
        fn read(&self, key: &str, value: &str) -> Result<Option<RegValue>, folder_handler::Error> {
            self.reg.read(key, value)
        }

        fn key_exists(&self, key: &str) -> Result<bool, folder_handler::Error> {
            self.reg.key_exists(key)
        }

        fn write(
            &self,
            key: &str,
            value: &str,
            data: &RegValue,
        ) -> Result<(), folder_handler::Error> {
            self.reg.write(key, value, data)?;
            self.record();
            Ok(())
        }

        fn delete_value(&self, key: &str, value: &str) -> Result<(), folder_handler::Error> {
            self.reg.delete_value(key, value)?;
            self.record();
            Ok(())
        }

        fn delete_key_if_empty(&self, key: &str) -> Result<bool, folder_handler::Error> {
            let gone = self.reg.delete_key_if_empty(key)?;
            self.record();
            Ok(gone)
        }
    }

    /// Turning off puts each class's `shell` default back before Tetra's verb goes,
    /// whatever order the backup lists them in, so no state the shell could read names
    /// Tetra as the default verb without its command (#540). Tetra registers its own
    /// verb (the Maguro way): the `Folder` `open`/`explore` verbs and a per-user COM
    /// class are never written, unlike Arke's registration this test came from.
    #[test]
    fn turning_off_restores_in_a_safe_order_whatever_the_backup_order() {
        for order in ["this build", "reversed"] {
            let rec = Arc::new(Recording::default());
            let backup = Arc::new(MemoryBackup::default());
            let exe = PathBuf::from(r"C:\Apps\Tetra\tetra.exe");
            rec.reg.put(DIR_SHELL, "", "open");
            rec.reg.put(DRIVE_SHELL, "", "open");
            rec.reg.put(EXPLORE_CMD, "DelegateExecute", STOCK_DELEGATE);
            let before = rec.reg.snapshot();
            let handler = Handler::new(
                Arc::clone(&rec) as Arc<dyn Registry>,
                Arc::clone(&backup) as Arc<dyn BackupStore>,
                exe,
            );
            assert!(handler.sync(true, true), "{order}");
            assert_eq!(
                rec.reg.text(DIR_SHELL, "").as_deref(),
                Some("Tetra"),
                "{order}"
            );
            assert_eq!(
                rec.reg.text(EXPLORE_CMD, "DelegateExecute").as_deref(),
                Some(STOCK_DELEGATE),
                "{order}: the Folder verbs are never touched"
            );
            assert_eq!(rec.reg.text(COM_SERVER, ""), None, "{order}: no COM class");
            if order == "reversed" {
                let mut saved = backup.load().unwrap().unwrap();
                saved.entries.reverse();
                backup.save(&saved).unwrap();
            }

            rec.states.lock().clear();
            assert!(handler.sync(false, true), "{order}");
            assert_eq!(rec.reg.snapshot(), before, "{order}: restored exactly");
            assert_eq!(
                rec.count(default_verb_without_a_command),
                0,
                "{order}: the default verb named Tetra without its command: {:?}",
                rec.states.lock()
            );
        }
    }

    #[gpui::test]
    fn starting_with_the_setting_on_repairs_a_moved_exe(cx: &mut TestAppContext) {
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        folder_handler::apply(&*reg, &*backup, Path::new(r"C:\Old\tetra.exe")).unwrap();
        cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, |s, cx| {
                s.update(
                    |st| {
                        // Tetra's default is not to keep running; the registration
                        // only follows the choice while it does (#2233).
                        st.keep_running = true;
                        st.open_folders_in_arke = true;
                    },
                    cx,
                );
                s.mark_loaded(cx);
            });
            follow_setting(
                &store,
                Handler::new(
                    Arc::clone(&reg) as Arc<dyn Registry>,
                    Arc::clone(&backup) as Arc<dyn BackupStore>,
                    PathBuf::from(r"E:\New\tetra.exe"),
                ),
                cx,
            );
        });
        wait_for(cx, "repaired", || {
            reg.text(DIR_CMD, "")
                .is_some_and(|t| t.contains(r"E:\New\tetra.exe"))
        });
    }

    /// The machine-wide class is only ever looked at after the per-user registration: startup
    /// with the setting on and turning it on only check, turning it off asks nothing — no
    /// approval prompt in the default flow (#451, #629). Changing only Win+E asks nothing.
    #[gpui::test]
    fn the_machine_wide_class_is_only_checked_while_running(cx: &mut TestAppContext) {
        use machine_class::Job;

        // Waits for the worker to have acted on a change, as `next` waits for a job.
        fn acted(cx: &mut TestAppContext, what: &str, mut done: impl FnMut() -> bool) {
            let deadline = Instant::now() + Duration::from_secs(20);
            loop {
                cx.run_until_parked();
                if done() {
                    return;
                }
                assert!(Instant::now() < deadline, "timed out waiting for {what}");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        let (jobs, received) = flume::unbounded::<Job>();
        let store = cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, |s, cx| {
                s.update(
                    |st| {
                        // Tetra's default is not to keep running; the registration
                        // only follows the choice while it does (#2233).
                        st.keep_running = true;
                        st.open_folders_in_arke = true;
                    },
                    cx,
                );
                s.mark_loaded(cx);
            });
            follow_setting(
                &store,
                Handler::new(
                    Arc::clone(&reg) as Arc<dyn Registry>,
                    Arc::clone(&backup) as Arc<dyn BackupStore>,
                    PathBuf::from(r"C:\Apps\Arke\tetra.exe"),
                )
                .with_machine_jobs(jobs),
                cx,
            );
            store
        });
        let next = |cx: &mut TestAppContext| {
            let deadline = Instant::now() + Duration::from_secs(20);
            loop {
                cx.run_until_parked();
                if let Ok(job) = received.try_recv() {
                    return job;
                }
                assert!(Instant::now() < deadline, "timed out waiting for a job");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        let set = |cx: &mut TestAppContext, change: fn(&mut crate::settings::Settings)| {
            cx.update(|cx| store.update(cx, |s, cx| s.update(change, cx)));
        };
        assert_eq!(next(cx), Job::Check);
        assert!(
            reg.text(DIR_CMD, "").is_some(),
            "the per-user registration comes first"
        );
        // Each change is waited out before the next: the worker keeps only the latest wish
        // in its queue, so three changes made at once can collapse into the state already
        // registered — on, as at the start — and turning back on then asks for no check.
        let writes = reg.writes();
        set(cx, |st| st.win_e_opens_arke = true);
        acted(cx, "the Win+E registration", || reg.writes() > writes);
        set(cx, |st| st.open_folders_in_arke = false);
        acted(cx, "the registration to come off", || {
            reg.text(DIR_CMD, "").is_none()
        });
        set(cx, |st| st.open_folders_in_arke = true);
        assert_eq!(
            next(cx),
            Job::Check,
            "Win+E and turning off ask nothing; turning on only checks"
        );
        std::thread::sleep(Duration::from_millis(50));
        cx.run_until_parked();
        assert!(received.try_recv().is_err());
    }

    /// The setting on at the start, for `exe` over `reg` and `backup`; the wishes and the store.
    /// `keep_running` too: the registration follows `folders_open_in_arke`, which is both.
    fn start_on(
        cx: &mut TestAppContext,
        reg: &Arc<MemoryRegistry>,
        backup: &Arc<MemoryBackup>,
        exe: &str,
    ) -> (Wishes, Entity<SettingsStore>) {
        cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, |s, cx| {
                s.update(
                    |st| {
                        st.keep_running = true;
                        st.open_folders_in_arke = true;
                    },
                    cx,
                );
                s.mark_loaded(cx);
            });
            let wishes = follow_setting(
                &store,
                Handler::new(
                    Arc::clone(reg) as Arc<dyn Registry>,
                    Arc::clone(backup) as Arc<dyn BackupStore>,
                    PathBuf::from(exe),
                ),
                cx,
            );
            (wishes, store)
        })
    }

    /// The exe renamed or moved while Tetra runs (`exe_follow.rs`): the folder verbs name the new
    /// path at once, and turning the setting off afterwards still leaves exactly what was there
    /// before. The machine-wide class is only looked at again, for the new exe.
    #[gpui::test]
    fn a_moved_exe_is_registered_again_while_tetra_runs(cx: &mut TestAppContext) {
        use machine_class::Job;
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        let (jobs, received) = flume::unbounded::<Job>();
        let (wishes, store) = cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, |s, cx| {
                s.update(
                    |st| {
                        st.keep_running = true;
                        st.open_folders_in_arke = true;
                    },
                    cx,
                );
                s.mark_loaded(cx);
            });
            let wishes = follow_setting(
                &store,
                Handler::new(
                    Arc::clone(&reg) as Arc<dyn Registry>,
                    Arc::clone(&backup) as Arc<dyn BackupStore>,
                    PathBuf::from(r"C:\Users\me\Desktop\tetra.exe"),
                )
                .with_machine_jobs(jobs),
                cx,
            );
            (wishes, store)
        });
        wait_for(cx, "registered", || {
            reg.text(DIR_CMD, "")
                .is_some_and(|t| t.contains(r"C:\Users\me\Desktop\tetra.exe"))
        });
        assert_eq!(
            received.recv_timeout(Duration::from_secs(5)).ok(),
            Some(Job::Check),
            "startup only looks at the machine-wide class"
        );

        wishes.moved(PathBuf::from(r"C:\Users\me\Tools\tetra-0.14.2.exe"));
        let moved = r"C:\Users\me\Tools\tetra-0.14.2.exe";
        wait_for(cx, "registered at the new path", || {
            [DIR_CMD, DRIVE_CMD]
                .iter()
                .all(|key| reg.text(key, "").is_some_and(|t| t.contains(moved)))
        });
        assert_eq!(
            received.recv_timeout(Duration::from_secs(5)).ok(),
            Some(Job::Check),
            "a move only looks again, at the new exe"
        );

        cx.update(|cx| {
            store.update(cx, |s, cx| {
                s.update(|st| st.open_folders_in_arke = false, cx);
            });
        });
        wait_for(cx, "restored", || backup.load().unwrap().is_none());
        assert_eq!(
            reg.snapshot(),
            before,
            "the old path wasn't kept as the original"
        );
    }

    /// A failed update left Tetra running as tetra.exe.kept (#3043): nothing is registered with that
    /// name, and folders are Tetra's again once the program has its own back.
    #[gpui::test]
    fn a_program_set_aside_registers_once_it_has_its_name(cx: &mut TestAppContext) {
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        reg.put(DIR_CMD, "DelegateExecute", STOCK_DELEGATE);
        let (wishes, _store) = start_on(cx, &reg, &backup, r"D:\Tetra\tetra.exe.kept");
        wishes.moved(PathBuf::from(r"D:\Tetra\tetra.exe"));
        // Tetra's own verb on folders and drives, and no per-user COM class: that is registered
        // machine-wide only (`arke_core::folder_handler`), unlike Arke's.
        wait_for(cx, "registered", || {
            [DIR_CMD, DRIVE_CMD].iter().all(|key| {
                reg.text(key, "")
                    .is_some_and(|t| t.contains(r"D:\Tetra\tetra.exe"))
            })
        });
        assert_eq!(reg.text(COM_SERVER, ""), None);
        // Asked again with the setting as it is, the name it had for a while does nothing.
        let registered = reg.snapshot();
        let aside = Handler::new(
            Arc::clone(&reg) as Arc<dyn Registry>,
            Arc::clone(&backup) as Arc<dyn BackupStore>,
            PathBuf::from(r"D:\Tetra\tetra.exe.kept"),
        );
        aside.sync(true, true);
        assert_eq!(reg.snapshot(), registered);
    }

    /// A copy that wasn't installed quits: folders go back to File Explorer, the setting stays
    /// on, and the next start registers again.
    #[gpui::test]
    fn quitting_gives_folders_back_and_the_next_start_takes_them_again(cx: &mut TestAppContext) {
        const EXE: &str = r"C:\Users\me\Desktop\tetra.exe";
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        let (wishes, store) = start_on(cx, &reg, &backup, EXE);
        wait_for(cx, "registered", || {
            reg.text(DIR_CMD, "").is_some_and(|t| t.contains(EXE))
        });

        wishes.give_back();
        assert_eq!(reg.snapshot(), before, "File Explorer opens folders again");
        assert!(backup.load().unwrap().is_none());
        assert!(
            cx.update(|cx| store.read(cx).settings.open_folders_in_arke),
            "the setting stays on"
        );

        // The next start, with the setting on, registers again.
        let _next = start_on(cx, &reg, &backup, EXE);
        wait_for(cx, "registered again", || {
            reg.text(DIR_CMD, "").is_some_and(|t| t.contains(EXE))
        });
    }

    /// Quitting gives back only what is this exe's: another copy's registration stays.
    #[test]
    fn quitting_leaves_another_copy_registration() {
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        folder_handler::apply(
            &*reg,
            &*backup,
            Path::new(r"C:\Program Files\Tetra\tetra.exe"),
        )
        .unwrap();
        let registered = reg.snapshot();
        Handler::new(
            Arc::clone(&reg) as Arc<dyn Registry>,
            Arc::clone(&backup) as Arc<dyn BackupStore>,
            PathBuf::from(r"C:\Users\me\Desktop\tetra.exe"),
        )
        .give_back();
        assert_eq!(reg.snapshot(), registered);
        assert!(backup.load().unwrap().is_some());
    }

    /// Only a copy that wasn't installed gives folders back, and not when an update restarts it.
    #[test]
    fn only_a_copy_that_was_not_installed_gives_folders_back() {
        use crate::update_quiet::QuitReason;
        for reason in [
            Some(QuitReason::User),
            Some(QuitReason::Other),
            Some(QuitReason::Update),
            None,
        ] {
            assert!(!gives_back_on_quit(true, reason), "installed: {reason:?}");
            assert_eq!(
                gives_back_on_quit(false, reason),
                reason != Some(QuitReason::Update),
                "{reason:?}"
            );
        }
    }

    #[gpui::test]
    fn starting_with_the_setting_off_undoes_a_leftover_registration(cx: &mut TestAppContext) {
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        folder_handler::apply(&*reg, &*backup, Path::new(r"C:\Old\tetra.exe")).unwrap();
        cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, SettingsStore::mark_loaded);
            follow_setting(
                &store,
                Handler::new(
                    Arc::clone(&reg) as Arc<dyn Registry>,
                    Arc::clone(&backup) as Arc<dyn BackupStore>,
                    PathBuf::from(r"C:\Old\tetra.exe"),
                ),
                cx,
            );
        });
        wait_for(cx, "restored", || reg.snapshot().is_empty());
    }

    #[gpui::test]
    fn turning_it_on_with_a_corrupt_backup_changes_nothing_and_reports_it(cx: &mut TestAppContext) {
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        reg.put(COM_SERVER, "", r#""C:\Old\tetra.exe""#);
        let before = reg.snapshot();
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(folder_handler::BACKUP_FILE);
        let corrupt = b"{ not json";
        std::fs::write(&path, corrupt).unwrap();
        let backup = FileBackup(path.clone());
        cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, |s, cx| {
                s.update(
                    |st| {
                        // Tetra's default is not to keep running; the registration
                        // only follows the choice while it does (#2233).
                        st.keep_running = true;
                        st.open_folders_in_arke = true;
                    },
                    cx,
                );
                s.mark_loaded(cx);
            });
            follow_setting(
                &store,
                Handler::new(
                    Arc::clone(&reg) as Arc<dyn Registry>,
                    Arc::new(backup),
                    PathBuf::from(r"C:\Apps\Arke\tetra.exe"),
                ),
                cx,
            );
        });
        let deadline = Instant::now() + Duration::from_secs(20);
        while !cx.update(|cx| status(cx).failed) {
            cx.run_until_parked();
            assert!(Instant::now() < deadline, "timed out waiting for the error");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(reg.snapshot(), before, "the registry was touched");
        assert_eq!(std::fs::read(&path).unwrap(), corrupt.as_slice());
    }

    #[gpui::test]
    fn turning_it_off_with_a_corrupt_backup_changes_nothing_and_reports_it(
        cx: &mut TestAppContext,
    ) {
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let reg = Arc::new(MemoryRegistry::default());
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(folder_handler::BACKUP_FILE);
        let corrupt = b"{ not json";
        std::fs::write(&path, corrupt).unwrap();
        let backup = FileBackup(path.clone());
        cx.update(|cx| {
            let store = SettingsStore::global(cx);
            store.update(cx, SettingsStore::mark_loaded);
            follow_setting(
                &store,
                Handler::new(
                    Arc::clone(&reg) as Arc<dyn Registry>,
                    Arc::new(backup),
                    PathBuf::from(r"C:\Apps\Arke\tetra.exe"),
                ),
                cx,
            );
        });
        let deadline = Instant::now() + Duration::from_secs(20);
        while !cx.update(|cx| status(cx).failed) {
            cx.run_until_parked();
            assert!(Instant::now() < deadline, "timed out waiting for the error");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(reg.snapshot(), before, "restore touched the registry");
        assert_eq!(std::fs::read(&path).unwrap(), corrupt.as_slice());
    }

    #[test]
    fn restore_explorer_keeps_the_setting_when_the_backup_is_corrupt() {
        let reg = Arc::new(MemoryRegistry::default());
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        let tmp = tempfile::tempdir().unwrap();
        let settings = tmp.path().join("settings.json");
        std::fs::write(&settings, r#"{"open_folders_in_arke":true}"#).unwrap();
        let backup = tmp.path().join(folder_handler::BACKUP_FILE);
        std::fs::write(&backup, b"{ not json").unwrap();

        assert!(!restore_from(
            Arc::clone(&reg) as Arc<dyn Registry>,
            tmp.path(),
            PathBuf::from(r"C:\Apps\Arke\tetra.exe"),
        ));
        assert_eq!(reg.snapshot(), before);
        assert_eq!(
            std::fs::read_to_string(&settings).unwrap(),
            r#"{"open_folders_in_arke":true}"#
        );
        assert_eq!(std::fs::read(&backup).unwrap(), b"{ not json".as_slice());
    }

    /// An older Tetra's registration (the `Folder` verbs and the per-user COM class) is
    /// migrated when the setting is on and cleaned up when it is off, even with no backup:
    /// no `DelegateExecute`, no COM class and no `Folder` overwrite is left behind.
    #[test]
    fn an_older_registration_is_migrated_and_cleaned_up() {
        const OPEN_CMD: &str = r"Software\Classes\Folder\shell\open\command";
        let reg = Arc::new(MemoryRegistry::default());
        let backup = Arc::new(MemoryBackup::default());
        let handler = Handler::new(
            Arc::clone(&reg) as Arc<dyn Registry>,
            Arc::clone(&backup) as Arc<dyn BackupStore>,
            PathBuf::from(r"C:\Apps\Arke\tetra.exe"),
        );
        reg.put(OPEN_CMD, "", r#""C:\Old\tetra.exe" "%1""#);
        reg.put(OPEN_CMD, "DelegateExecute", folder_handler::ARKE_CLSID);
        reg.put(COM_SERVER, "", r#""C:\Old\tetra.exe""#);

        assert!(handler.sync(true, false));
        assert_eq!(reg.text(OPEN_CMD, ""), None);
        assert_eq!(reg.text(OPEN_CMD, "DelegateExecute"), None);
        assert_eq!(reg.text(COM_SERVER, ""), None);
        assert_eq!(reg.text(DIR_SHELL, "").as_deref(), Some("Tetra"));
        assert!(
            reg.text(DIR_CMD, "")
                .is_some_and(|t| t.contains(r"C:\Apps\Arke\tetra.exe"))
        );

        assert!(handler.sync(false, false));
        assert_eq!(reg.text(DIR_CMD, ""), None);
        assert_eq!(reg.text(DIR_SHELL, ""), None);
        assert!(
            reg.snapshot().iter().all(|(_, name, _)| name == "<key>"),
            "no values are left: {:?}",
            reg.snapshot()
        );

        // Off with only the old registration and no backup cleans that up too.
        reg.put(OPEN_CMD, "", r#""C:\Old\tetra.exe" "%1""#);
        reg.put(OPEN_CMD, "DelegateExecute", "");
        assert!(handler.sync(false, false));
        assert_eq!(reg.text(OPEN_CMD, ""), None);
        assert_eq!(reg.text(OPEN_CMD, "DelegateExecute"), None);
    }
}
