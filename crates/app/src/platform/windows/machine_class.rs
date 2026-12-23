//! Arke's COM class for programs running as administrator (#451, #629): the machine-wide
//! registration (`arke_core::folder_handler::machine`), written with administrator approval.
//!
//! Only a copy whose exe and folder administrators alone can write may register machine-wide
//! or start itself elevated for it ([`MachineClass::admin_write_only`]). A per-user install
//! never does: the class would point every account at a binary one user can replace, and the
//! approval prompt would run that binary as administrator. Its per-user registration is
//! unaffected; only programs running as administrator keep opening File Explorer, and Settings
//! says so, without a "Fix" that could not work.
//!
//! - Turning "Open folders in Arke" on or off never asks for approval and never writes
//!   machine-wide: the per-user (HKCU) registration is the whole default flow. Registering
//!   machine-wide is an explicit advanced action only — the "Fix" button in Settings
//!   ([`fix`]), shown while programs running as administrator still open File Explorer —
//!   because an elevated self-registration is exactly the pattern endpoint protection
//!   (Microsoft Defender) flags. Removing Arke likewise asks once to remove what Arke wrote
//!   for this exe, when this copy may. Declined, it stays: on its own it opens nothing, and
//!   [`run_job`] copes with it next time. A
//!   registration an older Arke wrote for a per-user copy stays too, and is logged: removing it
//!   would mean elevating the very exe a user can replace, so an administrator removes the keys
//!   by hand, or an all-users install overwrites them.
//! - An all-users install already has the installer's registration: nothing is asked or changed.
//! - Arke itself never runs as administrator. A separate, short run of the same exe does the
//!   writing ([`run_cli`]): `tetra.exe --register-elevated "<exe>"` or `--unregister-elevated
//!   "<exe>"`. It accepts exactly one argument, which must name its own exe, refuses unless the
//!   exe and its folder are administrators' alone to write, writes or deletes only the keys of
//!   Arke's class, and exits.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::folder_handler::Registry;
use arke_core::folder_handler::machine::{self, Machine};
use gpui::{App, BorrowAppContext as _, Global};

/// `tetra.exe --register-elevated "<exe>"`: registers the class machine-wide for `<exe>`.
pub(crate) const REGISTER_ARG: &str = "--register-elevated";
/// `tetra.exe --unregister-elevated "<exe>"`: removes what Arke registered for `<exe>`.
pub(crate) const UNREGISTER_ARG: &str = "--unregister-elevated";

/// The elevated run's exit code when it refused its arguments.
const REFUSED: u8 = 2;
/// The elevated run's exit code when a registry call failed.
const FAILED: u8 = 1;

/// The machine-wide class as this Arke sees it, and changing it with approval. Tests use a fake.
pub(crate) trait MachineClass: Send + Sync {
    /// What is registered now. Reads only; no prompt.
    fn status(&self) -> Machine;
    /// Whether this copy may register machine-wide or start itself elevated for it: its exe
    /// and folder are writable by administrators alone. Reads only; no prompt.
    fn admin_write_only(&self) -> bool;
    /// Asks for administrator approval and registers (`true`) or unregisters this exe's class.
    /// Whether it was done; declined or failed (logged) is `false`. Blocking. Never asked of a
    /// copy that is not [`Self::admin_write_only`].
    fn change(&self, register: bool) -> bool;
}

/// The real thing: `HKEY_LOCAL_MACHINE`, changed by an elevated run of the exe.
pub(crate) struct SystemMachine {
    /// The exe; `None` for this one wherever it is now (`paths::own_exe`), so the resident
    /// Tetra's worker follows it when it is renamed or moved while it runs (`exe_follow.rs`).
    exe: Option<PathBuf>,
}

impl SystemMachine {
    pub(crate) const fn new(exe: PathBuf) -> Self {
        Self { exe: Some(exe) }
    }

    /// For this exe, wherever it is now.
    pub(crate) const fn this_exe() -> Self {
        Self { exe: None }
    }

    fn exe(&self) -> PathBuf {
        self.exe
            .clone()
            .or_else(|| crate::paths::own_exe().ok())
            .unwrap_or_default()
    }
}

impl MachineClass for SystemMachine {
    fn status(&self) -> Machine {
        let exists = |path: &Path| path.exists();
        machine::read(&super::registry::MachineRegistry, &self.exe(), &exists)
    }

    fn admin_write_only(&self) -> bool {
        super::admin_writable::exe_admin_write_only(&self.exe())
    }

    fn change(&self, register: bool) -> bool {
        let exe = self.exe();
        if !self.admin_write_only() {
            // run_job never asks this of such a copy; refuse here too, so no caller can
            // elevate an exe a standard user can replace.
            log::warn!(
                "machine-wide COM class: not {}: {} is not writable by administrators alone",
                if register {
                    "registering"
                } else {
                    "unregistering"
                },
                exe.display()
            );
            return false;
        }
        let flag = if register {
            REGISTER_ARG
        } else {
            UNREGISTER_ARG
        };
        // A path can't hold a quote, so this one argument stays one.
        let args = format!("{flag} \"{}\"", exe.display());
        match super::run_elevated(&exe, &args) {
            Ok(0) => {
                log::info!("machine-wide COM class: {flag} done");
                true
            }
            Ok(code) => {
                log::warn!("machine-wide COM class: {flag} failed (exit code {code})");
                false
            }
            // e.g. the user declined the UAC prompt
            Err(err) => {
                log::info!("machine-wide COM class: {flag} not done: {err}");
                false
            }
        }
    }
}

/// What the worker is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Job {
    /// Find out what is there (startup with the setting on): never asks for approval.
    Check,
    /// "Fix" pressed (the explicit advanced action): register when it doesn't reach this Arke.
    Register,
    /// Removing Arke: remove what Arke wrote for this exe.
    Unregister,
}

/// The job after the folder handler went from `last` (`None`: this is the run's first, at
/// startup) to `now`. Toggling the setting never asks for approval and never writes
/// machine-wide — that is the explicit "Fix" button's job alone ([`fix`]), since an
/// elevated self-registration is what endpoint protection flags. Turning it on (or
/// starting with it on) only looks, so Settings can show whether the advanced action
/// would change anything; turning it off leaves any machine-wide class where it is
/// (harmless on its own).
pub(crate) const fn job_after(last: Option<bool>, now: bool) -> Option<Job> {
    match (last, now) {
        (None | Some(false), true) => Some(Job::Check),
        _ => None,
    }
}

/// Does `job`, asking for approval only when it changes something and this copy may change
/// it. Returns what Settings shows afterwards ([`Status`], not busy). A copy a standard user
/// can replace is never asked to elevate: registering is refused, and a registration an older
/// Arke wrote for it is left where it is and logged, since removing it would elevate the same
/// replaceable exe. Blocking.
pub(crate) fn run_job(machine: &dyn MachineClass, job: Job) -> Status {
    let now = machine.status();
    let may = machine.admin_write_only();
    if !may && now.ours() {
        log::warn!(
            "machine-wide COM class: a registration Arke wrote is there, but this copy is not \
             writable by administrators alone, so Arke neither uses the approval prompt to \
             change it nor removes it; an administrator can delete the class and AppID keys \
             under HKLM\\Software\\Classes, or an all-users install overwrites them"
        );
    }
    let ask = match job {
        Job::Check => None,
        Job::Register => (may && now.wants_register()).then_some(true),
        Job::Unregister => (may && now.wants_unregister()).then_some(false),
    };
    let after = match ask {
        Some(register) if machine.change(register) => machine.status(),
        _ => now,
    };
    Status {
        missing: after.wants_register(),
        busy: false,
        fixable: may,
    }
}

/// What Settings shows about it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Status {
    /// Programs running as administrator miss this Arke.
    pub(crate) missing: bool,
    /// A job runs (an approval prompt may be up).
    pub(crate) busy: bool,
    /// "Fix" would change that: this copy may register machine-wide. Without it the line
    /// explains instead of offering a button that could only be refused.
    pub(crate) fixable: bool,
}

impl Status {
    /// Whether the setting's row says that programs running as administrator still open File
    /// Explorer, with "Fix": only while the setting is on.
    pub(crate) const fn shows_line(self, setting_on: bool) -> bool {
        setting_on && self.missing
    }
}

/// The worker's state in the app: what Settings shows (following it, `redraw.rs`), and where
/// "Fix" sends its job.
pub(crate) struct State {
    status: Status,
    jobs: flume::Sender<Job>,
}

impl Global for State {}

/// Starts the worker that does the jobs (one at a time, on a thread of its own, since an
/// approval prompt waits for the user) and keeps [`status`] up to date. Returns where jobs go.
pub(crate) fn start(machine: Arc<dyn MachineClass>, cx: &mut App) -> flume::Sender<Job> {
    let (jobs, queue) = flume::unbounded::<Job>();
    let (status_tx, statuses) = flume::unbounded::<Status>();
    crate::platform::spawn_thread("machine-com-class", move || {
        let mut last = Status::default();
        while let Ok(job) = queue.recv() {
            let _ = status_tx.send(Status { busy: true, ..last });
            last = run_job(&*machine, job);
            let _ = status_tx.send(last);
        }
    });
    cx.set_global(State {
        status: Status::default(),
        jobs: jobs.clone(),
    });
    cx.spawn(async move |cx| {
        while let Ok(status) = statuses.recv_async().await {
            cx.update(|cx| {
                if cx.try_global::<State>().is_some() {
                    cx.update_global::<State, _>(|state, _| state.status = status);
                }
            });
        }
    })
    .detach();
    jobs
}

/// What Settings shows (nothing while no worker runs: a portable copy, one not resident).
pub(crate) fn status(cx: &App) -> Status {
    cx.try_global::<State>()
        .map_or_default(|state| state.status)
}

/// "Fix": asks for approval and registers the class for this exe.
pub(crate) fn fix(cx: &mut App) {
    if let Some(state) = cx.try_global::<State>() {
        let _ = state.jobs.send(Job::Register);
    }
}

/// Tests: Settings shows `status`; the jobs "Fix" sends arrive on the receiver.
#[cfg(test)]
pub(crate) fn set_for_test(status: Status, cx: &mut App) -> flume::Receiver<Job> {
    let (jobs, queue) = flume::unbounded();
    cx.set_global(State { status, jobs });
    queue
}

/// Removing Arke: removes what Arke registered machine-wide for `exe` (one approval prompt when
/// there is something and this copy may). Declined, or a copy a standard user can replace, it
/// stays (see the module's notes). Blocking.
pub(crate) fn remove_for_uninstall(exe: &Path) {
    let _ = run_job(&SystemMachine::new(exe.to_path_buf()), Job::Unregister);
}

/// What the elevated run is to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Elevated {
    /// Register the class for this exe.
    Register(PathBuf),
    /// Remove what Arke registered for this exe.
    Unregister(PathBuf),
}

/// Why the elevated run refused its arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Refused {
    /// Not one of the two flags followed by exactly one path.
    #[error("expected --register-elevated or --unregister-elevated and one exe path")]
    Arguments,
    /// A portable copy leaves the registry alone (#345).
    #[error("a portable copy leaves the registry alone")]
    Portable,
    /// Not an absolute `.exe` path without a quote.
    #[error("not an absolute exe path")]
    NotAnExe,
    /// Not the exe running: the run only ever registers itself.
    #[error("not this exe")]
    NotThisExe,
    /// The exe or its folder is writable by a standard user: registering it machine-wide
    /// would point every account at a binary one user can replace.
    #[error("the exe is not writable by administrators alone")]
    UserWritable,
}

/// Checks the elevated run's command line (`args` with the program first) against its own exe
/// `own`: one of the two flags, then exactly one absolute `.exe` path without a quote that names
/// `own` (letter case aside). Anything else is refused, so the run can't be made to register
/// another program machine-wide, a copy that keeps the registry alone (`portable`), or a copy
/// a standard user can replace (`admin_write_only` is false): this run is already elevated, so
/// its refusal is the second lock behind the copy that asked for approval never asking.
pub(crate) fn parse(
    args: &[String],
    own: &Path,
    portable: bool,
    admin_write_only: bool,
) -> Result<Elevated, Refused> {
    let [_, flag, path] = args else {
        return Err(Refused::Arguments);
    };
    let register = match flag.as_str() {
        REGISTER_ARG => true,
        UNREGISTER_ARG => false,
        _ => return Err(Refused::Arguments),
    };
    if portable {
        return Err(Refused::Portable);
    }
    let path = Path::new(path);
    let is_exe = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));
    if !path.is_absolute() || !is_exe || path.to_string_lossy().contains('"') {
        return Err(Refused::NotAnExe);
    }
    if !path.as_os_str().eq_ignore_ascii_case(own.as_os_str()) {
        return Err(Refused::NotThisExe);
    }
    if !admin_write_only {
        return Err(Refused::UserWritable);
    }
    // The run's own path from here on, not the argument.
    let exe = own.to_path_buf();
    Ok(if register {
        Elevated::Register(exe)
    } else {
        Elevated::Unregister(exe)
    })
}

/// Does what `job` says in `reg` (the machine-wide registry in the elevated run). The exit code:
/// 0 done (or nothing to do, such as the installer's registration), [`FAILED`] when a registry
/// call failed.
fn perform(reg: &dyn Registry, job: &Elevated) -> u8 {
    let exists = |path: &Path| path.exists();
    let done = match job {
        Elevated::Register(exe) => machine::ensure(reg, exe, &exists).map(drop),
        Elevated::Unregister(exe) => machine::unregister(reg, exe, &exists).map(drop),
    };
    if done.is_ok() { 0 } else { FAILED }
}

/// `tetra.exe --register-elevated "<exe>"` and `--unregister-elevated "<exe>"`, started elevated by
/// [`SystemMachine::change`]; `None` for any other command line. Exits 0 when done,
/// [`REFUSED`] for arguments [`parse`] refuses, [`FAILED`] when the registry refused. Writes no
/// log (it runs before Arke's log is opened); the Arke that started it logs the exit code.
pub(crate) fn run_cli(args: &[String]) -> Option<std::process::ExitCode> {
    let flag = args.get(1)?;
    if flag != REGISTER_ARG && flag != UNREGISTER_ARG {
        return None;
    }
    let code = match std::env::current_exe() {
        Ok(own) => match parse(
            args,
            &own,
            crate::paths::is_portable(),
            super::admin_writable::exe_admin_write_only(&own),
        ) {
            Ok(job) => perform(&super::registry::MachineRegistry, &job),
            Err(_) => REFUSED,
        },
        Err(_) => REFUSED,
    };
    Some(std::process::ExitCode::from(code))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use arke_core::folder_handler::MemoryRegistry;
    use parking_lot::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    const EXE: &str = r"D:\APP\Tool\Arke\tetra.exe";
    const SERVER: &str =
        r"Software\Classes\CLSID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}\LocalServer32";

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|&a| a.to_owned()).collect()
    }

    /// The elevated run takes one of its two flags and exactly one path, which must be its own
    /// exe; it never takes another program, a relative path or extra arguments.
    #[test]
    fn the_elevated_run_only_takes_its_own_exe() {
        let own = Path::new(EXE);
        let parse = |list: &[&str]| parse(&args(list), own, false, true);
        assert_eq!(
            parse(&["tetra.exe", REGISTER_ARG, EXE]),
            Ok(Elevated::Register(own.to_path_buf()))
        );
        assert_eq!(
            parse(&["tetra.exe", UNREGISTER_ARG, &EXE.to_lowercase()]),
            Ok(Elevated::Unregister(own.to_path_buf())),
            "letter case aside"
        );
        let other_program = r"C:\Windows\System32\cmd.exe";
        let round_about = r"D:\APP\Tool\Arke\..\Arke\tetra.exe";
        let script = r"D:\APP\Tool\Arke\arke.bat";
        let injected = r#"D:\APP\Tool\Arke\tetra.exe" --x ""#;
        for (list, why) in [
            (&["tetra.exe", REGISTER_ARG][..], Refused::Arguments),
            (
                &["tetra.exe", REGISTER_ARG, EXE, EXE][..],
                Refused::Arguments,
            ),
            (&["tetra.exe", "--register", EXE][..], Refused::Arguments),
            (
                &["tetra.exe", REGISTER_ARG, other_program][..],
                Refused::NotThisExe,
            ),
            (
                &["tetra.exe", REGISTER_ARG, round_about][..],
                Refused::NotThisExe,
            ),
            (
                &["tetra.exe", REGISTER_ARG, "tetra.exe"][..],
                Refused::NotAnExe,
            ),
            (&["tetra.exe", REGISTER_ARG, script][..], Refused::NotAnExe),
            (
                &["tetra.exe", REGISTER_ARG, injected][..],
                Refused::NotAnExe,
            ),
            (&["tetra.exe", REGISTER_ARG, ""][..], Refused::NotAnExe),
        ] {
            assert_eq!(parse(list), Err(why), "{list:?}");
        }
        assert_eq!(
            super::parse(&args(&["tetra.exe", REGISTER_ARG, EXE]), own, true, true),
            Err(Refused::Portable)
        );
        // A copy a standard user can replace is refused either way, registering or removing:
        // this run is already elevated, so it must not act for such an exe at all.
        for flag in [REGISTER_ARG, UNREGISTER_ARG] {
            assert_eq!(
                super::parse(&args(&["tetra.exe", flag, EXE]), own, false, false),
                Err(Refused::UserWritable),
                "{flag}"
            );
        }
    }

    /// The elevated run writes the class for its exe and removes it again; the registry here is
    /// a fake standing in for the machine-wide one.
    #[test]
    fn the_elevated_run_registers_and_unregisters() {
        let reg = MemoryRegistry::default();
        let exe = PathBuf::from(EXE);
        assert_eq!(perform(&reg, &Elevated::Register(exe.clone())), 0);
        assert_eq!(reg.text(SERVER, "").unwrap(), format!("\"{EXE}\""));
        assert_eq!(perform(&reg, &Elevated::Unregister(exe)), 0);
        assert_eq!(reg.text(SERVER, ""), None);
    }

    /// Toggling the setting never registers or unregisters machine-wide (no approval
    /// prompt in the default flow); turning it on only checks, so Settings can offer
    /// the explicit "Fix" action.
    #[test]
    fn toggling_the_setting_never_asks_for_approval() {
        assert_eq!(job_after(None, true), Some(Job::Check));
        assert_eq!(job_after(None, false), None);
        assert_eq!(job_after(Some(false), true), Some(Job::Check));
        assert_eq!(job_after(Some(true), false), None);
        assert_eq!(job_after(Some(true), true), None);
        assert_eq!(job_after(Some(false), false), None);
    }

    /// A [`MachineClass`] over a [`MemoryRegistry`]; `approve` answers the approval prompt.
    pub(crate) struct FakeMachine {
        pub(crate) reg: MemoryRegistry,
        exe: PathBuf,
        pub(crate) approve: AtomicBool,
        /// Whether this copy's exe and folder are administrators' alone to write.
        pub(crate) admin_write_only: AtomicBool,
        /// Each prompt: `true` to register, `false` to unregister.
        pub(crate) asked: Mutex<Vec<bool>>,
    }

    impl FakeMachine {
        pub(crate) fn new(approve: bool) -> Self {
            Self {
                reg: MemoryRegistry::default(),
                exe: PathBuf::from(EXE),
                approve: AtomicBool::new(approve),
                admin_write_only: AtomicBool::new(true),
                asked: Mutex::new(Vec::new()),
            }
        }
    }

    impl MachineClass for FakeMachine {
        fn status(&self) -> Machine {
            machine::read(&self.reg, &self.exe, &|_: &Path| true)
        }

        fn admin_write_only(&self) -> bool {
            self.admin_write_only.load(Ordering::SeqCst)
        }

        fn change(&self, register: bool) -> bool {
            self.asked.lock().push(register);
            if !self.approve.load(Ordering::SeqCst) {
                return false;
            }
            let job = if register {
                Elevated::Register(self.exe.clone())
            } else {
                Elevated::Unregister(self.exe.clone())
            };
            perform(&self.reg, &job) == 0
        }
    }

    /// Turning on asks once; declined, programs running as administrator still miss Arke (the
    /// line shows), and approved, they don't. Turning off asks once to remove it. A check never
    /// asks, and nothing is asked when there is nothing to change.
    #[test]
    fn asks_only_when_something_changes() {
        let fake = FakeMachine::new(false);
        assert!(
            run_job(&fake, Job::Check).missing,
            "nothing registered: missing"
        );
        assert!(fake.asked.lock().is_empty(), "a check never asks");
        assert!(
            run_job(&fake, Job::Register).missing,
            "declined: still missing"
        );
        assert_eq!(*fake.asked.lock(), [true]);
        assert!(run_job(&fake, Job::Unregister).missing, "still missing");
        assert_eq!(
            fake.asked.lock().len(),
            1,
            "nothing of Arke's to remove: not asked"
        );

        fake.approve.store(true, Ordering::SeqCst);
        assert!(!run_job(&fake, Job::Register).missing, "approved: reached");
        assert!(!run_job(&fake, Job::Register).missing, "already there");
        assert_eq!(*fake.asked.lock(), [true, true]);
        run_job(&fake, Job::Unregister);
        assert_eq!(*fake.asked.lock(), [true, true, false]);
        assert_eq!(fake.reg.text(SERVER, ""), None);
    }

    /// An all-users install's registration (the installer's) is never asked about: not when
    /// turning on, not when turning off.
    #[test]
    fn leaves_an_all_users_install_alone() {
        let fake = FakeMachine::new(true);
        let class = r"Software\Classes\CLSID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}";
        let app_id = r"Software\Classes\AppID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}";
        fake.reg
            .put(class, "AppID", arke_core::folder_handler::ARKE_CLSID);
        fake.reg.put(app_id, "RunAs", machine::RUN_AS);
        for exe in [EXE, r"C:\Program Files\Arke\tetra.exe"] {
            fake.reg.put(SERVER, "", &format!("\"{exe}\""));
            assert!(!run_job(&fake, Job::Register).missing, "{exe}");
            assert!(!run_job(&fake, Job::Unregister).missing, "{exe}");
        }
        assert!(fake.asked.lock().is_empty());
    }

    /// A per-user copy is never asked to elevate, turning on or off, and Settings' line has
    /// no "Fix" for it. A registration an older Arke wrote for it is left where it is, not
    /// removed by elevating the replaceable exe.
    #[test]
    fn a_user_writable_copy_is_never_asked() {
        let fake = FakeMachine::new(true);
        fake.admin_write_only.store(false, Ordering::SeqCst);
        let status = run_job(&fake, Job::Register);
        assert!(status.missing, "programs run as administrator miss it");
        assert!(!status.fixable, "and Fix could not change that");
        assert!(fake.asked.lock().is_empty(), "never asked to elevate");
        assert_eq!(fake.reg.text(SERVER, ""), None, "nothing registered");

        // What an older Arke registered for this copy: still reached, still not touched.
        let job = Elevated::Register(PathBuf::from(EXE));
        assert_eq!(perform(&fake.reg, &job), 0);
        let status = run_job(&fake, Job::Check);
        assert!(!status.missing, "the old registration still reaches it");
        run_job(&fake, Job::Unregister);
        assert!(
            fake.asked.lock().is_empty(),
            "not asked to remove it either"
        );
        assert!(
            fake.reg.text(SERVER, "").is_some(),
            "left for an administrator to remove"
        );
    }

    #[test]
    fn the_line_shows_only_while_the_setting_is_on() {
        let missing = Status {
            missing: true,
            busy: false,
            fixable: true,
        };
        assert!(missing.shows_line(true));
        assert!(!missing.shows_line(false));
        assert!(!Status::default().shows_line(true));
    }

    /// The worker runs a job and Settings' status follows: busy while it runs, then whether
    /// programs running as administrator still miss Arke.
    #[gpui::test]
    fn the_status_follows_the_worker(cx: &mut gpui::TestAppContext) {
        // The worker is a real thread; its statuses wake the app from outside the test executor.
        cx.executor().allow_parking();
        let fake = Arc::new(FakeMachine::new(false));
        let jobs = cx.update(|cx| start(Arc::clone(&fake) as Arc<dyn MachineClass>, cx));
        assert_eq!(cx.update(|cx| status(cx)), Status::default());
        jobs.send(Job::Register).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while cx.update(|cx| status(cx))
            != (Status {
                missing: true,
                busy: false,
                fixable: true,
            })
        {
            cx.run_until_parked();
            assert!(std::time::Instant::now() < deadline, "timed out");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(*fake.asked.lock(), [true]);

        // "Fix" asks again; approved, the line goes.
        fake.approve.store(true, Ordering::SeqCst);
        cx.update(fix);
        while cx.update(|cx| status(cx)).missing {
            cx.run_until_parked();
            assert!(std::time::Instant::now() < deadline, "timed out");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(*fake.asked.lock(), [true, true]);
    }
}
