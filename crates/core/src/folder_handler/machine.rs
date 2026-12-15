//! Arke's COM class in the machine-wide registry, for programs running as administrator (#451,
//! #629).
//!
//! COM doesn't read per-user classes (`HKCU\Software\Classes`) for a caller running as
//! administrator, so such a program (Task Manager's "Open file location", an editor started as
//! administrator) cannot use a per-user class. The class under `HKLM\Software\Classes` reaches
//! those callers too; its AppID's `RunAs` "Interactive User" makes COM start `tetra.exe` as the
//! signed-in user, never as administrator. The per-user folder registration itself is Tetra's
//! own `Directory`/`Drive` verb with a plain command and does not name this class.
//!
//! The installer writes these values for an all-users install (`installer/tetra.iss`), and they
//! are its own. A copy whose exe and folder only administrators can write (an all-users install
//! whose registration is missing, say) may write the same values itself, from a short run of its
//! exe with administrator approval, marked as its own ([`MARK_VALUE`]): turning the setting off
//! then removes only what Arke wrote, never the installer's. A copy a standard user can replace
//! (a per-user install) never registers machine-wide and never starts itself elevated for this:
//! the class would point every account at a binary one user can swap, and the approval prompt
//! would run that binary as administrator. Whether a copy may is [`admin_write_only`], decided
//! from the exe's and its folder's owners and DACLs by the platform layer.
//!
//! The AppID also carries explicit `LaunchPermission` and `AccessPermission`
//! ([`launch_permission`], [`access_permission`]): local activation and local calls for
//! administrators and the interactive user only, instead of the machine defaults, which can let
//! any local process (a sandboxed one included) activate the class.
//!
//! Keys here are relative to `HKEY_LOCAL_MACHINE`, through the same [`Registry`] trait as the
//! per-user registration. On their own the values open nothing.

use std::path::Path;

use super::{ARKE_CLSID, CLASSES, Error, RegValue, Registry, check_allowed, command_exe, same_exe};

/// The AppID's `RunAs`: COM starts the server as the user signed in at the console.
pub const RUN_AS: &str = "Interactive User";
/// The value under the class's key that marks the registration as Arke's own (not the
/// installer's).
pub const MARK_VALUE: &str = "RegisteredBy";
/// [`MARK_VALUE`]'s text.
pub const MARK: &str = "Open folders in Tetra";
/// The class's name, as the installer writes it.
const NAME: &str = "Tetra";

/// `Software\Classes\CLSID\{class}`.
fn class_key() -> String {
    format!(r"{CLASSES}\CLSID\{ARKE_CLSID}")
}

/// `Software\Classes\CLSID\{class}\LocalServer32`.
fn server_key() -> String {
    format!(r"{}\LocalServer32", class_key())
}

/// `Software\Classes\AppID\{class}`: the AppID has the class's id.
fn app_id_key() -> String {
    format!(r"{CLASSES}\AppID\{ARKE_CLSID}")
}

/// What the machine-wide registration is, seen from one exe ([`read`]). `ours`: Arke wrote it
/// (marked with [`MARK_VALUE`]); otherwise the installer did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Machine {
    /// Nothing COM could use safely: no server, or a server without the `RunAs` that keeps it
    /// from starting as administrator.
    Missing {
        /// Arke wrote what is there.
        ours: bool,
    },
    /// Complete, for this exe.
    This {
        /// Arke wrote it.
        ours: bool,
    },
    /// For another exe that is there: another copy's, or the installer's for all users.
    Other {
        /// Arke wrote it (for another copy).
        ours: bool,
    },
    /// For an exe that is gone (or a server value Arke can't read).
    Gone {
        /// Arke wrote it.
        ours: bool,
    },
}

impl Machine {
    /// Whether Arke wrote it.
    #[must_use]
    pub const fn ours(self) -> bool {
        match self {
            Self::Missing { ours }
            | Self::This { ours }
            | Self::Other { ours }
            | Self::Gone { ours } => ours,
        }
    }

    /// Whether programs running as administrator miss this Arke and [`register`] would change
    /// that: nothing usable is there, the exe it names is gone, or it is Arke's registration for
    /// another copy. Never the installer's for an exe that is there: that is the installer's to
    /// keep, and the resident Arke answers its callers either way.
    #[must_use]
    pub const fn wants_register(self) -> bool {
        matches!(
            self,
            Self::Missing { .. } | Self::Gone { .. } | Self::Other { ours: true }
        )
    }

    /// Whether turning the setting off removes it ([`unregister`]): Arke wrote it, and not for
    /// another copy that is still there.
    #[must_use]
    pub const fn wants_unregister(self) -> bool {
        self.ours() && !matches!(self, Self::Other { .. })
    }
}

/// What the machine-wide registration is, for `exe`. `exists` is only asked about another exe.
/// Reads only; anything that can't be read counts as not there.
pub fn read(reg: &dyn Registry, exe: &Path, exists: &dyn Fn(&Path) -> bool) -> Machine {
    let text = |key: &str, name: &str| reg.read(key, name).ok().flatten().and_then(|v| v.as_sz());
    let class = class_key();
    let ours = text(&class, MARK_VALUE).is_some_and(|mark| mark == MARK);
    let Some(server) = text(&server_key(), "") else {
        return Machine::Missing { ours };
    };
    let runs_as_user = text(&app_id_key(), "RunAs")
        .is_some_and(|run_as| run_as.eq_ignore_ascii_case(RUN_AS))
        && text(&class, "AppID").is_some_and(|id| id.eq_ignore_ascii_case(ARKE_CLSID));
    match command_exe(&server, "") {
        None if ours => Machine::Gone { ours },
        // Not a value Arke or the installer writes: somebody else's, left alone.
        None => Machine::Other { ours },
        Some(path) if same_exe(&path, exe) => {
            if runs_as_user {
                Machine::This { ours }
            } else {
                Machine::Missing { ours }
            }
        }
        Some(path) if exists(&path) => Machine::Other { ours },
        Some(_) => Machine::Gone { ours },
    }
}

/// `exe` as COM's server command line: `"<exe>"` (COM adds `-Embedding`). Refused unless it is an
/// absolute `.exe` path without a quote, which would end the quoted path early.
fn server_command(exe: &Path) -> Result<String, Error> {
    let text = exe.to_string_lossy();
    let is_exe = exe
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));
    if !exe.is_absolute() || !is_exe || text.contains('"') {
        return Err(Error::NotAnExe(text.into_owned()));
    }
    Ok(format!("\"{text}\""))
}

/// What [`ensure`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ensured {
    /// Written for `exe`.
    Registered,
    /// Nothing to do: it already reaches `exe`, or it is the installer's.
    Unchanged,
}

/// Registers Arke's class machine-wide for `exe` when [`Machine::wants_register`] says so.
/// Needs administrator rights (the elevated helper runs it).
///
/// # Errors
/// `exe` is not an exe path COM can start, or a registry call failed.
pub fn ensure(
    reg: &dyn Registry,
    exe: &Path,
    exists: &dyn Fn(&Path) -> bool,
) -> Result<Ensured, Error> {
    if !read(reg, exe, exists).wants_register() {
        return Ok(Ensured::Unchanged);
    }
    register(reg, exe)?;
    Ok(Ensured::Registered)
}

/// Writes the class for `exe`, marked as Arke's own. `RunAs` and the permissions go in first
/// and the server last, so COM never finds a server it would start as the caller (as
/// administrator), or one without the explicit permissions.
///
/// # Errors
/// As [`ensure`].
pub fn register(reg: &dyn Registry, exe: &Path) -> Result<(), Error> {
    let command = server_command(exe)?;
    let (class, server, app_id) = (class_key(), server_key(), app_id_key());
    for key in [&class, &server, &app_id] {
        check_allowed(key)?;
    }
    reg.write(&app_id, "RunAs", &RegValue::sz(RUN_AS))?;
    reg.write(&app_id, "LaunchPermission", &launch_permission())?;
    reg.write(&app_id, "AccessPermission", &access_permission())?;
    reg.write(&class, "AppID", &RegValue::sz(ARKE_CLSID))?;
    reg.write(&class, MARK_VALUE, &RegValue::sz(MARK))?;
    reg.write(&class, "", &RegValue::sz(NAME))?;
    reg.write(&server, "", &RegValue::sz(&command))
}

/// Removes what [`register`] wrote when [`Machine::wants_unregister`] says so: the server first,
/// `RunAs` last, and each key only once nothing else is in it. Returns whether anything went.
/// Needs administrator rights (the elevated helper runs it).
///
/// # Errors
/// A registry call failed.
pub fn unregister(
    reg: &dyn Registry,
    exe: &Path,
    exists: &dyn Fn(&Path) -> bool,
) -> Result<bool, Error> {
    if !read(reg, exe, exists).wants_unregister() {
        return Ok(false);
    }
    let (class, server, app_id) = (class_key(), server_key(), app_id_key());
    for key in [&class, &server, &app_id] {
        check_allowed(key)?;
    }
    reg.delete_value(&server, "")?;
    reg.delete_key_if_empty(&server)?;
    for name in [MARK_VALUE, "AppID", ""] {
        reg.delete_value(&class, name)?;
    }
    reg.delete_key_if_empty(&class)?;
    for name in ["LaunchPermission", "AccessPermission", "RunAs"] {
        reg.delete_value(&app_id, name)?;
    }
    reg.delete_key_if_empty(&app_id)?;
    Ok(true)
}

/// `COM_RIGHTS_EXECUTE`: the caller may use the class at all.
const COM_EXECUTE: u32 = 0x1;
/// `COM_RIGHTS_EXECUTE_LOCAL`: from this machine, not over the network.
const COM_EXECUTE_LOCAL: u32 = 0x2;
/// `COM_RIGHTS_ACTIVATE_LOCAL`: COM may start the server for a local caller. The remote bits
/// (`COM_RIGHTS_EXECUTE_REMOTE`, `COM_RIGHTS_ACTIVATE_REMOTE`) are left out on purpose.
const COM_ACTIVATE_LOCAL: u32 = 0x8;

/// The AppID's `LaunchPermission`: administrators and the interactive user may start the
/// server, locally only. A self-relative security descriptor, built here so the bytes are the
/// same whoever writes them (the installer writes the same value from `installer/tetra.iss`).
#[must_use]
pub fn launch_permission() -> RegValue {
    permission(COM_EXECUTE | COM_EXECUTE_LOCAL | COM_ACTIVATE_LOCAL)
}

/// The AppID's `AccessPermission`: administrators and the interactive user may call the
/// running server, locally only. See [`launch_permission`].
#[must_use]
pub fn access_permission() -> RegValue {
    permission(COM_EXECUTE | COM_EXECUTE_LOCAL)
}

/// A SID under the NT authority (`S-1-5-…`), as stored in a security descriptor.
fn sid(sub_authorities: &[u32]) -> Vec<u8> {
    let mut out = vec![1, sub_authorities.len() as u8, 0, 0, 0, 0, 0, 5];
    for sub in sub_authorities {
        out.extend_from_slice(&sub.to_le_bytes());
    }
    out
}

/// The self-relative security descriptor granting `mask` to administrators (`S-1-5-32-544`,
/// the owner and group too) and to the interactive user (`S-1-5-4`), protected from
/// inheritance: `D:P(A;;…;;;BA)(A;;…;;;IU)` with the mask's COM rights.
fn permission(mask: u32) -> RegValue {
    /// The self-relative security descriptor's header size.
    const HEADER: u32 = 20;
    let administrators = sid(&[32, 544]);
    let interactive = sid(&[4]);
    let ace = |sid: &[u8]| {
        let mut out = Vec::new();
        out.push(0); // ACCESS_ALLOWED_ACE_TYPE
        out.push(0); // no flags: applies to this object, not inherited only
        out.extend_from_slice(&((8 + sid.len()) as u16).to_le_bytes());
        out.extend_from_slice(&mask.to_le_bytes());
        out.extend_from_slice(sid);
        out
    };
    let aces = [ace(&administrators), ace(&interactive)].concat();
    let mut acl = Vec::new();
    acl.push(2); // ACL_REVISION
    acl.push(0);
    acl.extend_from_slice(&((8 + aces.len()) as u16).to_le_bytes());
    acl.extend_from_slice(&2u16.to_le_bytes()); // two ACEs
    acl.extend_from_slice(&0u16.to_le_bytes());
    acl.extend_from_slice(&aces);

    // SECURITY_DESCRIPTOR, self-relative: revision, padding, control, then the offsets of the
    // owner, group, SACL (none) and DACL from the start.
    let owner = HEADER;
    let group = owner + administrators.len() as u32;
    let dacl = group + administrators.len() as u32;
    // SE_DACL_PRESENT | SE_DACL_PROTECTED | SE_SELF_RELATIVE.
    let control: u16 = 0x0004 | 0x1000 | 0x8000;
    let mut out = Vec::new();
    out.push(1); // revision
    out.push(0);
    out.extend_from_slice(&control.to_le_bytes());
    for offset in [owner, group, 0, dacl] {
        out.extend_from_slice(&offset.to_le_bytes());
    }
    out.extend_from_slice(&administrators);
    out.extend_from_slice(&administrators);
    out.extend_from_slice(&acl);
    RegValue::binary(out)
}

/// One DACL entry, as the platform layer read it from a file or folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ace {
    /// The account or group it names, as a SID string (`S-1-5-…`).
    pub sid: String,
    /// The access mask it grants or denies.
    pub mask: u32,
    /// `true` for an allow entry, `false` for a deny entry.
    pub allow: bool,
    /// It applies to what the folder holds, not to the folder itself
    /// (`INHERIT_ONLY_ACE`): the `CREATOR OWNER` entry of a system folder, for one.
    pub inherit_only: bool,
}

/// What an [`admin_write_only`] check guards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    /// The exe or its folder itself: any write a standard user holds is one too many.
    Itself,
    /// A folder above the exe's folder: only what could replace the folder below it counts
    /// (deleting it, or rewriting its permissions). Adding a file beside it cannot, which is
    /// what the root of the system drive lets authenticated users do.
    Ancestor,
}

/// Accounts that may hold write access to a machine-wide registration's exe: the system, the
/// administrators, and the TrustedInstaller service that owns system folders.
const TRUSTED: [&str; 3] = [
    "S-1-5-18",
    "S-1-5-32-544",
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
];

/// Write access to a file or folder itself: writing or appending data (adding a file or
/// folder), writing extended attributes or attributes, deleting children, deleting the object,
/// and rewriting its DACL or owner, with the generic write and all-access rights that cover
/// them.
const WRITE_ITSELF: u32 = 0x0000_0002
    | 0x0000_0004
    | 0x0000_0010
    | 0x0000_0040
    | 0x0000_0100
    | 0x0001_0000
    | 0x0004_0000
    | 0x0008_0000
    | 0x1000_0000
    | 0x4000_0000;

/// What could replace a folder from the folder above it: deleting children, deleting the
/// ancestor itself, and rewriting its DACL or owner. Generic write is not here: on a folder
/// it adds files and folders, it does not delete the ones there.
const REPLACE_BELOW: u32 = 0x0000_0040 | 0x0001_0000 | 0x0004_0000 | 0x0008_0000 | 0x1000_0000;

/// Whether only trusted accounts (the system, administrators, TrustedInstaller) can write
/// what `owner` and `dacl` describe, as far as `guard` cares. The owner counts: an owner can
/// always rewrite the DACL. A missing owner, and a missing DACL (which lets everyone in), are
/// not admin-write-only. Deny entries are not netted against allow entries: a folder hardened
/// with a deny for users over an allow is refused, never wrongly allowed.
#[must_use]
pub fn admin_write_only(owner: Option<&str>, dacl: Option<&[Ace]>, guard: Guard) -> bool {
    if owner.is_none_or(|owner| !TRUSTED.contains(&owner)) {
        return false;
    }
    let Some(dacl) = dacl else {
        return false;
    };
    let write = match guard {
        Guard::Itself => WRITE_ITSELF,
        Guard::Ancestor => REPLACE_BELOW,
    };
    dacl.iter().all(|ace| {
        !ace.allow
            || ace.inherit_only
            || TRUSTED.contains(&ace.sid.as_str())
            || ace.mask & write == 0
    })
}

/// Whether `path` is on a local drive (`C:\…`), the only place an all-users install lives. A
/// network or device path is refused however its permissions read: whoever runs the share
/// decides what the exe is.
#[must_use]
pub fn is_local_drive_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() > 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

// Registry keys and `.exe` paths: only Windows has what these tests describe.
#[cfg(all(test, windows))]
mod tests {
    use super::super::MemoryRegistry;
    use super::*;

    const EXE: &str = r"C:\Users\me\Tools\Tetra\tetra.exe";
    const SERVER: &str =
        r"Software\Classes\CLSID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}\LocalServer32";
    const CLASS: &str = r"Software\Classes\CLSID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}";
    const APP_ID: &str = r"Software\Classes\AppID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}";

    fn exe() -> &'static Path {
        Path::new(EXE)
    }

    /// A registry with the parent keys every Windows has, so a snapshot shows only what Arke
    /// adds or leaves.
    fn machine() -> MemoryRegistry {
        let reg = MemoryRegistry::default();
        reg.make_key(r"Software\Classes\CLSID");
        reg.make_key(r"Software\Classes\AppID");
        reg
    }

    /// What `installer/tetra.iss` writes for an all-users install at `exe`.
    fn installer(reg: &MemoryRegistry, exe: &str) {
        reg.put(CLASS, "", "Tetra");
        reg.put(CLASS, "AppID", ARKE_CLSID);
        reg.put(SERVER, "", &format!("\"{exe}\""));
        reg.put(APP_ID, "RunAs", RUN_AS);
        reg.put_raw(APP_ID, "LaunchPermission", launch_permission());
        reg.put_raw(APP_ID, "AccessPermission", access_permission());
    }

    /// Every other exe is there.
    fn there(_: &Path) -> bool {
        true
    }

    /// No other exe is there.
    fn not_there(_: &Path) -> bool {
        false
    }

    const THERE: &dyn Fn(&Path) -> bool = &there;
    const NOT_THERE: &dyn Fn(&Path) -> bool = &not_there;

    #[test]
    fn registers_unregisters_and_leaves_nothing_behind() {
        let reg = machine();
        let before = reg.snapshot();
        assert_eq!(read(&reg, exe(), THERE), Machine::Missing { ours: false });
        assert_eq!(ensure(&reg, exe(), THERE).unwrap(), Ensured::Registered);
        assert_eq!(read(&reg, exe(), THERE), Machine::This { ours: true });
        assert_eq!(reg.text(SERVER, "").unwrap(), format!("\"{EXE}\""));
        assert_eq!(reg.text(APP_ID, "RunAs").as_deref(), Some(RUN_AS));
        assert_eq!(reg.text(CLASS, "AppID").as_deref(), Some(ARKE_CLSID));
        assert_eq!(
            reg.read(APP_ID, "LaunchPermission").unwrap(),
            Some(launch_permission()),
            "who may start it is written down, not left to the machine defaults"
        );
        assert_eq!(
            reg.read(APP_ID, "AccessPermission").unwrap(),
            Some(access_permission())
        );
        // Done once: nothing more to write.
        let writes = reg.writes();
        assert_eq!(ensure(&reg, exe(), THERE).unwrap(), Ensured::Unchanged);
        assert_eq!(reg.writes(), writes);

        assert!(unregister(&reg, exe(), THERE).unwrap());
        assert_eq!(reg.snapshot(), before);
        assert!(
            !unregister(&reg, exe(), THERE).unwrap(),
            "nothing left to remove"
        );
    }

    /// The installer's registration is its own: never written over while its exe is there, and
    /// never removed when the setting goes off.
    #[test]
    fn leaves_the_installers_registration_alone() {
        let reg = machine();
        installer(&reg, EXE);
        assert_eq!(read(&reg, exe(), THERE), Machine::This { ours: false });
        let installed = r"C:\Program Files\Tetra\tetra.exe";
        installer(&reg, installed);
        let before = reg.snapshot();
        let state = read(&reg, exe(), THERE);
        assert_eq!(state, Machine::Other { ours: false });
        assert!(!state.wants_register() && !state.wants_unregister());
        assert_eq!(ensure(&reg, exe(), THERE).unwrap(), Ensured::Unchanged);
        assert!(!unregister(&reg, exe(), THERE).unwrap());
        assert_eq!(reg.snapshot(), before);

        // Its exe is gone (deleted without the uninstaller): this Arke may take it over.
        assert_eq!(read(&reg, exe(), NOT_THERE), Machine::Gone { ours: false });
        assert_eq!(ensure(&reg, exe(), NOT_THERE).unwrap(), Ensured::Registered);
        assert_eq!(read(&reg, exe(), THERE), Machine::This { ours: true });
    }

    /// Arke's registration for another copy: this copy may point it at itself, but turning the
    /// setting off here doesn't remove the other copy's. One for an exe that is gone goes.
    #[test]
    fn the_registration_of_another_copy_is_pointed_here_but_not_removed() {
        let reg = machine();
        let other = Path::new(r"D:\Apps\tetra-0.11.0.exe");
        register(&reg, other).unwrap();
        let state = read(&reg, exe(), THERE);
        assert_eq!(state, Machine::Other { ours: true });
        assert!(state.wants_register() && !state.wants_unregister());
        assert!(!unregister(&reg, exe(), THERE).unwrap());

        let state = read(&reg, exe(), NOT_THERE);
        assert_eq!(state, Machine::Gone { ours: true });
        assert!(state.wants_register() && state.wants_unregister());
        assert!(unregister(&reg, exe(), NOT_THERE).unwrap());
        assert_eq!(read(&reg, exe(), THERE), Machine::Missing { ours: false });
    }

    /// A server without `RunAs` would start Arke as administrator: it counts as missing, and
    /// registering completes it.
    #[test]
    fn a_server_without_run_as_is_not_enough() {
        let reg = machine();
        reg.put(SERVER, "", &format!("\"{EXE}\""));
        let state = read(&reg, exe(), THERE);
        assert_eq!(state, Machine::Missing { ours: false });
        assert!(state.wants_register());
        assert_eq!(ensure(&reg, exe(), THERE).unwrap(), Ensured::Registered);
        assert_eq!(read(&reg, exe(), THERE), Machine::This { ours: true });
    }

    /// Only an absolute `.exe` path without a quote becomes a server command line.
    #[test]
    fn refuses_what_com_could_not_start_safely() {
        let reg = machine();
        for bad in [
            r"arke.exe",
            r"C:\Tools\arke.bat",
            r#"C:\Tools\ar"ke.exe"#,
            r"\\?\",
            "",
        ] {
            assert!(
                matches!(register(&reg, Path::new(bad)), Err(Error::NotAnExe(_))),
                "{bad}"
            );
        }
        assert_eq!(reg.writes(), 0);
    }

    /// A [`Registry`] that keeps the whole state after every change.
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
    }

    impl Registry for Recording {
        fn read(&self, key: &str, value: &str) -> Result<Option<RegValue>, Error> {
            self.reg.read(key, value)
        }
        fn key_exists(&self, key: &str) -> Result<bool, Error> {
            self.reg.key_exists(key)
        }
        fn write(&self, key: &str, value: &str, data: &RegValue) -> Result<(), Error> {
            self.reg.write(key, value, data)?;
            self.record();
            Ok(())
        }
        fn delete_value(&self, key: &str, value: &str) -> Result<(), Error> {
            self.reg.delete_value(key, value)?;
            self.record();
            Ok(())
        }
        fn delete_key_if_empty(&self, key: &str) -> Result<bool, Error> {
            let gone = self.reg.delete_key_if_empty(key)?;
            self.record();
            Ok(gone)
        }
    }

    /// No moment, registering or unregistering, has a server without `RunAs` and the explicit
    /// permissions: COM would start Arke as the administrator calling it, or let the machine
    /// defaults decide who may.
    #[test]
    fn never_a_server_without_run_as() {
        let rec = Recording::default();
        rec.reg.make_key(r"Software\Classes\CLSID");
        register(&rec, exe()).unwrap();
        assert!(unregister(&rec, exe(), THERE).unwrap());
        let value = |state: &[(String, String, String)], key: &str, name: &str| {
            let key = key.to_lowercase();
            state.iter().any(|(k, n, _)| *k == key && n == name)
        };
        let states = rec.states.lock();
        assert!(!states.is_empty());
        for state in states.iter() {
            assert!(
                !value(state, SERVER, "")
                    || (value(state, APP_ID, "runas")
                        && value(state, APP_ID, "launchpermission")
                        && value(state, APP_ID, "accesspermission")),
                "a server without RunAs or the permissions: {state:?}"
            );
        }
    }

    /// The permission values are pinned byte for byte: `installer/tetra.iss` writes the same
    /// bytes for an all-users install, so a change here must change it there too. Local rights
    /// only (no remote execute or activation), for administrators and the interactive user.
    #[test]
    fn the_permissions_are_the_bytes_the_installer_writes() {
        let hex = |value: &RegValue| {
            assert_eq!(value.kind, super::super::REG_BINARY);
            crate::format::hex(&value.data)
        };
        assert_eq!(
            hex(&launch_permission()),
            "010004901400000024000000000000003400000001020000000000052000000020020000\
             010200000000000520000000200200000200340002000000000018000b00000001020000\
             000000052000000020020000000014000b000000010100000000000504000000"
        );
        assert_eq!(
            hex(&access_permission()),
            "010004901400000024000000000000003400000001020000000000052000000020020000\
             010200000000000520000000200200000200340002000000000018000300000001020000\
             0000000520000000200200000000140003000000010100000000000504000000"
        );
    }

    fn ace(sid: &str, mask: u32) -> Ace {
        Ace {
            sid: sid.to_owned(),
            mask,
            allow: true,
            inherit_only: false,
        }
    }

    /// An all-users install (`Program Files`): the system, administrators and TrustedInstaller
    /// write, users only read and run, and the inherit-only `CREATOR OWNER` entry does not
    /// count against the folder itself.
    #[test]
    fn an_all_users_install_is_admin_write_only() {
        const FULL: u32 = 0x001f_01ff;
        const READ_RUN: u32 = 0x0012_00a9;
        let dacl = [
            ace("S-1-5-18", FULL),
            ace("S-1-5-32-544", FULL),
            ace(
                "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
                FULL,
            ),
            ace("S-1-5-32-545", READ_RUN),
            Ace {
                inherit_only: true,
                ..ace("S-1-3-0", FULL)
            },
        ];
        for owner in ["S-1-5-32-544", "S-1-5-18"] {
            assert!(admin_write_only(Some(owner), Some(&dacl), Guard::Itself));
            assert!(admin_write_only(Some(owner), Some(&dacl), Guard::Ancestor));
        }
    }

    /// A per-user install, and every way of dressing one up, is not: the user owns it, or
    /// holds write, delete, generic write, or the right to rewrite the permissions, or there
    /// is no DACL at all. A deny entry does not rescue an allow.
    #[test]
    fn a_user_writable_copy_is_not_admin_write_only() {
        const USER: &str = "S-1-5-21-1000";
        const FULL: u32 = 0x001f_01ff;
        let admins = [ace("S-1-5-32-544", FULL)];
        assert!(!admin_write_only(Some(USER), Some(&admins), Guard::Itself));
        assert!(!admin_write_only(None, Some(&admins), Guard::Itself));
        assert!(!admin_write_only(Some("S-1-5-32-544"), None, Guard::Itself));
        for mask in [
            0x0000_0002, // write data
            0x0000_0040, // delete children
            0x0001_0000, // delete
            0x0004_0000, // write DACL
            0x1000_0000, // generic all
            0x4000_0000, // generic write
        ] {
            let dacl = [ace("S-1-5-32-544", FULL), ace(USER, mask)];
            assert!(
                !admin_write_only(Some("S-1-5-32-544"), Some(&dacl), Guard::Itself),
                "mask {mask:#x}"
            );
        }
        let denied = [
            ace(USER, FULL),
            Ace {
                allow: false,
                ..ace(USER, FULL)
            },
        ];
        assert!(!admin_write_only(
            Some("S-1-5-32-544"),
            Some(&denied),
            Guard::Itself
        ));
    }

    /// Above the exe's folder, only replacing the folder counts: the system drive's root lets
    /// authenticated users add folders, which must not refuse an all-users install, while
    /// deleting children there must.
    #[test]
    fn an_ancestor_must_not_let_users_replace_the_folder() {
        const ADD_FOLDER: u32 = 0x0000_0004;
        let root = [
            ace("S-1-5-11", ADD_FOLDER),
            ace("S-1-5-32-545", 0x0012_00a9),
        ];
        assert!(admin_write_only(
            Some("S-1-5-18"),
            Some(&root),
            Guard::Ancestor
        ));
        assert!(!admin_write_only(
            Some("S-1-5-18"),
            Some(&root),
            Guard::Itself
        ));
        let replaceable = [ace("S-1-5-11", 0x0000_0040)];
        assert!(!admin_write_only(
            Some("S-1-5-18"),
            Some(&replaceable),
            Guard::Ancestor
        ));
    }

    #[test]
    fn only_a_local_drive_is_an_all_users_install() {
        assert!(is_local_drive_path(r"C:\Program Files\Tetra\tetra.exe"));
        assert!(is_local_drive_path("d:/Apps/Tetra/tetra.exe"));
        for path in [
            r"\\server\share\tetra.exe",
            r"\\?\C:\Program Files\Tetra\tetra.exe",
            r"\Program Files\Tetra\tetra.exe",
            "tetra.exe",
            r"C:tetra.exe",
            "",
        ] {
            assert!(!is_local_drive_path(path), "{path}");
        }
    }
}
