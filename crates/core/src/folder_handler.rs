//! "Open folders in Tetra" at the shell level: registers Tetra as the folder handler for the current
//! Windows account, and undoes it exactly.
//!
//! The per-user way Maguro uses (`HKCU` only, nothing outside `Software\Classes`): Tetra adds its
//! own verb instead of overwriting the shell's.
//! - `Directory\shell\Tetra\command` runs `"<tetra.exe>" "%1"` and `Drive\shell\Tetra\command`
//!   runs `"<tetra.exe>" "%1\\"` (a drive's `%1` is `C:\`, whose trailing backslash would escape
//!   the closing quote), and each class's `shell` default value names `Tetra`, so the verb is the
//!   default for file-system folders and drives. The `Folder` class's `open` and `explore` verbs
//!   are never touched and there is no per-user COM class, so virtual folders (Control Panel,
//!   This PC, `shell:` paths) stay with File Explorer; anything of that kind that still reaches
//!   `tetra.exe` is handed to `explorer.exe` (see `takeover::route_argument`). A registration an
//!   older Tetra wrote the old way (those `Folder` verbs, the per-user COM class) is migrated:
//!   what was there before it is put back from the backup first, then the verb above is registered.
//! - `Folder\shell\opennewwindow\command` runs `"<tetra.exe>" --new-window "%1"` with an empty
//!   `DelegateExecute`, so the shell runs the command: File Explorer's "Open in new window" opens
//!   a window of Tetra's of its own, whatever "single window" says. Without it File Explorer
//!   opened its window first, which Tetra then took over. Under `Directory` and `Drive` the shell
//!   lists the verb but runs `Folder`'s. This is the one `Folder` verb Tetra writes. It is part of
//!   the normal registration ([`specs`]), so turning the setting off puts it back exactly.
//! - The same verb on the places Win+E and the taskbar icon open ([`HOME_CLSIDS`]: Quick access,
//!   Home and This PC), as Windows has it. A folder's own class comes before `Folder`, so those
//!   places stay File Explorer's and never reach Tetra. A value that already says the same is not
//!   Tetra's and is left where it is. They stay after Tetra while somebody else has a value in
//!   the verb's key ([`keep_home_verbs`]).
//! - Win+E: `CLSID\{52205fd8-...}\shell\opennewwindow\command` with an empty `DelegateExecute`
//!   runs `"<tetra.exe>" --home`. Only on request ([`apply_scoped`]): File Explorer started from
//!   the taskbar or Start runs the same verb, so this also replaces File Explorer started on
//!   purpose. This is separate from the folder registration and does not depend on it.
//!
//! Everything goes through the [`Registry`] trait (the app implements it with the Win32 registry
//! API; tests use [`MemoryRegistry`]) and the [`BackupStore`] trait (the previous values are saved
//! to `%APPDATA%\Tetra\folder-handler-backup.json` before the first write). Turning it off puts
//! every value back exactly as it was and deletes only the keys Tetra created. All operations are
//! idempotent and safe to repeat after a partial run.

pub mod machine;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

/// Where every key Arke touches lives, relative to `HKEY_CURRENT_USER`.
pub const CLASSES: &str = r"Software\Classes";
/// File name of the backup, inside Arke's settings folder.
pub const BACKUP_FILE: &str = "folder-handler-backup.json";
/// `REG_SZ`.
pub const REG_SZ: u32 = 1;
/// `REG_BINARY`.
pub const REG_BINARY: u32 = 3;
/// `REG_DWORD`.
const REG_DWORD: u32 = 4;

/// The Win+E handler's class id.
const WIN_E_CLSID: &str = "{52205fd8-5dfb-447d-801a-d0b52f2e83e1}";
/// Tetra's own folder-open COM class. The per-user registration no longer names it; it is
/// registered machine-wide only, by an all-users install or the explicit "Fix" button
/// ([`machine`]), for programs running as administrator.
pub const ARKE_CLSID: &str = "{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}";
/// Tetra's own verb, added under each class in [`VERB_CLASSES`].
const VERB: &str = "Tetra";
/// The classes Tetra's verb is added to: file-system folders and drives. Never `Folder`, which
/// also covers virtual folders.
const VERB_CLASSES: [&str; 2] = ["Directory", "Drive"];
/// File Explorer's "Open in new window". The shell names this verb when it asks for a window of
/// Tetra's own. The one `Folder` verb Tetra writes; `open` and `explore` stay the shell's.
pub const NEW_WINDOW_VERB: &str = "opennewwindow";
/// What follows the exe in [`NEW_WINDOW_VERB`]'s command.
const NEW_WINDOW_ARGS: &str = r#" --new-window "%1""#;
/// The places Win+E opens: Quick access (Windows 10), Home (Windows 11) and This PC. Their own
/// class comes before `Folder`, so [`NEW_WINDOW_VERB`] here stays File Explorer's.
const HOME_CLSIDS: [&str; 3] = [
    "{679f85cb-0220-4080-b29b-5540cc05aab6}",
    "{f874310e-b6b7-47dc-bc84-b9e6b38f5903}",
    "{20D04FE0-3AEA-1069-A2D8-08002B30309D}",
];
/// The shell's own handler of the folder verbs. [`HOME_CLSIDS`] delegate to it.
const STOCK_CLSID: &str = "{11dbb47c-a525-400b-9e80-a54615a090c0}";
/// Verbs of the `Folder` class an older Tetra overwrote. Only read to migrate or undo that
/// registration, never written now. [`NEW_WINDOW_VERB`] is not one of them.
const LEGACY_FOLDER_VERBS: [&str; 2] = ["open", "explore"];

/// Why registering or restoring failed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A registry call failed.
    #[error("registry: {0}")]
    Registry(String),
    /// The backup could not be read or written.
    #[error("backup: {0}")]
    Backup(String),
    /// A key outside `HKCU\Software\Classes` was about to be touched.
    #[error("refusing to touch a key outside Software\\Classes: {0}")]
    Outside(String),
    /// Not a path COM can start: not an absolute `.exe` path, or one with a quote in it.
    #[error("not an exe path COM can start: {0}")]
    NotAnExe(String),
}

/// A registry value as stored: its type and raw bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegValue {
    /// `REG_*` type.
    pub kind: u32,
    /// Raw data.
    #[serde(with = "hex")]
    pub data: Vec<u8>,
}

impl RegValue {
    /// A `REG_SZ` value.
    #[must_use]
    pub fn sz(text: &str) -> Self {
        let data = text
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        Self { kind: REG_SZ, data }
    }

    /// A `REG_BINARY` value.
    #[must_use]
    pub fn binary(data: Vec<u8>) -> Self {
        Self {
            kind: REG_BINARY,
            data,
        }
    }

    /// A `REG_DWORD` value.
    #[must_use]
    fn dword(number: u32) -> Self {
        Self {
            kind: REG_DWORD,
            data: number.to_le_bytes().to_vec(),
        }
    }

    /// The text of a `REG_SZ` value (without the terminator).
    #[must_use]
    pub fn as_sz(&self) -> Option<String> {
        if self.kind != REG_SZ || !self.data.len().is_multiple_of(2) {
            return None;
        }
        let units: Vec<u16> = self
            .data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_le_bytes(c))
            .collect();
        let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
        String::from_utf16(&units[..end]).ok()
    }
}

/// Raw data as a hex string in the JSON backup.
mod hex {
    use serde::{Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(data: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&crate::format::hex(data))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let text = String::deserialize(d)?;
        crate::format::from_hex(&text).ok_or_else(|| serde::de::Error::custom("bad hex"))
    }
}

/// The per-user registry, keys relative to `HKEY_CURRENT_USER`. The value name `""` is a key's
/// default value.
pub trait Registry: Send + Sync {
    /// The value, or `None` when the key or the value does not exist.
    ///
    /// # Errors
    /// The registry call failed.
    fn read(&self, key: &str, value: &str) -> Result<Option<RegValue>, Error>;
    /// Whether the key exists.
    ///
    /// # Errors
    /// The registry call failed.
    fn key_exists(&self, key: &str) -> Result<bool, Error>;
    /// Writes the value, creating the key (and its parents) when needed.
    ///
    /// # Errors
    /// The registry call failed.
    fn write(&self, key: &str, value: &str, data: &RegValue) -> Result<(), Error>;
    /// Deletes the value; not an error when it is already gone.
    ///
    /// # Errors
    /// The registry call failed.
    fn delete_value(&self, key: &str, value: &str) -> Result<(), Error>;
    /// Deletes the key when it has no values and no subkeys. `Ok(true)` when it is gone
    /// afterwards, `Ok(false)` when something is still in it.
    ///
    /// # Errors
    /// The registry call failed.
    fn delete_key_if_empty(&self, key: &str) -> Result<bool, Error>;
}

/// Where the backup of the previous values is kept.
pub trait BackupStore: Send + Sync {
    /// The saved backup, `None` only when there is no backup file.
    ///
    /// # Errors
    /// The store failed, including when a backup file exists but cannot be parsed. Callers must
    /// not treat that as no backup: the originals are unknown and must not be overwritten.
    fn load(&self) -> Result<Option<Backup>, Error>;
    /// Saves the backup, replacing the old one.
    ///
    /// # Errors
    /// The store failed.
    fn save(&self, backup: &Backup) -> Result<(), Error>;
    /// Deletes the backup.
    ///
    /// # Errors
    /// The store failed.
    fn remove(&self) -> Result<(), Error>;
}

/// How to recognise a value Arke wrote (as opposed to one somebody else set).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pattern {
    /// Exactly this text, or a `REG_DWORD` of this number.
    Literal(String),
    /// `"<some arke.exe>"` followed by this suffix.
    Command(String),
    /// A `DelegateExecute` as an older Tetra wrote it on the `Folder` verbs: empty (the shell
    /// runs the command) or Tetra's class id (the shell calls Tetra over COM). Kept so a backup
    /// from that registration still parses and can be migrated or put back.
    Delegate,
}

impl Pattern {
    /// Whether `value` is something Arke wrote.
    #[must_use]
    pub fn matches(&self, value: &RegValue) -> bool {
        let Some(text) = value.as_sz() else {
            let number = |text: &String| text.parse().is_ok_and(|n| *value == RegValue::dword(n));
            return matches!(self, Self::Literal(expected) if number(expected));
        };
        match self {
            Self::Literal(expected) => text == *expected,
            Self::Command(suffix) => {
                command_exe(&text, suffix).is_some_and(|exe| is_arke_exe(&exe_file_name(&exe)))
            }
            Self::Delegate => text.is_empty() || text.eq_ignore_ascii_case(ARKE_CLSID),
        }
    }
}

/// Whether an exe is Tetra by its file name: `tetra.exe`, or a release download as it comes
/// (`tetra-0.1.1.exe`, `tetra-0.1.1-arm64.exe`). Only a version after the hyphen counts:
/// `tetra-fork.exe` is somebody else's program, and matching it would record their handler
/// as Tetra's own and delete it on restore instead of putting it back. `tetra-indexd.exe`
/// is the search service. `arke.exe` is not Tetra, so turning the setting off does not undo
/// an installed Arke.
#[must_use]
pub fn is_arke_exe(name: &str) -> bool {
    let path = Path::new(name);
    let exe = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));
    let stem = path
        .file_stem()
        .map_or_default(|s| s.to_string_lossy().to_ascii_lowercase());
    let release = stem
        .strip_prefix("tetra-")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
    // Tetra's own exe only. Matching `arke.exe` would undo an installed Arke.
    exe && (stem == "tetra" || release)
}

/// An exe path's file name, split on `\` as Windows paths are written in the registry
/// (not on the host's separator, so this also reads them correctly in tests off Windows).
fn exe_file_name(exe: &Path) -> String {
    let text = exe.as_os_str().to_string_lossy();
    text.rsplit(['\\', '/'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// The exe path inside `"<exe>"<suffix>`.
fn command_exe(text: &str, suffix: &str) -> Option<PathBuf> {
    let rest = text.strip_prefix('"')?;
    let (exe, tail) = rest.split_once('"')?;
    (tail == suffix).then(|| PathBuf::from(exe))
}

/// The exe a registered command points at, if `text` is a command Arke wrote.
#[must_use]
pub fn registered_exe(text: &str) -> Option<PathBuf> {
    [r#" "%1""#, r#" "%1\\""#, NEW_WINDOW_ARGS, " --home"]
        .iter()
        .find_map(|suffix| command_exe(text, suffix))
}

/// One value Arke manages.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Spec {
    key: String,
    value: &'static str,
    data: String,
    pattern: Pattern,
    /// Windows' own value, written under another key: one that is already there is not Tetra's.
    stock: bool,
}

impl Spec {
    /// As the registry holds it. A stock number is a `REG_DWORD` (the flag File Explorer reads);
    /// everything else is text.
    fn data(&self) -> RegValue {
        match self.data.parse() {
            Ok(number) if self.stock => RegValue::dword(number),
            _ => RegValue::sz(&self.data),
        }
    }
}

fn classes_key(rest: &str) -> String {
    format!(r"{CLASSES}\{rest}")
}

/// Every value Tetra writes for the exe at `exe`; the Win+E class only with `win_e`. Per class
/// the verb (its label, then its command) goes in before the `shell` default value names it, so
/// the default verb never points at a verb that is not there yet.
fn specs(exe: &Path, win_e: bool) -> Vec<Spec> {
    let mut out = Vec::new();
    for class in VERB_CLASSES {
        out.extend(verb_specs(exe, class));
    }
    // Before Folder's verb, so Win+E's places never fall through to it while it is written.
    out.extend(HOME_CLSIDS.iter().flat_map(|id| home_specs(id)));
    out.extend(opennewwindow_specs(exe));
    if win_e {
        out.extend(win_e_specs(exe));
    }
    out
}

/// Tetra's verb under `class` (`Directory` or `Drive`) and the `shell` default value naming it.
/// A drive's `%1` ends in a backslash (`C:\`), which inside quotes would escape the closing
/// quote when the command line is parsed, so the drive command doubles it: `"%1\\"` reaches
/// Tetra as `C:\`. A folder's `%1` has no trailing backslash and is quoted plainly.
fn verb_specs(exe: &Path, class: &str) -> Vec<Spec> {
    let suffix = if class == "Drive" {
        r#" "%1\\""#
    } else {
        r#" "%1""#
    };
    vec![
        Spec {
            key: verb_key(class),
            value: "",
            data: VERB.to_owned(),
            pattern: Pattern::Literal(VERB.to_owned()),
            stock: false,
        },
        Spec {
            key: verb_command_key(class),
            value: "",
            data: format!(r#""{}"{suffix}"#, exe.display()),
            pattern: Pattern::Command(suffix.into()),
            stock: false,
        },
        Spec {
            key: shell_key(class),
            value: "",
            data: VERB.to_owned(),
            pattern: Pattern::Literal(VERB.to_owned()),
            stock: false,
        },
    ]
}

/// `Folder`'s [`NEW_WINDOW_VERB`], in command mode: an empty `DelegateExecute` makes the shell
/// run the command instead of its stock handler. No per-user COM class is named.
fn opennewwindow_specs(exe: &Path) -> Vec<Spec> {
    let key = new_window_command_key();
    vec![
        Spec {
            key: key.clone(),
            value: "",
            data: format!(r#""{}"{NEW_WINDOW_ARGS}"#, exe.display()),
            pattern: Pattern::Command(NEW_WINDOW_ARGS.into()),
            stock: false,
        },
        Spec {
            key,
            value: "DelegateExecute",
            data: String::new(),
            pattern: Pattern::Literal(String::new()),
            stock: false,
        },
    ]
}

/// `Software\Classes\Folder\shell\opennewwindow\command`.
fn new_window_command_key() -> String {
    classes_key(&format!(r"Folder\shell\{NEW_WINDOW_VERB}\command"))
}

/// [`NEW_WINDOW_VERB`] of one place in [`HOME_CLSIDS`], as Windows has it under `Folder`. The
/// name needs no value of its own. `LaunchExplorerFlags` has to be a dword: as text, or missing,
/// File Explorer opened This PC in the window that was already there.
fn home_specs(clsid: &str) -> Vec<Spec> {
    let stock = |key: String, value, data: &str| Spec {
        key,
        value,
        data: data.to_owned(),
        pattern: Pattern::Literal(data.to_owned()),
        stock: true,
    };
    let verb = classes_key(&format!(r"CLSID\{clsid}\shell\{NEW_WINDOW_VERB}"));
    vec![
        stock(verb.clone(), "LaunchExplorerFlags", "1"),
        stock(verb.clone(), "OnlyInBrowserWindow", ""),
        stock(verb.clone(), "MultiSelectModel", "Document"),
        stock(format!(r"{verb}\command"), "DelegateExecute", STOCK_CLSID),
    ]
}

/// `Software\Classes\<class>\shell`.
fn shell_key(class: &str) -> String {
    classes_key(&format!(r"{class}\shell"))
}

/// `Software\Classes\<class>\shell\Tetra`.
fn verb_key(class: &str) -> String {
    classes_key(&format!(r"{class}\shell\{VERB}"))
}

/// `Software\Classes\<class>\shell\Tetra\command`.
fn verb_command_key(class: &str) -> String {
    classes_key(&format!(r"{class}\shell\{VERB}\command"))
}

/// What an older Tetra wrote per-user: the `open` and `explore` commands and their
/// `DelegateExecute` values, and Tetra's COM class. Never written now ([`NEW_WINDOW_VERB`] is
/// current, not part of this); only recognised so that registration can be migrated or undone.
fn legacy_specs(exe: &Path) -> Vec<Spec> {
    let mut out = Vec::new();
    for verb in LEGACY_FOLDER_VERBS {
        let key = classes_key(&format!(r"Folder\shell\{verb}\command"));
        out.push(Spec {
            key: key.clone(),
            value: "",
            data: format!(r#""{}" "%1""#, exe.display()),
            pattern: Pattern::Command(r#" "%1""#.into()),
            stock: false,
        });
        out.push(Spec {
            key,
            value: "DelegateExecute",
            data: String::new(),
            pattern: Pattern::Delegate,
            stock: false,
        });
    }
    out.push(com_class_spec(exe));
    out
}

/// Whether a backup entry is part of the old registration ([`legacy_specs`]): the `open` and
/// `explore` verbs and the per-user COM class. [`NEW_WINDOW_VERB`] is current, so a prefix check
/// is not enough — `Folder\shell\open` is a prefix of `Folder\shell\opennewwindow`.
fn is_legacy(entry: &BackupEntry) -> bool {
    entry.key.eq_ignore_ascii_case(&com_class_key()) || legacy_folder_key(&entry.key)
}

/// Whether `key` is `root` or a key under it, on a path boundary.
fn key_under(key: &str, root: &str) -> bool {
    let Some(head) = key.get(..root.len()) else {
        return false;
    };
    head.eq_ignore_ascii_case(root)
        && (key.len() == root.len() || key.as_bytes().get(root.len()) == Some(&b'\\'))
}

/// `Folder\shell\open` and `Folder\shell\explore`, and keys under them. Not [`NEW_WINDOW_VERB`].
fn legacy_folder_key(key: &str) -> bool {
    LEGACY_FOLDER_VERBS
        .iter()
        .any(|verb| key_under(key, &classes_key(&format!(r"Folder\shell\{verb}"))))
}

/// The per-user registration of Tetra's COM class an older Tetra wrote. COM appends
/// `-Embedding` when it starts this.
fn com_class_spec(exe: &Path) -> Spec {
    Spec {
        key: com_class_key(),
        value: "",
        data: format!(r#""{}""#, exe.display()),
        pattern: Pattern::Command(String::new()),
        stock: false,
    }
}

/// The key of Tetra's per-user COM class registration (legacy; see [`legacy_specs`]).
fn com_class_key() -> String {
    classes_key(&format!(r"CLSID\{ARKE_CLSID}\LocalServer32"))
}

/// Sorts backup entries into the order they are put back in, whatever order the backup lists
/// them in (each build writes it in its own order): a class's `shell` default value first, so
/// the default verb stops naming Tetra before its verb goes; then commands and labels; then
/// `DelegateExecute` values, after the commands they belong to; the legacy COM class last,
/// after every verb that may name it. The sort is stable, so entries of the same kind keep
/// their order.
fn in_put_back_order(entries: &mut [BackupEntry]) {
    let class = com_class_key();
    let shells: Vec<String> = VERB_CLASSES.iter().map(|c| shell_key(c)).collect();
    entries.sort_by_key(|entry| {
        if shells.iter().any(|k| entry.key.eq_ignore_ascii_case(k)) {
            0
        } else if entry.key.eq_ignore_ascii_case(&class) {
            3
        } else {
            1 + u8::from(!entry.value.is_empty())
        }
    });
}

/// The Win+E verb's values.
fn win_e_specs(exe: &Path) -> Vec<Spec> {
    let key = classes_key(&format!(r"CLSID\{WIN_E_CLSID}\shell\opennewwindow\command"));
    vec![
        Spec {
            key: key.clone(),
            value: "",
            data: format!(r#""{}" --home"#, exe.display()),
            pattern: Pattern::Command(" --home".into()),
            stock: false,
        },
        // Empty on purpose: the shell then runs the default value instead of the stock handler.
        Spec {
            key,
            value: "DelegateExecute",
            data: String::new(),
            pattern: Pattern::Literal(String::new()),
            stock: false,
        },
    ]
}

/// `key` and every key above it that lies below `Software\Classes`, top first.
fn chain(key: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(next) = key[at..].find('\\') {
        at += next;
        if at > CLASSES.len() {
            out.push(key[..at].to_owned());
        }
        at += 1;
    }
    out.push(key.to_owned());
    out
}

fn check_allowed(key: &str) -> Result<(), Error> {
    let prefix = format!(r"{CLASSES}\");
    if key.len() > prefix.len()
        && key.is_char_boundary(prefix.len())
        && key[..prefix.len()].eq_ignore_ascii_case(&prefix)
    {
        Ok(())
    } else {
        Err(Error::Outside(key.to_owned()))
    }
}

/// What was there before Arke wrote a value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupEntry {
    /// Key, relative to `HKEY_CURRENT_USER`.
    pub key: String,
    /// Value name (`""` is the default value).
    pub value: String,
    /// How to recognise what Arke wrote.
    pub ours: Pattern,
    /// The value that was there; `None` when there was none.
    pub prior: Option<RegValue>,
}

/// Everything needed to undo the registration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backup {
    /// Format version.
    pub version: u32,
    /// Values Arke manages and what they were.
    pub entries: Vec<BackupEntry>,
    /// Keys that did not exist before and were created by Arke.
    pub created_keys: Vec<String>,
}

/// What [`apply`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// Values written.
    pub written: usize,
    /// Of those, commands that pointed to another (moved or deleted) Arke exe.
    pub repaired: usize,
    /// Win+E values put back because Win+E no longer opens Arke.
    pub dropped: usize,
    /// Values of an older Tetra's registration put back while migrating to Tetra's own verb.
    pub migrated: usize,
}

/// What [`restore`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Restored {
    /// Values put back or removed.
    pub values: usize,
    /// Values left alone because somebody else changed them after Tetra.
    pub left_alone: usize,
    /// Verbs of [`HOME_CLSIDS`] that kept Windows' own command, as somebody else's value keeps
    /// their key ([`keep_home_verbs`]).
    pub kept: usize,
    /// There was a backup (otherwise Tetra's own values were removed without one).
    pub had_backup: bool,
}

/// Registers Tetra (at `exe`) as the folder handler. Safe to call again: only what differs is
/// written, which also repairs a moved exe.
///
/// # Errors
/// A registry or backup call failed. The backup is saved before the first write, so [`restore`]
/// can always undo a partial run.
pub fn apply(reg: &dyn Registry, store: &dyn BackupStore, exe: &Path) -> Result<Applied, Error> {
    apply_scoped(reg, store, exe, true)
}

/// [`apply`], with Win+E (and File Explorer started from the taskbar or Start, which runs the
/// same verb) opening Tetra only when `win_e` is set. Without it, Win+E values Tetra wrote
/// earlier are put back as they were, so File Explorer started on purpose is File Explorer
/// again. An older Tetra's registration is migrated first either way ([`migrate_legacy`]).
///
/// # Errors
/// As [`apply`].
pub fn apply_scoped(
    reg: &dyn Registry,
    store: &dyn BackupStore,
    exe: &Path,
    win_e: bool,
) -> Result<Applied, Error> {
    let migrated = migrate_legacy(reg, store, exe)?;
    let mut applied = apply_specs(reg, store, &specs(exe, win_e))?;
    applied.migrated = migrated;
    if !win_e {
        applied.dropped = drop_win_e(reg, store)?;
    }
    Ok(applied)
}

/// Undoes an older Tetra's per-user registration (the `Folder` verbs and the COM class,
/// [`legacy_specs`]) so [`apply_scoped`] can register Tetra's own verb instead. Values the
/// backup records are put back exactly as they were before that registration; values with no
/// backup entry are removed only when they are recognisably Tetra's (a Tetra command, a
/// `DelegateExecute` naming Tetra's class, the class itself), so another program's handler —
/// including its empty `DelegateExecute` — is left alone. The backup keeps only the entries
/// that are still Tetra's to undo. Returns how many values changed.
///
/// # Errors
/// A registry or backup call failed; the backup is left as it was, so it can be retried.
fn migrate_legacy(reg: &dyn Registry, store: &dyn BackupStore, exe: &Path) -> Result<usize, Error> {
    let loaded = store.load()?;
    let had_backup = loaded.is_some();
    let mut backup = loaded.unwrap_or_default();
    let (mut legacy, rest): (Vec<BackupEntry>, Vec<BackupEntry>) =
        backup.entries.drain(..).partition(is_legacy);
    in_put_back_order(&mut legacy);
    let mut changed = 0;
    for entry in &legacy {
        check_allowed(&entry.key)?;
        if put_back(reg, entry)? == PutBack::Changed {
            changed += 1;
        }
    }
    changed += remove_legacy_ours(reg, exe)?;
    // Keys the old registration created, and its keys left empty, go; the rest stay recorded.
    let (legacy_keys, keep_keys): (Vec<String>, Vec<String>) = backup
        .created_keys
        .drain(..)
        .partition(|key| is_legacy_key(key));
    // Only when there was something to migrate: this runs at every start, and a clean
    // registration should not touch the old keys or rewrite the backup at all.
    let recorded = !legacy.is_empty() || !legacy_keys.is_empty();
    if recorded || changed > 0 {
        let mut keys = legacy_keys;
        keys.extend(legacy.iter().flat_map(|e| managed_chain(&e.key)));
        keys.extend(
            legacy_specs(exe)
                .iter()
                .flat_map(|spec| managed_chain(&spec.key)),
        );
        delete_empty(reg, keys)?;
    }
    if had_backup && recorded {
        backup.entries = rest;
        backup.created_keys = keep_keys;
        store.save(&backup)?;
    }
    Ok(changed)
}

/// Whether a created key belongs to the old registration: `open`, `explore`, or the per-user
/// COM class. The `Folder` key itself is also where [`NEW_WINDOW_VERB`] lives, so it stays
/// recorded with the current registration and is not deleted as legacy.
fn is_legacy_key(key: &str) -> bool {
    let class = classes_key(&format!(r"CLSID\{ARKE_CLSID}"));
    key_under(key, &class) || legacy_folder_key(key)
}

/// Removes the old registration's values that are recognisably Tetra's and have no backup
/// entry to put back (a lost backup, a partial registration): each `Folder` verb's command
/// when it starts a Tetra exe, its `DelegateExecute` when it is empty next to such a command
/// or names Tetra's class, and the per-user COM class when it starts a Tetra exe. Commands
/// first, the class last. Returns how many values were removed.
fn remove_legacy_ours(reg: &dyn Registry, exe: &Path) -> Result<usize, Error> {
    let mut removed = 0;
    let mut delegates = Vec::new();
    for verb in LEGACY_FOLDER_VERBS {
        let key = classes_key(&format!(r"Folder\shell\{verb}\command"));
        let command = reg.read(&key, "")?;
        let ours = command
            .as_ref()
            .is_some_and(|v| Pattern::Command(r#" "%1""#.into()).matches(v));
        if ours {
            reg.delete_value(&key, "")?;
            removed += 1;
        }
        let delegate = reg.read(&key, "DelegateExecute")?.and_then(|v| v.as_sz());
        let delegate_ours = delegate
            .as_deref()
            .is_some_and(|text| text.eq_ignore_ascii_case(ARKE_CLSID) || (ours && text.is_empty()));
        if delegate_ours {
            delegates.push(key);
        }
    }
    for key in delegates {
        reg.delete_value(&key, "DelegateExecute")?;
        removed += 1;
    }
    let class = com_class_spec(exe);
    if reg
        .read(&class.key, "")?
        .as_ref()
        .is_some_and(|v| class.pattern.matches(v))
    {
        reg.delete_value(&class.key, "")?;
        removed += 1;
    }
    Ok(removed)
}

/// Saves what is there before each of `specs` to the backup (before the first write), then writes
/// whatever differs.
fn apply_specs(
    reg: &dyn Registry,
    store: &dyn BackupStore,
    specs: &[Spec],
) -> Result<Applied, Error> {
    for spec in specs {
        check_allowed(&spec.key)?;
    }
    let mut backup = store.load()?.unwrap_or_else(|| Backup {
        version: 1,
        ..Backup::default()
    });
    let mut dirty = false;
    for spec in specs {
        let current = reg.read(&spec.key, spec.value)?;
        // Windows' own value that already says the same, and that this registration has not
        // recorded: not Tetra's to remove later. One Tetra wrote stays recorded, so turning the
        // setting off still puts back whatever was there (including nothing).
        if spec.stock
            && current.as_ref() == Some(&spec.data())
            && !backup
                .entries
                .iter()
                .any(|e| e.key == spec.key && e.value == spec.value)
        {
            continue;
        }
        // What to put back later: whatever is there that Tetra didn't write. A `shell`
        // default naming Tetra is only Tetra's when the verb's command is: another
        // program's verb of the same name keeps its default to put back.
        let foreign_default = VERB_CLASSES.iter().any(|class| {
            spec.key.eq_ignore_ascii_case(&shell_key(class))
                && current
                    .as_ref()
                    .and_then(RegValue::as_sz)
                    .is_some_and(|text| text == VERB)
                && !command_is_ours(reg, &verb_command_key(class))
        });
        let foreign = current.filter(|v| foreign_default || !spec.pattern.matches(v));
        let known = backup
            .entries
            .iter_mut()
            .find(|e| e.key == spec.key && e.value == spec.value);
        if let Some(entry) = known {
            if foreign.is_some() && entry.prior != foreign {
                // Changed by someone else since: that is the original now.
                entry.prior = foreign;
                dirty = true;
            }
            if entry.ours != spec.pattern {
                entry.ours = spec.pattern.clone();
                dirty = true;
            }
        } else {
            backup.entries.push(BackupEntry {
                key: spec.key.clone(),
                value: spec.value.to_owned(),
                ours: spec.pattern.clone(),
                prior: foreign,
            });
            dirty = true;
        }
        for key in chain(&spec.key) {
            if !backup.created_keys.contains(&key) && !reg.key_exists(&key)? {
                backup.created_keys.push(key);
                dirty = true;
            }
        }
    }
    if dirty {
        store.save(&backup)?;
    }
    let mut applied = Applied::default();
    for spec in specs {
        let desired = spec.data();
        let current = reg.read(&spec.key, spec.value)?;
        if current.as_ref() == Some(&desired) {
            continue;
        }
        // Another Arke's command (the exe moved): repaired rather than taken over.
        if matches!(spec.pattern, Pattern::Command(_))
            && current.as_ref().is_some_and(|v| spec.pattern.matches(v))
        {
            applied.repaired += 1;
        }
        reg.write(&spec.key, spec.value, &desired)?;
        applied.written += 1;
    }
    Ok(applied)
}

/// Puts back the Win+E values Arke wrote and forgets them in the backup; the folder verbs stay.
fn drop_win_e(reg: &dyn Registry, store: &dyn BackupStore) -> Result<usize, Error> {
    let Some(mut backup) = store.load()? else {
        return Ok(0);
    };
    let class = classes_key(&format!(r"CLSID\{WIN_E_CLSID}"));
    let under = |key: &str| {
        key.get(..class.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(&class))
    };
    let (mut win_e, rest): (Vec<BackupEntry>, Vec<BackupEntry>) =
        backup.entries.drain(..).partition(|e| under(&e.key));
    in_put_back_order(&mut win_e);
    if win_e.is_empty() {
        backup.entries = rest;
        return Ok(0);
    }
    let mut done = 0;
    for entry in &win_e {
        check_allowed(&entry.key)?;
        if put_back(reg, entry)? == PutBack::Changed {
            done += 1;
        }
    }
    let (mut drop_keys, keep_keys): (Vec<String>, Vec<String>) =
        backup.created_keys.drain(..).partition(|k| under(k));
    drop_keys.extend(win_e.iter().flat_map(|e| managed_chain(&e.key)));
    delete_empty(reg, drop_keys)?;
    backup.entries = rest;
    backup.created_keys = keep_keys;
    store.save(&backup)?;
    Ok(done)
}

/// What [`put_back`] did with one value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PutBack {
    /// Written back or removed.
    Changed,
    /// Already as it was.
    Same,
    /// Somebody else changed it after Arke: left alone.
    LeftAlone,
}

/// Puts one value back as it was before Arke, unless somebody else changed it since.
fn put_back(reg: &dyn Registry, entry: &BackupEntry) -> Result<PutBack, Error> {
    let current = reg.read(&entry.key, &entry.value)?;
    // An empty `DelegateExecute` on its own is not recognisably Tetra's: another handler
    // may have set it deliberately since. It only counts as ours when the backup recorded
    // a value Tetra overwrote there, which is then put back; with nothing recorded it is
    // left alone rather than deleted.
    let empty_delegate = matches!(entry.ours, Pattern::Delegate)
        && current.as_ref().and_then(RegValue::as_sz).as_deref() == Some("");
    if empty_delegate && entry.prior.is_none() {
        return Ok(PutBack::LeftAlone);
    }
    if !current.as_ref().is_none_or(|v| entry.ours.matches(v)) {
        return Ok(PutBack::LeftAlone);
    }
    // A backup from an older build may hold another Tetra's command as the value before
    // Tetra: that is Tetra's too, so it goes away instead of coming back. A `shell` default
    // or verb label naming Tetra is the exception: another program's verb of the same name
    // had it there first, and it goes back.
    let verb_name = VERB_CLASSES.iter().any(|class| {
        entry.key.eq_ignore_ascii_case(&shell_key(class))
            || entry.key.eq_ignore_ascii_case(&verb_key(class))
    });
    let prior = entry
        .prior
        .as_ref()
        .filter(|p| verb_name || !entry.ours.matches(p));
    match (prior, current) {
        (Some(prior), current) if current.as_ref() != Some(prior) => {
            reg.write(&entry.key, &entry.value, prior)?;
            Ok(PutBack::Changed)
        }
        (None, Some(_)) => {
            reg.delete_value(&entry.key, &entry.value)?;
            Ok(PutBack::Changed)
        }
        _ => Ok(PutBack::Same),
    }
}

/// Puts everything back as it was before [`apply`] and removes the backup. Values somebody
/// else changed after Tetra are left alone. Without a backup, only Tetra's own values are
/// removed — Tetra's verb and the default naming it, [`NEW_WINDOW_VERB`] when its command is
/// Tetra's, Win+E, and an older Tetra's registration ([`remove_legacy_ours`]) — and the previous
/// default verb, if there was one, is not known, so the shell falls back to its own. Stock
/// values on [`HOME_CLSIDS`] are removed only when the backup says Tetra wrote them: one that
/// already matched is not Tetra's.
///
/// # Errors
/// A registry or backup call failed; the backup is kept so it can be retried.
pub fn restore(reg: &dyn Registry, store: &dyn BackupStore) -> Result<Restored, Error> {
    let mut done = Restored::default();
    let backup = store.load()?;
    done.had_backup = backup.is_some();
    let (mut entries, created) = if let Some(b) = backup {
        (b.entries, b.created_keys)
    } else {
        // No record of the originals: assume there were none. The `shell` default and the
        // verb's label only go when the verb's command is Tetra's, so a foreign verb that
        // happens to be named Tetra keeps both.
        let exe = Path::new("tetra.exe");
        let mut entries: Vec<BackupEntry> = Vec::new();
        for class in VERB_CLASSES {
            let verb = verb_specs(exe, class);
            if command_is_ours(reg, &verb_command_key(class)) {
                entries.extend(verb.into_iter().map(|s| BackupEntry {
                    key: s.key,
                    value: s.value.to_owned(),
                    ours: s.pattern,
                    prior: None,
                }));
            }
        }
        // "Open in new window" only when its command is Tetra's, delegate included. A foreign
        // command keeps its own empty `DelegateExecute`.
        if command_is_ours(reg, &new_window_command_key()) {
            entries.extend(opennewwindow_specs(exe).into_iter().map(|s| BackupEntry {
                key: s.key,
                value: s.value.to_owned(),
                ours: s.pattern,
                prior: None,
            }));
        }
        entries.extend(win_e_specs(exe).into_iter().map(|s| BackupEntry {
            key: s.key,
            value: s.value.to_owned(),
            ours: s.pattern,
            prior: None,
        }));
        let created = entries.iter().flat_map(|e| chain(&e.key)).collect();
        (entries, created)
    };
    in_put_back_order(&mut entries);
    for entry in &entries {
        check_allowed(&entry.key)?;
        match put_back(reg, entry)? {
            PutBack::Changed => done.values += 1,
            PutBack::LeftAlone => done.left_alone += 1,
            PutBack::Same => {}
        }
    }
    if !done.had_backup {
        done.values += remove_legacy_ours(reg, Path::new("tetra.exe"))?;
    }
    let mut keys: Vec<String> = created;
    keys.extend(entries.iter().flat_map(|e| managed_chain(&e.key)));
    if !done.had_backup {
        keys.extend(
            legacy_specs(Path::new("tetra.exe"))
                .iter()
                .flat_map(|spec| managed_chain(&spec.key)),
        );
    }
    delete_empty(reg, keys)?;
    done.kept = keep_home_verbs(reg)?;
    store.remove()?;
    Ok(done)
}

/// Gives the verbs of [`HOME_CLSIDS`] that are still there, but have nothing to run, what Windows
/// has under `Folder` ([`home_specs`]); returns how many.
///
/// A program that hides menu entries writes a value of its own (`ProgrammaticAccessOnly`) in the
/// verb's key, which so outlives Tetra's values. Windows has no such verb there itself, so
/// without a command Win+E and the taskbar's icon opened an error instead of File Explorer (on
/// Windows 10; Windows 11 opens it all the same). The value stays, whoever wrote it, and so does
/// a verb that runs something. The same left under `Folder` or the Win+E class does no harm:
/// Windows' own command shows through it.
fn keep_home_verbs(reg: &dyn Registry) -> Result<usize, Error> {
    let says = |key: &str, value: &str| -> Result<bool, Error> {
        let value = reg.read(key, value)?;
        Ok(value.is_some_and(|v| v.as_sz().is_none_or(|text| !text.is_empty())))
    };
    let mut kept = 0;
    for clsid in HOME_CLSIDS {
        let verb = classes_key(&format!(r"CLSID\{clsid}\shell\{NEW_WINDOW_VERB}"));
        if !reg.key_exists(&verb)?
            || says(&format!(r"{verb}\command"), "")?
            || says(&format!(r"{verb}\command"), "DelegateExecute")?
            || says(&format!(r"{verb}\DropTarget"), "CLSID")?
            || says(&verb, "ExplorerCommandHandler")?
        {
            continue;
        }
        for spec in home_specs(clsid) {
            check_allowed(&spec.key)?;
            // An empty `DelegateExecute` is as good as none here.
            if reg.read(&spec.key, spec.value)?.is_none() || spec.value == "DelegateExecute" {
                reg.write(&spec.key, spec.value, &spec.data())?;
            }
        }
        kept += 1;
    }
    Ok(kept)
}

/// Whether the command at `key` starts a Tetra exe (any copy).
fn command_is_ours(reg: &dyn Registry, key: &str) -> bool {
    reg.read(key, "")
        .ok()
        .flatten()
        .and_then(|v| v.as_sz())
        .and_then(|text| registered_exe(&text))
        .is_some_and(|exe| is_arke_exe(&exe_file_name(&exe)))
}

/// Whether a registration Tetra wrote is still there, new or old: Tetra's verb on a class,
/// [`NEW_WINDOW_VERB`], Win+E, or an older Tetra's `Folder` verbs or per-user COM class. Lets
/// turning the setting off clean up even when the backup file is gone.
pub fn leftover(reg: &dyn Registry) -> bool {
    let verb = VERB_CLASSES
        .iter()
        .any(|class| command_is_ours(reg, &verb_command_key(class)));
    let new_window = command_is_ours(reg, &new_window_command_key());
    let win_e = command_is_ours(
        reg,
        &classes_key(&format!(r"CLSID\{WIN_E_CLSID}\shell\opennewwindow\command")),
    );
    let legacy_folder = LEGACY_FOLDER_VERBS.iter().any(|verb| {
        let key = classes_key(&format!(r"Folder\shell\{verb}\command"));
        command_is_ours(reg, &key)
            || reg
                .read(&key, "DelegateExecute")
                .ok()
                .flatten()
                .and_then(|v| v.as_sz())
                .is_some_and(|id| id.eq_ignore_ascii_case(ARKE_CLSID))
    });
    let legacy_class = reg
        .read(&com_class_key(), "")
        .ok()
        .flatten()
        .is_some_and(|v| com_class_spec(Path::new("tetra.exe")).pattern.matches(&v));
    verb || new_window || win_e || legacy_folder || legacy_class
}

/// The keys of a value Arke manages that may go once empty: from the value's key up to, but not
/// including, `Folder` or the class id's parent `CLSID`. Needed because an empty key under
/// `HKCU\Software\Classes` hides the one Windows ships (an empty Win+E `command` key leaves
/// Win+E doing nothing), and a backup from an older build may not list the keys Arke created.
fn managed_chain(key: &str) -> Vec<String> {
    chain(key)
        .into_iter()
        .filter(|k| k.matches('\\').count() > CLASSES.matches('\\').count() + 1)
        .filter(|k| !k.eq_ignore_ascii_case(&classes_key("CLSID")))
        .collect()
}

/// Deletes each key that holds nothing, deepest first; a key that still holds anything stays.
fn delete_empty(reg: &dyn Registry, mut keys: Vec<String>) -> Result<(), Error> {
    keys.sort_by_key(|k| std::cmp::Reverse(k.matches('\\').count()));
    keys.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    for key in &keys {
        check_allowed(key)?;
        reg.delete_key_if_empty(key)?;
    }
    Ok(())
}

/// Whether Tetra's verb, [`NEW_WINDOW_VERB`], an older Tetra's folder verbs, or Win+E is
/// registered to start `exe`. Removing one copy of Tetra hands folders back only when they are
/// this copy's: another copy keeps what it registered.
pub fn handled_by(reg: &dyn Registry, exe: &Path) -> bool {
    command_exes(reg).any(|path| same_exe(&path, exe))
}

/// The exes Tetra's verb, [`NEW_WINDOW_VERB`], an older Tetra's folder verbs, and Win+E start,
/// where Tetra wrote them.
fn command_exes(reg: &dyn Registry) -> impl Iterator<Item = PathBuf> + '_ {
    VERB_CLASSES
        .iter()
        .map(|class| verb_command_key(class))
        .chain(std::iter::once(new_window_command_key()))
        .chain(
            LEGACY_FOLDER_VERBS
                .iter()
                .map(|verb| classes_key(&format!(r"Folder\shell\{verb}\command"))),
        )
        .chain(std::iter::once(classes_key(&format!(
            r"CLSID\{WIN_E_CLSID}\shell\opennewwindow\command"
        ))))
        .filter_map(|key| reg.read(&key, "").ok().flatten().and_then(|v| v.as_sz()))
        .filter_map(|command| registered_exe(&command))
}

/// What a copy of Tetra that never registers (a portable one) finds of a registration another run
/// left, which nothing would ever undo: a Tetra exe named by Tetra's verb, [`NEW_WINDOW_VERB`],
/// Win+E, an older Tetra's `Folder` `open` or `explore`, or the legacy per-user COM class, that
/// is gone (moved or deleted: then no folder opens at all) or that is `exe` itself (registered
/// before it became portable, and it doesn't answer as the folder handler now). Another copy of
/// Tetra that is still there keeps its registration, and another program's values — an installed
/// Arke included — are never Tetra's. `exists` is asked about each exe named. Only reads.
///
/// Named [`leftover_exe`] so it doesn't clash with [`leftover`], which only says whether any
/// Tetra registration is still there.
#[must_use]
pub fn leftover_exe(
    reg: &dyn Registry,
    exe: &Path,
    exists: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let server = reg
        .read(&com_class_key(), "")
        .ok()
        .flatten()
        .and_then(|value| value.as_sz())
        .and_then(|text| command_exe(&text, ""));
    command_exes(reg)
        .chain(server)
        .find(|path| is_arke_exe(&exe_file_name(path)) && (same_exe(path, exe) || !exists(path)))
}

/// The same exe: the same path without case, or the same file through a link. Scoop registers
/// `apps\arke\current\arke.exe` (a junction) but runs a manifest's uninstall script from the
/// version folder (`apps\arke\0.8.0\arke.exe`), so "Remove Arke" didn't see the registration as
/// its own and left folders pointing at the deleted exe.
fn same_exe(a: &Path, b: &Path) -> bool {
    let text = |p: &Path| p.as_os_str().to_string_lossy().to_lowercase();
    text(a) == text(b)
        || matches!(
            (std::fs::canonicalize(a), std::fs::canonicalize(b)),
            (Ok(a), Ok(b)) if text(&a) == text(&b)
        )
}

/// Who handles folders, drives and Win+E, one line each, for problem reports: each class's
/// default verb and who Tetra's verb there starts, [`NEW_WINDOW_VERB`], Win+E, and whether an
/// older Tetra's per-user COM class is still registered. Only reads. Gives exe file names,
/// never paths.
pub fn describe(reg: &dyn Registry, exe: &Path) -> Vec<String> {
    let read = |key: &str, value: &str| reg.read(key, value).ok().flatten().and_then(|v| v.as_sz());
    let who = |command: Option<String>| match (
        command.as_deref(),
        command.as_deref().and_then(registered_exe),
    ) {
        (None, _) => "not set".to_string(),
        (_, Some(path)) if path == exe => "this Tetra".to_string(),
        (_, Some(path)) => format!("another exe ({})", exe_file_name(&path)),
        (Some(_), None) => "another program".to_string(),
    };
    let mut lines: Vec<String> = VERB_CLASSES
        .iter()
        .map(|class| {
            let default = read(&shell_key(class), "");
            let default = default.as_deref().unwrap_or("not set (File Explorer)");
            format!(
                "- {class}: default verb {default}, Tetra verb {}",
                who(read(&verb_command_key(class), ""))
            )
        })
        .collect();
    lines.push(format!(
        "- Folder {NEW_WINDOW_VERB}: {}",
        who(read(&new_window_command_key(), ""))
    ));
    lines.push(format!(
        "- Win+E: {}",
        who(read(
            &classes_key(&format!(r"CLSID\{WIN_E_CLSID}\shell\opennewwindow\command")),
            ""
        ))
    ));
    let server = read(&com_class_key(), "");
    let who = match server.as_deref().and_then(|text| command_exe(text, "")) {
        None if server.is_none() => "not registered".to_string(),
        None => "another program".to_string(),
        Some(path) if path == exe => "this Tetra".to_string(),
        Some(path) => format!("another exe ({})", exe_file_name(&path)),
    };
    lines.push(format!("- per-user COM class (legacy): {who}"));
    lines
}

/// A [`Registry`] in memory, for tests.
#[derive(Default)]
pub struct MemoryRegistry {
    /// Key (lower case) to its values (names lower case).
    state: Mutex<BTreeMap<String, BTreeMap<String, RegValue>>>,
    /// Number of `write` calls.
    writes: Mutex<usize>,
}

impl MemoryRegistry {
    /// Number of writes so far.
    #[must_use]
    pub fn writes(&self) -> usize {
        *self.writes.lock()
    }

    /// Sets a string value directly (test setup; creates parent keys).
    pub fn put(&self, key: &str, value: &str, text: &str) {
        self.insert(key, value, RegValue::sz(text));
    }

    /// Sets a raw value directly (test setup; creates parent keys).
    pub fn put_raw(&self, key: &str, value: &str, data: RegValue) {
        self.insert(key, value, data);
    }

    /// Creates an empty key and its parents.
    pub fn make_key(&self, key: &str) {
        let mut state = self.state.lock();
        for k in chain(key) {
            state.entry(k.to_lowercase()).or_default();
        }
    }

    /// The text of a string value.
    #[must_use]
    pub fn text(&self, key: &str, value: &str) -> Option<String> {
        self.read(key, value).ok().flatten().and_then(|v| v.as_sz())
    }

    /// Every key and value as `(key, name, text)`, sorted, for comparing whole states. A key shows
    /// up as `(key, "<key>", "")`.
    #[must_use]
    pub fn snapshot(&self) -> Vec<(String, String, String)> {
        let state = self.state.lock();
        let mut out = Vec::new();
        for (key, values) in state.iter() {
            out.push((key.clone(), "<key>".into(), String::new()));
            for (name, v) in values {
                out.push((
                    key.clone(),
                    name.clone(),
                    v.as_sz().unwrap_or_else(|| format!("{:?}", v.data)),
                ));
            }
        }
        drop(state);
        out
    }

    fn insert(&self, key: &str, value: &str, data: RegValue) {
        let mut state = self.state.lock();
        for k in chain(key) {
            state.entry(k.to_lowercase()).or_default();
        }
        state
            .entry(key.to_lowercase())
            .or_default()
            .insert(value.to_lowercase(), data);
    }
}

impl Registry for MemoryRegistry {
    fn read(&self, key: &str, value: &str) -> Result<Option<RegValue>, Error> {
        Ok(self
            .state
            .lock()
            .get(&key.to_lowercase())
            .and_then(|v| v.get(&value.to_lowercase()))
            .cloned())
    }

    fn key_exists(&self, key: &str) -> Result<bool, Error> {
        Ok(self.state.lock().contains_key(&key.to_lowercase()))
    }

    fn write(&self, key: &str, value: &str, data: &RegValue) -> Result<(), Error> {
        *self.writes.lock() += 1;
        self.insert(key, value, data.clone());
        Ok(())
    }

    fn delete_value(&self, key: &str, value: &str) -> Result<(), Error> {
        if let Some(values) = self.state.lock().get_mut(&key.to_lowercase()) {
            values.remove(&value.to_lowercase());
        }
        Ok(())
    }

    fn delete_key_if_empty(&self, key: &str) -> Result<bool, Error> {
        let mut state = self.state.lock();
        let lower = key.to_lowercase();
        let Some(values) = state.get(&lower) else {
            return Ok(true);
        };
        let child = format!("{lower}\\");
        if !values.is_empty() || state.keys().any(|k| k.starts_with(&child)) {
            return Ok(false);
        }
        state.remove(&lower);
        drop(state);
        Ok(true)
    }
}

/// A [`BackupStore`] in memory, for tests.
#[derive(Default)]
pub struct MemoryBackup(pub Mutex<Option<Backup>>);

impl BackupStore for MemoryBackup {
    fn load(&self) -> Result<Option<Backup>, Error> {
        Ok(self.0.lock().clone())
    }

    fn save(&self, backup: &Backup) -> Result<(), Error> {
        *self.0.lock() = Some(backup.clone());
        Ok(())
    }

    fn remove(&self) -> Result<(), Error> {
        *self.0.lock() = None;
        Ok(())
    }
}

/// The backup as a JSON file.
pub struct FileBackup(pub PathBuf);

impl BackupStore for FileBackup {
    fn load(&self) -> Result<Option<Backup>, Error> {
        let bytes = match std::fs::read(&self.0) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(Error::Backup(err.to_string())),
        };
        match serde_json::from_slice::<Backup>(&bytes) {
            Ok(backup) => Ok(Some(backup)),
            Err(err) => {
                // The originals are unknown. Keep the file where it is: apply and restore refuse
                // on this error, so neither can overwrite it or the values it describes.
                let message = format!("{}: {err}", self.0.display());
                log::warn!("unreadable folder handler backup left in place: {message}");
                Err(Error::Backup(message))
            }
        }
    }

    fn save(&self, backup: &Backup) -> Result<(), Error> {
        let io = |e: std::io::Error| Error::Backup(e.to_string());
        if let Some(dir) = self.0.parent() {
            std::fs::create_dir_all(dir).map_err(io)?;
        }
        let json = serde_json::to_vec_pretty(backup).map_err(|e| Error::Backup(e.to_string()))?;
        let tmp = self.0.with_extension("json.tmp");
        crate::fs::replace_file(&self.0, &tmp, json).map_err(io)
    }

    fn remove(&self) -> Result<(), Error> {
        match std::fs::remove_file(&self.0) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
                Err(Error::Backup(err.to_string()))
            }
            _ => Ok(()),
        }
    }
}

// Registry keys, `C:\` commands and junctions: only Windows has what these tests describe.
#[cfg(all(test, windows))]
mod tests {
    use super::*;

    const EXE: &str = r"C:\Apps\Tetra\tetra.exe";
    const DIR_SHELL: &str = r"Software\Classes\Directory\shell";
    const DIR_VERB: &str = r"Software\Classes\Directory\shell\Tetra";
    const DIR_CMD: &str = r"Software\Classes\Directory\shell\Tetra\command";
    const DRIVE_SHELL: &str = r"Software\Classes\Drive\shell";
    const DRIVE_CMD: &str = r"Software\Classes\Drive\shell\Tetra\command";
    const WIN_E_CMD: &str = r"Software\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command";
    // The old registration, for migration tests.
    const OPEN_CMD: &str = r"Software\Classes\Folder\shell\open\command";
    const EXPLORE_CMD: &str = r"Software\Classes\Folder\shell\explore\command";
    const NEW_WINDOW_CMD: &str = r"Software\Classes\Folder\shell\opennewwindow\command";
    const THIS_PC: &str =
        r"Software\Classes\CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\shell\opennewwindow";
    const HOME: &str =
        r"Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}\shell\opennewwindow";
    const STOCK_DELEGATE: &str = "{11dbb47c-a525-400b-9e80-a54615a090c0}";
    const COM_SERVER: &str =
        r"Software\Classes\CLSID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}\LocalServer32";

    fn exe() -> &'static Path {
        Path::new(EXE)
    }

    /// The installer hands folders back without the program, so it has its own list: every verb
    /// and place written here is in it.
    #[test]
    fn the_installer_hands_back_every_verb() {
        let script = include_str!("../../../installer/tetra.iss");
        let (_, hands_back) = script.split_once("procedure HandFoldersBack;").unwrap();
        let (hands_back, _) = hands_back.split_once("\nend;").unwrap();
        for verb in LEGACY_FOLDER_VERBS.iter().copied().chain([NEW_WINDOW_VERB]) {
            let key = format!(r"'Software\Classes\Folder\shell\{verb}'");
            assert!(hands_back.contains(&key), "{verb}");
        }
        for clsid in HOME_CLSIDS {
            let call = format!("HandBackHome('{clsid}');");
            assert!(hands_back.contains(&call), "{clsid}");
        }
        assert!(hands_back.contains(WIN_E_CLSID));
        assert!(script.contains(STOCK_CLSID), "what HandBackHome looks for");
    }

    fn cmd(exe: &str) -> String {
        format!(r#""{exe}" "%1""#)
    }

    fn drive_cmd(exe: &str) -> String {
        format!(r#""{exe}" "%1\\""#)
    }

    /// What an older Tetra registered, with its backup: the `Folder` verbs (in COM mode) and
    /// the per-user COM class, over whatever was there before.
    fn apply_legacy(reg: &MemoryRegistry, backup: &MemoryBackup, exe: &Path) {
        apply_specs(reg, backup, &legacy_specs(exe)).unwrap();
        reg.put(OPEN_CMD, "DelegateExecute", ARKE_CLSID);
        reg.put(EXPLORE_CMD, "DelegateExecute", ARKE_CLSID);
        // The backup the old build saved names the delegate pattern, as this one does.
        let mut saved = backup.load().unwrap().unwrap();
        for entry in &mut saved.entries {
            if entry.value == "DelegateExecute" {
                entry.ours = Pattern::Delegate;
            }
        }
        backup.save(&saved).unwrap();
    }

    #[test]
    fn writes_tetras_own_verb_and_nothing_else() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        let applied = apply(&reg, &backup, exe()).unwrap();
        assert_eq!(
            applied,
            Applied {
                written: 22,
                repaired: 0,
                dropped: 0,
                migrated: 0
            }
        );
        assert_eq!(reg.text(DIR_SHELL, "").as_deref(), Some("Tetra"));
        assert_eq!(reg.text(DIR_VERB, "").as_deref(), Some("Tetra"));
        assert_eq!(reg.text(DIR_CMD, "").unwrap(), cmd(EXE));
        assert_eq!(reg.text(DRIVE_SHELL, "").as_deref(), Some("Tetra"));
        // A drive's %1 is C:\ — the doubled backslash keeps the closing quote a quote.
        assert_eq!(reg.text(DRIVE_CMD, "").unwrap(), drive_cmd(EXE));
        // "Open in new window" asks for a window of its own; the command runs, no COM class.
        assert_eq!(
            reg.text(NEW_WINDOW_CMD, "").as_deref(),
            Some(r#""C:\Apps\Tetra\tetra.exe" --new-window "%1""#)
        );
        assert_eq!(
            reg.text(NEW_WINDOW_CMD, "DelegateExecute").as_deref(),
            Some("")
        );
        // The places Win+E opens keep Windows' own handler, flag included.
        for verb in [THIS_PC, HOME] {
            assert_eq!(
                reg.read(verb, "LaunchExplorerFlags").unwrap(),
                Some(RegValue::dword(1)),
                "{verb}"
            );
            assert_eq!(reg.text(verb, "OnlyInBrowserWindow").as_deref(), Some(""));
            assert_eq!(
                reg.text(verb, "MultiSelectModel").as_deref(),
                Some("Document")
            );
            let command = format!(r"{verb}\command");
            assert_eq!(
                reg.text(&command, "DelegateExecute").as_deref(),
                Some(STOCK_DELEGATE)
            );
            assert_eq!(reg.read(&command, "").unwrap(), None);
        }
        assert_eq!(
            reg.text(WIN_E_CMD, "").as_deref(),
            Some(r#""C:\Apps\Tetra\tetra.exe" --home"#)
        );
        assert_eq!(
            reg.read(OPEN_CMD, "").unwrap(),
            None,
            "open stays untouched"
        );
        assert_eq!(
            reg.read(EXPLORE_CMD, "").unwrap(),
            None,
            "explore stays untouched"
        );
        for (key, name, _) in reg.snapshot() {
            let open = key.contains(r"\folder\shell\open\") || key.ends_with(r"\folder\shell\open");
            let explore = key.contains(r"\folder\shell\explore");
            assert!(!open && !explore, "open and explore stay untouched: {key}");
            if name == "delegateexecute" {
                let stock_home = key.contains("679f85cb")
                    || key.contains("f874310e")
                    || key.contains("20d04fe0");
                assert!(
                    key.contains("52205fd8")
                        || key.contains(r"\folder\shell\opennewwindow\")
                        || stock_home,
                    "no DelegateExecute outside Win+E, opennewwindow and the home places: {key}"
                );
            }
            assert!(!key.contains("b7e4a1c2"), "no per-user COM class: {key}");
        }
    }

    /// A stock value that already says what Tetra would write is not recorded and stays when the
    /// setting goes off. One Tetra wrote is removed, and a different value is put back.
    #[test]
    fn a_preexisting_stock_opennewwindow_value_is_not_removed_on_restore() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        reg.put_raw(THIS_PC, "LaunchExplorerFlags", RegValue::dword(1));
        reg.put(HOME, "MultiSelectModel", "Player");
        let before = reg.snapshot();
        let applied = apply_scoped(&reg, &backup, exe(), false).unwrap();
        // 12 home values, 6 of Tetra's verb, 2 of opennewwindow — minus the flag already there.
        assert_eq!(applied.written, 19);
        assert_eq!(
            reg.text(NEW_WINDOW_CMD, "").as_deref(),
            Some(r#""C:\Apps\Tetra\tetra.exe" --new-window "%1""#)
        );
        assert_eq!(
            reg.read(THIS_PC, "LaunchExplorerFlags").unwrap(),
            Some(RegValue::dword(1))
        );
        assert_eq!(
            reg.text(HOME, "MultiSelectModel").as_deref(),
            Some("Document")
        );
        let saved = backup.load().unwrap().unwrap();
        assert!(
            !saved.entries.iter().any(|e| {
                e.key.eq_ignore_ascii_case(THIS_PC)
                    && e.value.eq_ignore_ascii_case("LaunchExplorerFlags")
            }),
            "the identical stock value is not Tetra's: {saved:?}"
        );
        let done = restore(&reg, &backup).unwrap();
        // The flag stays and Player comes back. Each verb key still holds a value that was
        // there before Tetra, so it would be left with nothing to run: both keep Windows' own
        // command instead (`keep_home_verbs`, #2539), which is the only addition.
        assert_eq!(done.kept, 2);
        assert_eq!(
            reg.read(THIS_PC, "LaunchExplorerFlags").unwrap(),
            Some(RegValue::dword(1)),
            "the flag stays"
        );
        assert_eq!(
            reg.text(HOME, "MultiSelectModel").as_deref(),
            Some("Player"),
            "Player comes back"
        );
        for verb in [THIS_PC, HOME] {
            let command = format!(r"{verb}\command");
            assert_eq!(
                reg.text(&command, "DelegateExecute").as_deref(),
                Some(STOCK_DELEGATE),
                "{verb} keeps Windows' own command"
            );
        }
        let after = reg.snapshot();
        assert!(
            before.iter().all(|entry| after.contains(entry)),
            "nothing that was there is lost: {after:?}"
        );
        assert!(
            after.iter().all(|(key, _, _)| {
                [THIS_PC, HOME].iter().any(|verb| {
                    verb.to_lowercase().starts_with(key.as_str())
                        || key.starts_with(&verb.to_lowercase())
                })
            }),
            "nothing else is left: {after:?}"
        );
    }

    /// `opennewwindow` is the registration Tetra writes now. Migration must not take it for the
    /// old `open` verb (`open` is a prefix of `opennewwindow`).
    #[test]
    fn opennewwindow_is_current_not_legacy() {
        let entry = |key: &str| BackupEntry {
            key: key.into(),
            value: String::new(),
            ours: Pattern::Literal(String::new()),
            prior: None,
        };
        assert!(is_legacy(&entry(OPEN_CMD)));
        assert!(is_legacy(&entry(EXPLORE_CMD)));
        assert!(is_legacy(&entry(COM_SERVER)));
        assert!(!is_legacy(&entry(NEW_WINDOW_CMD)));
        assert!(is_legacy_key(OPEN_CMD));
        assert!(is_legacy_key(EXPLORE_CMD));
        assert!(!is_legacy_key(NEW_WINDOW_CMD));
        assert!(!is_legacy_key(r"Software\Classes\Folder"));
        assert!(!is_legacy_key(THIS_PC));
    }

    #[test]
    fn win_e_is_left_to_file_explorer_unless_asked_for() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        // Someone had their own Win+E command before Tetra.
        reg.put(WIN_E_CMD, "", r#""D:\Other\fm.exe""#);
        let applied = apply_scoped(&reg, &backup, exe(), false).unwrap();
        assert_eq!(
            applied.written, 20,
            "Tetra's verb, opennewwindow, and the stock values that keep Home with File Explorer"
        );
        assert_eq!(
            reg.text(WIN_E_CMD, "").as_deref(),
            Some(r#""D:\Other\fm.exe""#)
        );
        assert_eq!(reg.text(WIN_E_CMD, "DelegateExecute"), None);

        // Turned on, then off again: the other program's Win+E is back, the verb stays.
        apply_scoped(&reg, &backup, exe(), true).unwrap();
        assert_eq!(
            reg.text(WIN_E_CMD, "").as_deref(),
            Some(r#""C:\Apps\Tetra\tetra.exe" --home"#)
        );
        let off = apply_scoped(&reg, &backup, exe(), false).unwrap();
        assert_eq!(off.written, 0);
        assert_eq!(off.dropped, 2);
        assert_eq!(
            reg.text(WIN_E_CMD, "").as_deref(),
            Some(r#""D:\Other\fm.exe""#)
        );
        assert_eq!(reg.text(WIN_E_CMD, "DelegateExecute"), None);
        assert_eq!(reg.text(DIR_CMD, "").unwrap(), cmd(EXE));

        // Turning "Open folders in Tetra" off afterwards still puts everything back.
        restore(&reg, &backup).unwrap();
        assert_eq!(
            reg.text(WIN_E_CMD, "").as_deref(),
            Some(r#""D:\Other\fm.exe""#)
        );
        assert_eq!(reg.text(DIR_CMD, ""), None);
    }

    #[test]
    fn win_e_keys_tetra_created_are_removed_when_it_is_turned_off() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        apply(&reg, &backup, exe()).unwrap();
        apply_scoped(&reg, &backup, exe(), false).unwrap();
        assert!(
            reg.snapshot()
                .iter()
                .all(|(key, _, _)| !key.contains("52205fd8")),
            "{:?}",
            reg.snapshot()
        );
        restore(&reg, &backup).unwrap();
        assert!(reg.snapshot().is_empty(), "{:?}", reg.snapshot());
    }

    #[test]
    fn release_file_names_count_as_tetra() {
        for name in [
            "tetra.exe",
            "Tetra.exe",
            "tetra-0.1.1.exe",
            "tetra-0.1.1-arm64.exe",
            "tetra-0.2.0-nightly.20261112.exe",
        ] {
            assert!(is_arke_exe(name), "{name}");
        }
        for name in [
            "fm.exe",
            "arke.exe",
            "tetra-indexd.exe",
            "tetra-fork.exe",
            "tetra-tools.exe",
            "arkeology.exe",
            "tetra-0.1.1.txt",
        ] {
            assert!(!is_arke_exe(name), "{name}");
        }
    }

    #[test]
    fn a_release_exe_is_undone_completely() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        let release = Path::new(r"C:\Users\me\Downloads\tetra-0.1.1.exe");
        apply(&reg, &backup, release).unwrap();
        let done = restore(&reg, &backup).unwrap();
        assert_eq!(done.left_alone, 0, "nothing mistaken for another program's");
        assert!(reg.snapshot().is_empty(), "{:?}", reg.snapshot());
    }

    #[test]
    fn an_older_tetra_saved_as_the_previous_value_is_not_put_back() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        // What an older build left: its own command recorded as the value before Tetra.
        let old = r#""D:\dist\tetra-0.2.0-nightly.20261112.exe" "%1""#;
        backup
            .save(&Backup {
                version: 1,
                entries: vec![BackupEntry {
                    key: DIR_CMD.into(),
                    value: String::new(),
                    ours: Pattern::Command(r#" "%1""#.into()),
                    prior: Some(RegValue::sz(old)),
                }],
                created_keys: Vec::new(),
            })
            .unwrap();
        reg.put(DIR_CMD, "", &cmd(r"C:\Apps\tetra-0.1.1.exe"));
        restore(&reg, &backup).unwrap();
        assert_eq!(reg.text(DIR_CMD, ""), None, "neither Tetra command is left");
    }

    #[test]
    fn restore_after_a_clean_apply_leaves_no_trace() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        apply(&reg, &backup, exe()).unwrap();
        assert!(backup.load().unwrap().is_some());
        let done = restore(&reg, &backup).unwrap();
        assert!(done.had_backup);
        assert_eq!(done.left_alone, 0);
        assert!(reg.snapshot().is_empty(), "{:?}", reg.snapshot());
        assert!(backup.load().unwrap().is_none(), "backup removed");
    }

    const THIS_PC_CMD: &str = r"Software\Classes\CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\shell\opennewwindow\command";

    /// Another program's value in the key of a home verb, from before Tetra or after, keeps the
    /// key there: the verb keeps Windows' own command, so Win+E opens File Explorer.
    #[test]
    fn a_home_verb_somebody_else_has_a_value_in_still_opens_file_explorer() {
        for before in [true, false] {
            let reg = MemoryRegistry::default();
            let backup = MemoryBackup::default();
            let hide = || reg.put(THIS_PC, "ProgrammaticAccessOnly", "");
            if before {
                hide();
            }
            apply(&reg, &backup, exe()).unwrap();
            hide();
            let done = restore(&reg, &backup).unwrap();
            assert_eq!(done.kept, 1, "before {before}");
            let left = reg.snapshot();
            assert!(
                left.iter()
                    .all(|(key, _, _)| THIS_PC_CMD.to_lowercase().starts_with(key.as_str())),
                "nothing else: {left:?}"
            );
            assert_eq!(
                reg.text(THIS_PC, "ProgrammaticAccessOnly").as_deref(),
                Some("")
            );
            assert_eq!(
                reg.text(THIS_PC_CMD, "DelegateExecute").as_deref(),
                Some(STOCK_DELEGATE)
            );
            assert_eq!(
                reg.read(THIS_PC, "LaunchExplorerFlags").unwrap(),
                Some(RegValue::dword(1))
            );
            // Again, and on and off again: the same.
            restore(&reg, &backup).unwrap();
            assert_eq!(reg.snapshot(), left);
            apply(&reg, &backup, exe()).unwrap();
            restore(&reg, &backup).unwrap();
            assert_eq!(reg.snapshot(), left);
        }
    }

    /// One an earlier Tetra left without a command is mended without a backup to go by, as
    /// `--restore-explorer` runs.
    #[test]
    fn a_home_verb_left_without_a_command_is_mended() {
        let reg = MemoryRegistry::default();
        reg.put(THIS_PC, "ProgrammaticAccessOnly", "");
        reg.put(THIS_PC_CMD, "DelegateExecute", "");
        let done = restore(&reg, &MemoryBackup::default()).unwrap();
        assert_eq!((done.kept, done.had_backup), (1, false));
        assert_eq!(
            reg.text(THIS_PC_CMD, "DelegateExecute").as_deref(),
            Some(STOCK_DELEGATE)
        );
    }

    /// A home verb that runs another program's command, from before Tetra or after, is that
    /// program's, whichever way it runs it.
    #[test]
    fn another_programs_home_verb_is_left_as_it_was() {
        let handler = r"Software\Classes\CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\shell\opennewwindow\DropTarget";
        for (key, value) in [
            (THIS_PC_CMD, ""),
            (THIS_PC_CMD, "DelegateExecute"),
            (THIS_PC, "ExplorerCommandHandler"),
            (handler, "CLSID"),
        ] {
            let reg = MemoryRegistry::default();
            let backup = MemoryBackup::default();
            reg.put(key, value, "theirs");
            let theirs = reg.snapshot();
            apply(&reg, &backup, exe()).unwrap();
            assert_eq!(restore(&reg, &backup).unwrap().kept, 0, "{key} {value}");
            let has = |entry: &(String, String, String)| reg.snapshot().contains(entry);
            assert!(theirs.iter().all(has), "{key} {value}");

            let reg = MemoryRegistry::default();
            apply(&reg, &backup, exe()).unwrap();
            reg.put(key, value, "theirs");
            assert_eq!(restore(&reg, &backup).unwrap().kept, 0, "{key} {value}");
            assert_eq!(reg.text(key, value).as_deref(), Some("theirs"));
        }
    }

    /// The previous default verbs and a foreign verb named Tetra come back exactly; keys
    /// Tetra created go, keys that were there stay.
    #[test]
    fn restore_puts_back_the_previous_default_verbs() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        // Another program's verb named Tetra is the Directory default already.
        reg.put(DIR_SHELL, "", "Tetra");
        reg.put(DRIVE_SHELL, "", "explore");
        reg.put(DIR_CMD, "", &cmd(r"D:\Other\fm.exe"));
        reg.put(WIN_E_CMD, "", r#""D:\Other\fm.exe""#);
        let before = reg.snapshot();
        apply(&reg, &backup, exe()).unwrap();
        assert_eq!(reg.text(DIR_SHELL, "").as_deref(), Some("Tetra"));
        assert_eq!(reg.text(DIR_CMD, "").unwrap(), cmd(EXE));
        restore(&reg, &backup).unwrap();
        assert_eq!(reg.snapshot(), before, "exactly the state before");
    }

    #[test]
    fn restore_keeps_non_string_values_exactly() {
        let dword = RegValue {
            kind: 4,
            data: vec![1, 0, 0, 0],
        };
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        reg.put_raw(DIR_SHELL, "", dword.clone());
        apply(&reg, &backup, exe()).unwrap();
        restore(&reg, &backup).unwrap();
        assert_eq!(reg.read(DIR_SHELL, "").unwrap(), Some(dword));
    }

    #[test]
    fn applying_twice_writes_nothing_the_second_time() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        reg.put(DIR_SHELL, "", "open");
        apply(&reg, &backup, exe()).unwrap();
        let first = backup.load().unwrap();
        let writes = reg.writes();
        let again = apply(&reg, &backup, exe()).unwrap();
        assert_eq!(again, Applied::default());
        assert_eq!(reg.writes(), writes, "no registry writes");
        assert_eq!(backup.load().unwrap(), first, "the originals are kept");
        restore(&reg, &backup).unwrap();
        assert_eq!(reg.text(DIR_SHELL, "").as_deref(), Some("open"));
    }

    #[test]
    fn a_moved_exe_is_repaired_at_the_next_apply() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        apply(&reg, &backup, exe()).unwrap();
        let moved = Path::new(r"E:\Portable\tetra.exe");
        let applied = apply(&reg, &backup, moved).unwrap();
        assert_eq!(
            applied,
            Applied {
                written: 4,
                repaired: 4,
                dropped: 0,
                migrated: 0
            }
        );
        assert_eq!(
            reg.text(DIR_CMD, "").unwrap(),
            cmd(r"E:\Portable\tetra.exe")
        );
        assert_eq!(
            reg.text(DRIVE_CMD, "").unwrap(),
            drive_cmd(r"E:\Portable\tetra.exe")
        );
        assert_eq!(
            reg.text(NEW_WINDOW_CMD, "").as_deref(),
            Some(r#""E:\Portable\tetra.exe" --new-window "%1""#)
        );
        assert_eq!(
            reg.text(WIN_E_CMD, "").as_deref(),
            Some(r#""E:\Portable\tetra.exe" --home"#)
        );
        // The repair did not turn Tetra's old command into the "original".
        restore(&reg, &backup).unwrap();
        assert!(reg.snapshot().is_empty(), "{:?}", reg.snapshot());
    }

    #[test]
    fn a_partial_state_is_completed_and_still_restores() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        apply(&reg, &backup, exe()).unwrap();
        // Some of it went missing again (an interrupted run, a cleanup tool).
        reg.delete_value(WIN_E_CMD, "DelegateExecute").unwrap();
        reg.delete_value(DIR_SHELL, "").unwrap();
        let fixed = apply(&reg, &backup, exe()).unwrap();
        assert_eq!(fixed.written, 2);
        assert_eq!(reg.text(DIR_SHELL, "").as_deref(), Some("Tetra"));
        restore(&reg, &backup).unwrap();
        assert_eq!(reg.snapshot(), before);
    }

    /// Migration: an older Tetra's registration, with its backup, is put back to what was
    /// there before it and Tetra's own verb is registered instead; turning off afterwards
    /// restores the state from before either registration.
    #[test]
    fn an_older_registration_is_migrated_from_its_backup() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        // Before any Tetra: another file manager held the Folder verbs and the class.
        reg.put(OPEN_CMD, "", &cmd(r"D:\Other\fm.exe"));
        reg.put(OPEN_CMD, "DelegateExecute", STOCK_DELEGATE);
        reg.put(EXPLORE_CMD, "", &cmd(r"D:\Other\fm.exe"));
        reg.put(COM_SERVER, "", r#""D:\Other\fm.exe""#);
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        apply_legacy(&reg, &backup, Path::new(r"C:\Old\tetra.exe"));
        assert_eq!(reg.text(OPEN_CMD, "").unwrap(), cmd(r"C:\Old\tetra.exe"));

        let applied = apply_scoped(&reg, &backup, exe(), false).unwrap();
        assert!(applied.migrated > 0, "the old registration was undone");
        assert_eq!(
            reg.text(OPEN_CMD, "").as_deref(),
            Some(cmd(r"D:\Other\fm.exe").as_str()),
            "the Folder verb is the other program's again"
        );
        assert_eq!(
            reg.text(OPEN_CMD, "DelegateExecute").as_deref(),
            Some(STOCK_DELEGATE)
        );
        assert_eq!(
            reg.text(COM_SERVER, "").as_deref(),
            Some(r#""D:\Other\fm.exe""#),
            "the per-user COM class is put back, not Tetra's"
        );
        assert_eq!(reg.text(DIR_SHELL, "").as_deref(), Some("Tetra"));
        assert_eq!(reg.text(DIR_CMD, "").unwrap(), cmd(EXE));
        let saved = backup.load().unwrap().unwrap();
        assert!(
            saved.entries.iter().all(|e| !is_legacy(e)),
            "the backup no longer records the old registration: {saved:?}"
        );

        restore(&reg, &backup).unwrap();
        assert_eq!(reg.snapshot(), before, "exactly the state before either");
    }

    /// Migration without a backup (it was lost): only values recognisably Tetra's are
    /// removed; another program's Folder handler, empty `DelegateExecute` included, stays.
    #[test]
    fn an_older_registration_without_a_backup_loses_only_tetras_values() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        reg.put(OPEN_CMD, "", &cmd(r"C:\Old\tetra.exe"));
        reg.put(OPEN_CMD, "DelegateExecute", ARKE_CLSID);
        // Another program's explore verb, in the empty-delegate shape.
        reg.put(EXPLORE_CMD, "", &cmd(r"D:\Other\fm.exe"));
        reg.put(EXPLORE_CMD, "DelegateExecute", "");
        reg.put(COM_SERVER, "", r#""C:\Old\tetra.exe""#);

        let applied = apply_scoped(&reg, &backup, exe(), false).unwrap();
        assert_eq!(applied.migrated, 3, "open command, its delegate, the class");
        assert_eq!(reg.text(OPEN_CMD, ""), None);
        assert_eq!(reg.text(OPEN_CMD, "DelegateExecute"), None);
        assert_eq!(
            reg.text(EXPLORE_CMD, "").as_deref(),
            Some(cmd(r"D:\Other\fm.exe").as_str())
        );
        assert_eq!(
            reg.text(EXPLORE_CMD, "DelegateExecute").as_deref(),
            Some(""),
            "the other program's empty DelegateExecute stays"
        );
        assert_eq!(reg.text(COM_SERVER, ""), None);
        assert_eq!(reg.text(DIR_CMD, "").unwrap(), cmd(EXE));
    }

    /// Turning the setting off with an older registration still in place (migration never
    /// ran) puts back what its backup recorded.
    #[test]
    fn restore_undoes_an_older_registration_from_its_backup() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        reg.put(OPEN_CMD, "DelegateExecute", STOCK_DELEGATE);
        let before = reg.snapshot();
        apply_legacy(&reg, &backup, exe());
        restore(&reg, &backup).unwrap();
        assert_eq!(reg.snapshot(), before);
    }

    #[test]
    fn restore_without_a_backup_removes_only_tetras_own_values() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        apply(&reg, &backup, exe()).unwrap();
        *backup.0.lock() = None;
        // Someone else's verb in the same class is untouched.
        reg.put(r"Software\Classes\Directory\shell\other\command", "", "x");
        assert!(leftover(&reg));
        let done = restore(&reg, &backup).unwrap();
        assert!(!done.had_backup);
        assert_eq!(reg.text(DIR_CMD, ""), None);
        assert_eq!(
            reg.text(DIR_SHELL, ""),
            None,
            "the default naming Tetra goes"
        );
        assert_eq!(reg.text(DRIVE_CMD, ""), None);
        assert_eq!(
            reg.text(r"Software\Classes\Directory\shell\other\command", "")
                .as_deref(),
            Some("x")
        );
        assert!(!leftover(&reg));
        // Nothing to do at all is fine too.
        restore(&MemoryRegistry::default(), &MemoryBackup::default()).unwrap();
    }

    /// Without a backup, a foreign verb named Tetra is not Tetra's: its command, label and
    /// the default naming it stay.
    #[test]
    fn restore_without_a_backup_keeps_a_foreign_verb_named_tetra() {
        let reg = MemoryRegistry::default();
        reg.put(DIR_SHELL, "", "Tetra");
        reg.put(DIR_VERB, "", "Tetra");
        reg.put(DIR_CMD, "", &cmd(r"D:\Other\fm.exe"));
        let before = reg.snapshot();
        assert!(!leftover(&reg));
        restore(&reg, &MemoryBackup::default()).unwrap();
        assert_eq!(reg.snapshot(), before);
    }

    #[test]
    fn something_changed_by_another_program_is_not_clobbered_on_restore() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        apply(&reg, &backup, exe()).unwrap();
        reg.put(DIR_CMD, "", &cmd(r"D:\Newer\fm.exe"));
        let done = restore(&reg, &backup).unwrap();
        assert_eq!(done.left_alone, 1);
        assert_eq!(reg.text(DIR_CMD, "").unwrap(), cmd(r"D:\Newer\fm.exe"));
        assert!(
            reg.text(DRIVE_CMD, "").is_none(),
            "the rest is still undone"
        );
    }

    #[test]
    fn a_foreign_change_after_apply_becomes_the_new_original() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        apply(&reg, &backup, exe()).unwrap();
        reg.put(DIR_SHELL, "", "open");
        apply(&reg, &backup, exe()).unwrap();
        assert_eq!(reg.text(DIR_SHELL, "").as_deref(), Some("Tetra"));
        restore(&reg, &backup).unwrap();
        assert_eq!(reg.text(DIR_SHELL, "").as_deref(), Some("open"));
    }

    /// Restore puts a class's `shell` default back before Tetra's verb goes, whatever order
    /// the backup lists the entries in.
    #[test]
    fn values_are_put_back_shell_default_first_and_the_class_last() {
        let entry = |key: &str, value: &str| BackupEntry {
            key: key.into(),
            value: value.into(),
            ours: Pattern::Delegate,
            prior: None,
        };
        let mut entries = vec![
            entry(COM_SERVER, ""),
            entry(DIR_CMD, ""),
            entry(OPEN_CMD, "DelegateExecute"),
            entry(DIR_SHELL, ""),
            entry(OPEN_CMD, ""),
            entry(DRIVE_SHELL, ""),
        ];
        in_put_back_order(&mut entries);
        let order: Vec<(&str, &str)> = entries
            .iter()
            .map(|e| (e.key.as_str(), e.value.as_str()))
            .collect();
        assert_eq!(
            order,
            [
                (DIR_SHELL, ""),
                (DRIVE_SHELL, ""),
                (DIR_CMD, ""),
                (OPEN_CMD, ""),
                (OPEN_CMD, "DelegateExecute"),
                (COM_SERVER, ""),
            ]
        );
    }

    #[test]
    fn knows_whose_folder_handler_it_is() {
        let reg = MemoryRegistry::default();
        assert!(!handled_by(&reg, exe()));
        assert!(!leftover(&reg));
        // Another copy of Tetra registered itself.
        reg.put(DIR_CMD, "", &cmd(r"C:\Users\me\Tools\tetra.exe"));
        assert!(!handled_by(&reg, exe()));
        assert!(leftover(&reg));
        // The drive verb alone is enough, and case doesn't matter.
        reg.put(DRIVE_CMD, "", &drive_cmd(&EXE.to_uppercase()));
        assert!(handled_by(&reg, exe()));
        // "Open in new window" alone is this copy too.
        let only_new = MemoryRegistry::default();
        only_new.put(NEW_WINDOW_CMD, "", &format!(r#""{EXE}" --new-window "%1""#));
        assert!(handled_by(&only_new, exe()));
        assert!(leftover(&only_new));
    }

    /// Scoop registers through its `current` junction and runs the uninstall from the version
    /// folder: the same exe, so "Remove Tetra" hands folders back to File Explorer.
    #[test]
    fn a_registration_through_a_junction_is_this_exe() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let base = tmp_dir.path().to_path_buf();
        let version = base.join("0.8.0");
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("tetra.exe"), b"x").unwrap();
        let current = base.join("current");
        let linked = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&current)
            .arg(&version)
            .output()
            .is_ok_and(|o| o.status.success());
        assert!(linked, "junction");
        let reg = MemoryRegistry::default();
        reg.put(
            DIR_CMD,
            "",
            &cmd(&current.join("tetra.exe").display().to_string()),
        );
        let mine = handled_by(&reg, &version.join("tetra.exe"));
        let other = handled_by(&reg, &base.join("other").join("tetra.exe"));
        let _ = std::fs::remove_dir(&current);
        assert!(mine);
        assert!(!other);
    }

    /// Problem reports say who handles folders, drives and Win+E, by exe name only.
    #[test]
    fn describes_who_handles_folders_and_drives() {
        let reg = MemoryRegistry::default();
        assert_eq!(
            describe(&reg, exe()),
            [
                "- Directory: default verb not set (File Explorer), Tetra verb not set",
                "- Drive: default verb not set (File Explorer), Tetra verb not set",
                "- Folder opennewwindow: not set",
                "- Win+E: not set",
                "- per-user COM class (legacy): not registered",
            ]
        );
        apply_scoped(&reg, &MemoryBackup::default(), exe(), true).unwrap();
        assert_eq!(
            describe(&reg, exe()),
            [
                "- Directory: default verb Tetra, Tetra verb this Tetra",
                "- Drive: default verb Tetra, Tetra verb this Tetra",
                "- Folder opennewwindow: this Tetra",
                "- Win+E: this Tetra",
                "- per-user COM class (legacy): not registered",
            ]
        );
        reg.put(COM_SERVER, "", r#""D:\Old\tetra.exe""#);
        assert_eq!(
            describe(&reg, exe())[4],
            "- per-user COM class (legacy): another exe (tetra.exe)"
        );
    }

    #[test]
    fn a_backup_with_no_writes_after_it_restores_cleanly() {
        let reg = MemoryRegistry::default();
        let backup = MemoryBackup::default();
        reg.put(DIR_SHELL, "", "open");
        let before = reg.snapshot();
        apply(&reg, &backup, exe()).unwrap();
        // As if the process died right after saving the backup: undo every write.
        for spec in specs(exe(), true) {
            if spec.key == DIR_SHELL {
                reg.put(DIR_SHELL, "", "open");
            } else {
                reg.delete_value(&spec.key, spec.value).unwrap();
            }
        }
        restore(&reg, &backup).unwrap();
        assert_eq!(reg.snapshot(), before);
    }

    #[test]
    fn patterns_recognise_only_tetra_commands() {
        let cmd_pattern = Pattern::Command(r#" "%1""#.into());
        assert!(cmd_pattern.matches(&RegValue::sz(&cmd(r"C:\x y\Tetra.EXE"))));
        assert!(!cmd_pattern.matches(&RegValue::sz(&cmd(r"C:\x y\Arke.EXE"))));
        assert!(!cmd_pattern.matches(&RegValue::sz(&cmd(r"C:\x\other.exe"))));
        assert!(!cmd_pattern.matches(&RegValue::sz(r#""C:\x\tetra.exe" --home"#)));
        assert!(!cmd_pattern.matches(&RegValue::sz(r"C:\x\tetra.exe %1")));
        let drive_pattern = Pattern::Command(r#" "%1\\""#.into());
        assert!(drive_pattern.matches(&RegValue::sz(&drive_cmd(r"C:\x\Tetra.EXE"))));
        assert!(!drive_pattern.matches(&RegValue::sz(&cmd(r"C:\x\Tetra.EXE"))));
        assert_eq!(
            registered_exe(&drive_cmd(r"C:\a\tetra.exe")),
            Some(PathBuf::from(r"C:\a\tetra.exe"))
        );
        assert_eq!(
            registered_exe(r#""C:\a\tetra.exe" --home"#),
            Some(PathBuf::from(r"C:\a\tetra.exe"))
        );
        let new_window = Pattern::Command(NEW_WINDOW_ARGS.into());
        assert!(new_window.matches(&RegValue::sz(r#""C:\x\Tetra.EXE" --new-window "%1""#)));
        assert!(!new_window.matches(&RegValue::sz(&cmd(r"C:\x\Tetra.EXE"))));
        assert_eq!(
            registered_exe(r#""C:\a\tetra.exe" --new-window "%1""#),
            Some(PathBuf::from(r"C:\a\tetra.exe"))
        );
        assert!(Pattern::Literal("1".into()).matches(&RegValue::dword(1)));
        assert!(!Pattern::Literal("1".into()).matches(&RegValue::dword(2)));
        assert!(Pattern::Literal("1".into()).matches(&RegValue::sz("1")));
    }

    #[test]
    fn keys_outside_classes_are_refused() {
        assert!(check_allowed(r"Software\Classes\Directory\shell").is_ok());
        assert!(check_allowed(r"Software\Microsoft\Windows\Run").is_err());
        assert!(check_allowed(r"Software\Classes").is_err());
        assert!(check_allowed(r"Software\ClassesEvil\x").is_err());
        assert!(check_allowed("Software\\Classe\u{e9}\\x").is_err());
    }

    #[test]
    fn the_backup_file_round_trips() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        let file = FileBackup(dir.join(BACKUP_FILE));
        let reg = MemoryRegistry::default();
        reg.put(DIR_SHELL, "", "open");
        apply(&reg, &file, exe()).unwrap();
        let saved = file.load().unwrap().unwrap();
        assert_eq!(saved.version, 1);
        assert!(saved.entries.iter().any(|e| e.key == DIR_SHELL
            && e.value.is_empty()
            && e.prior == Some(RegValue::sz("open"))));
        restore(&reg, &file).unwrap();
        assert!(!dir.join(BACKUP_FILE).exists());
    }

    /// A backup an older Tetra wrote (the `Folder` verbs, the COM class) still parses, so it
    /// can be migrated or put back.
    #[test]
    fn an_older_backup_still_parses() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let file = FileBackup(tmp_dir.path().join(BACKUP_FILE));
        let json = format!(
            r#"{{"version":1,"entries":[
                {{"key":"{OPEN_CMD}","value":"DelegateExecute","ours":"Delegate","prior":null}},
                {{"key":"{COM_SERVER}","value":"","ours":{{"Command":""}},"prior":null}}
            ],"created_keys":[]}}"#
        );
        std::fs::write(&file.0, json.replace('\\', "\\\\")).unwrap();
        let saved = file.load().unwrap().unwrap();
        assert_eq!(saved.entries.len(), 2);
        assert!(saved.entries.iter().all(is_legacy));
    }

    #[test]
    fn a_missing_backup_file_is_no_backup() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let file = FileBackup(tmp_dir.path().join(BACKUP_FILE));
        assert!(file.load().unwrap().is_none());
    }

    #[test]
    fn a_corrupt_backup_is_an_error_and_is_left_in_place() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        let file = FileBackup(dir.join(BACKUP_FILE));
        let corrupt = b"{ not json";
        std::fs::write(&file.0, corrupt).unwrap();
        // Reading it again must not move or replace it (and there is no .bad to overwrite).
        for _ in 0..2 {
            assert!(matches!(file.load(), Err(Error::Backup(_))));
            assert_eq!(std::fs::read(&file.0).unwrap(), corrupt.as_slice());
        }
        assert!(!dir.join("folder-handler-backup.json.bad").exists());
    }

    #[test]
    fn a_corrupt_backup_stops_apply_and_restore() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let file = FileBackup(tmp_dir.path().join(BACKUP_FILE));
        let corrupt = b"{ not json";
        std::fs::write(&file.0, corrupt).unwrap();
        let reg = MemoryRegistry::default();
        reg.put(OPEN_CMD, "", &cmd(r"D:\Other\fm.exe"));
        reg.put(COM_SERVER, "", r#""C:\Old\tetra.exe""#);
        let before = reg.snapshot();
        let writes = reg.writes();

        assert!(apply(&reg, &file, exe()).is_err());
        assert_eq!(reg.snapshot(), before, "apply wrote to the registry");
        assert!(restore(&reg, &file).is_err());
        assert_eq!(reg.snapshot(), before, "restore wrote to the registry");
        assert_eq!(reg.writes(), writes, "no value was written");
        assert_eq!(
            std::fs::read(&file.0).unwrap(),
            corrupt.as_slice(),
            "the corrupt backup was not replaced"
        );
    }
}

/// [`leftover_exe`] reads only, so it runs off Windows too: paths stay the registry's `\` form
/// ([`exe_file_name`]), and `exists` is given in.
#[cfg(test)]
mod leftover_exe_tests {
    use std::path::Path;

    use super::{MemoryBackup, MemoryRegistry, apply, is_arke_exe, leftover_exe};

    fn cmd(exe: &str) -> String {
        format!(r#""{exe}" "%1""#)
    }

    const DIR_CMD: &str = r"Software\Classes\Directory\shell\Tetra\command";
    const OPEN_CMD: &str = r"Software\Classes\Folder\shell\open\command";
    const WIN_E_CMD: &str = r"Software\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command";
    const COM_SERVER: &str =
        r"Software\Classes\CLSID\{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}\LocalServer32";

    /// A portable copy finds what another run left: a Tetra exe that is gone, or itself; never
    /// another copy that is still there, nor another program, nor an installed Arke.
    #[test]
    fn finds_a_registration_left_for_an_exe_that_is_gone() {
        let portable = Path::new(r"D:\Tetra\tetra.exe");
        let gone = Path::new(r"C:\Users\me\Desktop\tetra.exe");
        let installed = Path::new(r"C:\Program Files\Tetra\tetra.exe");
        let exists = |path: &Path| path != gone;
        let reg = MemoryRegistry::default();
        assert_eq!(
            leftover_exe(&reg, portable, &exists),
            None,
            "nothing registered"
        );

        reg.put(DIR_CMD, "", &cmd(r"D:\Other\fm.exe"));
        reg.put(COM_SERVER, "", r#""D:\Other\fm.exe""#);
        assert_eq!(
            leftover_exe(&reg, portable, &|_| false),
            None,
            "another program's"
        );

        let reg = MemoryRegistry::default();
        reg.put(DIR_CMD, "", &cmd(r"C:\Program Files\Arke\arke.exe"));
        assert_eq!(
            leftover_exe(&reg, portable, &|_| false),
            None,
            "an installed Arke is not Tetra"
        );
        assert!(!is_arke_exe("arke.exe"));
        assert!(!is_arke_exe("tetra-portable.exe"));
        assert!(is_arke_exe("tetra.exe"));
        assert!(is_arke_exe("tetra-0.14.2.exe"));

        let reg = MemoryRegistry::default();
        apply(&reg, &MemoryBackup::default(), installed).unwrap();
        assert_eq!(
            leftover_exe(&reg, portable, &exists),
            None,
            "a copy that is there"
        );

        let reg = MemoryRegistry::default();
        apply(&reg, &MemoryBackup::default(), gone).unwrap();
        assert_eq!(
            leftover_exe(&reg, portable, &exists),
            Some(gone.to_path_buf())
        );

        let reg = MemoryRegistry::default();
        apply(&reg, &MemoryBackup::default(), portable).unwrap();
        assert_eq!(
            leftover_exe(&reg, portable, &|_| true),
            Some(portable.to_path_buf()),
            "registered before it became portable"
        );

        // Only the legacy COM class is left.
        let reg = MemoryRegistry::default();
        reg.put(COM_SERVER, "", &format!(r#""{}""#, gone.display()));
        assert_eq!(
            leftover_exe(&reg, portable, &exists),
            Some(gone.to_path_buf())
        );

        // Only an older Tetra's Folder open verb.
        let reg = MemoryRegistry::default();
        reg.put(OPEN_CMD, "", &cmd(&gone.display().to_string()));
        assert_eq!(
            leftover_exe(&reg, portable, &exists),
            Some(gone.to_path_buf())
        );

        // Only Win+E.
        let reg = MemoryRegistry::default();
        reg.put(WIN_E_CMD, "", &format!(r#""{}" --home"#, gone.display()));
        assert_eq!(
            leftover_exe(&reg, portable, &exists),
            Some(gone.to_path_buf())
        );
    }
}
