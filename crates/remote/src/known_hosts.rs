//! Trusted SSH host keys, in OpenSSH `known_hosts` format, kept in Arke's own file
//! (`%APPDATA%\Tetra\known_hosts`), not the user's `~/.ssh`.
//!
//! Lines are `host[,host...] algorithm base64 [comment]`; non-default ports are written
//! `[host]:port`. Hashed (`|1|`) and `@cert-authority` lines from a copied OpenSSH file are
//! skipped, never rewritten away; an `@revoked` line refuses its key outright, for every host.

use std::io;
use std::path::PathBuf;

use parking_lot::Mutex;

use rust_i18n::t;

use crate::error::HostKey;

/// What known_hosts says about a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// This exact key is trusted for the host.
    Trusted,
    /// The host has no key of this type yet.
    Unknown,
    /// The host has another key of the same type: refuse.
    Changed,
}

/// How the host is written in known_hosts.
pub fn host_pattern(host: &str, port: u16) -> String {
    if port == 22 {
        host.to_owned()
    } else {
        format!("[{host}]:{port}")
    }
}

/// Checks `algorithm`/`key` for `pattern` against known_hosts text. A key an `@revoked` line
/// names is refused ([`Verdict::Changed`]) even when a plain line trusts it, and whatever host
/// the revoked line lists: a revoked key is revoked everywhere.
pub fn check(text: &str, pattern: &str, algorithm: &str, key: &str) -> Verdict {
    let mut verdict = Verdict::Unknown;
    for line in text.lines().filter_map(parse_line) {
        if line.algorithm != algorithm {
            continue;
        }
        if line.revoked {
            if line.key == key {
                return Verdict::Changed;
            }
            continue;
        }
        if !line
            .hosts
            .split(',')
            .any(|h| h.eq_ignore_ascii_case(pattern))
        {
            continue;
        }
        if line.key == key {
            // Not Trusted yet: a later line may revoke this key.
            verdict = Verdict::Trusted;
        } else if verdict != Verdict::Trusted {
            verdict = Verdict::Changed;
        }
    }
    verdict
}

/// `text` with the host's keys of this type replaced by `key`.
pub fn with_trusted(text: &str, host: &HostKey) -> String {
    let mut out = String::with_capacity(text.len() + 128);
    for line in text.lines() {
        // Marker lines are never stale: trusting a key must not quietly drop a revocation.
        let stale = parse_line(line).is_some_and(|parsed| {
            !parsed.revoked
                && parsed.algorithm == host.algorithm
                && parsed
                    .hosts
                    .split(',')
                    .any(|h| h.eq_ignore_ascii_case(&host.host))
        });
        if !stale {
            out.push_str(line);
            out.push('\n');
        }
    }
    {
        use std::fmt::Write as _;
        let _ = writeln!(out, "{} {} {}", host.host, host.algorithm, host.key);
    }
    out
}

/// One known_hosts line that says something about a key.
struct Line<'a> {
    /// `@revoked`: the key must never be accepted.
    revoked: bool,
    /// `host[,host...]`, as written.
    hosts: &'a str,
    algorithm: &'a str,
    /// Base64 key data.
    key: &'a str,
}

fn parse_line(line: &str) -> Option<Line<'_>> {
    let line = line.trim();
    if line.is_empty() || line.starts_with(['#', '|']) {
        return None;
    }
    let mut fields = line.split_whitespace();
    let first = fields.next()?;
    // `@cert-authority` and any other marker: not understood, left alone (host certificates
    // are refused at connect time anyway).
    let (revoked, hosts) = match first {
        "@revoked" => (true, fields.next()?),
        marker if marker.starts_with('@') => return None,
        hosts => (false, hosts),
    };
    Some(Line {
        revoked,
        hosts,
        algorithm: fields.next()?,
        key: fields.next()?,
    })
}

/// Whether `host` is one host as written in known_hosts: a plain name/address, or
/// `[host]:port`. No commas (several hosts), no wildcards, no whitespace or newline that
/// could add a line of its own — the URL parser already refuses these in a host, and
/// [`KnownHosts::trust`] refuses them again, since it writes the file.
fn valid_host_pattern(host: &str) -> bool {
    let plain = |name: &str| {
        !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b':' | b'%'))
    };
    match host.strip_prefix('[') {
        Some(rest) => match rest.split_once("]:") {
            Some((name, port)) => plain(name) && port.parse::<u16>().is_ok_and(|port| port != 0),
            None => false,
        },
        None => plain(host),
    }
}

/// Whether an `@revoked` line in `text` names this key.
fn is_revoked(text: &str, algorithm: &str, key: &str) -> bool {
    text.lines()
        .filter_map(parse_line)
        .any(|line| line.revoked && line.algorithm == algorithm && line.key == key)
}

/// Whether a key may be written to known_hosts as one line of its own.
fn valid_key(host: &HostKey) -> bool {
    valid_host_pattern(&host.host)
        && !host.algorithm.is_empty()
        && host
            .algorithm
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'@'))
        && !host.key.is_empty()
        && host
            .key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
}

/// The known_hosts file. Reads it fresh on every check (it is tiny and connects are rare), so
/// edits made while Arke runs take effect.
pub struct KnownHosts {
    path: Option<PathBuf>,
    /// In-memory content when there is no file (tests); also serializes writes.
    memory: Mutex<String>,
}

impl KnownHosts {
    /// Backed by `path` (created on first trust); `None` keeps keys in memory only.
    pub const fn new(path: Option<PathBuf>) -> Self {
        Self {
            path,
            memory: Mutex::new(String::new()),
        }
    }

    fn read(&self) -> String {
        match &self.path {
            Some(path) => std::fs::read_to_string(path).unwrap_or_default(),
            None => self.memory.lock().clone(),
        }
    }

    /// Looks up a key.
    pub fn verdict(&self, host: &HostKey) -> Verdict {
        check(&self.read(), &host.host, &host.algorithm, &host.key)
    }

    /// Trusts the key from now on, replacing an older key of the same type. Refuses a key
    /// that could not be written as one line of its own (see [`valid_key`]), and one an
    /// `@revoked` line names: that refusal is the point of the line.
    #[expect(
        clippy::significant_drop_tightening,
        reason = "The lock is held on purpose until the file is written"
    )]
    pub fn trust(&self, host: &HostKey) -> io::Result<()> {
        if !valid_key(host) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                t!("remote.known_hosts_refused").into_owned(),
            ));
        }
        let refuse_revoked = |text: &str| -> io::Result<()> {
            if is_revoked(text, &host.algorithm, &host.key) {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    t!("remote.known_hosts_revoked").into_owned(),
                ))
            } else {
                Ok(())
            }
        };
        let Some(path) = &self.path else {
            let mut memory = self.memory.lock();
            refuse_revoked(&memory)?;
            *memory = with_trusted(&memory, host);
            return Ok(());
        };
        // Held while writing: two trusts at once must not lose one of the keys.
        let _writing = self.memory.lock();
        let current = std::fs::read_to_string(path).unwrap_or_default();
        refuse_revoked(&current)?;
        let text = with_trusted(&current, host);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Write a sibling and rename, so a crash never leaves half a file.
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(host: &str, data: &str) -> HostKey {
        HostKey {
            host: host.into(),
            algorithm: "ssh-ed25519".into(),
            fingerprint: "SHA256:x".into(),
            key: data.into(),
        }
    }

    #[test]
    fn patterns_follow_openssh() {
        assert_eq!(host_pattern("nas", 22), "nas");
        assert_eq!(host_pattern("nas", 2222), "[nas]:2222");
    }

    #[test]
    fn known_unknown_and_changed_keys() {
        let text = "\
# comment
|1|hashed= ssh-ed25519 AAAA
nas,10.0.0.5 ssh-ed25519 KEY1 me@pc
[nas]:2222 ssh-ed25519 KEY2
other ecdsa-sha2-nistp256 KEY3
";
        assert_eq!(check(text, "nas", "ssh-ed25519", "KEY1"), Verdict::Trusted);
        assert_eq!(
            check(text, "10.0.0.5", "ssh-ed25519", "KEY1"),
            Verdict::Trusted
        );
        assert_eq!(check(text, "NAS", "ssh-ed25519", "KEY1"), Verdict::Trusted);
        assert_eq!(check(text, "nas", "ssh-ed25519", "EVIL"), Verdict::Changed);
        assert_eq!(
            check(text, "[nas]:2222", "ssh-ed25519", "KEY2"),
            Verdict::Trusted
        );
        assert_eq!(
            check(text, "[nas]:2223", "ssh-ed25519", "KEY2"),
            Verdict::Unknown
        );
        assert_eq!(
            check(text, "other", "ssh-ed25519", "KEY4"),
            Verdict::Unknown,
            "a key of another type is not a change"
        );
    }

    #[test]
    fn trusting_replaces_the_old_key_and_keeps_the_rest() {
        let text = "# mine\nnas ssh-ed25519 OLD\nnas ecdsa-sha2-nistp256 EC\nother ssh-ed25519 O\n";
        let updated = with_trusted(text, &key("nas", "NEW"));
        assert_eq!(
            updated,
            "# mine\nnas ecdsa-sha2-nistp256 EC\nother ssh-ed25519 O\nnas ssh-ed25519 NEW\n"
        );
        assert_eq!(
            check(&updated, "nas", "ssh-ed25519", "NEW"),
            Verdict::Trusted
        );
        assert_eq!(
            check(&updated, "nas", "ssh-ed25519", "OLD"),
            Verdict::Changed
        );
    }

    #[test]
    fn a_revoked_key_is_refused_even_when_also_trusted() {
        let text = "\
nas ssh-ed25519 KEY1
@revoked * ssh-ed25519 KEY1
@cert-authority *.example.com ssh-ed25519 CAKEY
other ssh-ed25519 KEY2
";
        assert_eq!(
            check(text, "nas", "ssh-ed25519", "KEY1"),
            Verdict::Changed,
            "the plain line does not outvote the revocation"
        );
        assert_eq!(
            check(text, "elsewhere", "ssh-ed25519", "KEY1"),
            Verdict::Changed,
            "revoked for every host, not only the listed one"
        );
        assert_eq!(
            check(text, "other", "ssh-ed25519", "KEY2"),
            Verdict::Trusted
        );
        assert_eq!(
            check(text, "nas", "ecdsa-sha2-nistp256", "KEY1"),
            Verdict::Unknown,
            "another key type is another key"
        );
        // Trusting another key keeps the revocation; trusting the revoked one is refused.
        let updated = with_trusted(text, &key("nas", "NEW"));
        assert!(updated.contains("@revoked * ssh-ed25519 KEY1\n"));
        assert_eq!(
            check(&updated, "nas", "ssh-ed25519", "NEW"),
            Verdict::Trusted
        );
        assert_eq!(
            check(&updated, "nas", "ssh-ed25519", "KEY1"),
            Verdict::Changed
        );
        // And the file-backed trust refuses the revoked key instead of looping the dialog.
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("known_hosts");
        std::fs::write(&path, text).unwrap();
        let hosts = KnownHosts::new(Some(path.clone()));
        assert!(hosts.trust(&key("nas", "KEY1")).is_err());
        hosts.trust(&key("nas", "NEW")).unwrap();
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("@revoked * ssh-ed25519 KEY1")
        );
    }

    #[test]
    fn trusting_refuses_anything_that_is_not_one_line() {
        let hosts = KnownHosts::new(None);
        for bad in [
            key("victim,evil", "KEY"),
            key("*", "KEY"),
            key("nas\nevil ssh-ed25519 EVIL", "KEY"),
            key("nas evil", "KEY"),
            key("[nas]:22,evil", "KEY"),
            key("nas", "KEY\nevil ssh-ed25519 EVIL"),
            HostKey {
                algorithm: "ssh-ed25519\nevil".into(),
                ..key("nas", "KEY")
            },
        ] {
            assert!(hosts.trust(&bad).is_err(), "{bad:?}");
            assert_eq!(hosts.verdict(&key("evil", "EVIL")), Verdict::Unknown);
        }
        hosts.trust(&key("[nas]:2222", "KEY")).unwrap();
        assert_eq!(hosts.verdict(&key("[nas]:2222", "KEY")), Verdict::Trusted);
    }

    #[test]
    fn file_is_created_on_first_trust() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        // The folder doesn't exist yet either.
        let path = dir.join("Tetra").join("known_hosts");
        let hosts = KnownHosts::new(Some(path.clone()));
        let k = key("[127.0.0.1]:2222", "DATA");
        assert_eq!(hosts.verdict(&k), Verdict::Unknown);
        hosts.trust(&k).unwrap();
        assert_eq!(hosts.verdict(&k), Verdict::Trusted);
        assert!(std::fs::read_to_string(&path).unwrap().contains("DATA"));
    }
}
