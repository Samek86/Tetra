//! End to end over real SSH: the test server in [`crate::testing`] serves a temp folder and
//! `Remotes` browses and changes it through the public API.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::EntryKind;
use arke_core::remote::RemoteUrl;
use russh::keys::PrivateKey;

#[cfg(windows)]
use crate::TransferSink;
use crate::testing::{PASSWORD, USER, serve_sftp as serve};
use crate::{HostKey, NoProgress, RemoteError, Remotes, RemotesConfig};

/// A folder of its own, and the guard that deletes it when dropped (also when a test panics).
fn temp_dir(tag: &str) -> (PathBuf, tempfile::TempDir) {
    let guard = tempfile::Builder::new()
        .prefix(&format!("arke-sftp-{tag}-"))
        .tempdir()
        .unwrap();
    (guard.path().to_path_buf(), guard)
}

struct NoHttp;

impl crate::dav::Transport for NoHttp {
    fn send(
        &self,
        _: crate::dav::Request<'_>,
        _: &mut dyn std::io::Write,
        _: crate::dav::Progress<'_>,
    ) -> crate::RemoteResult<u16> {
        Err(RemoteError::Timeout)
    }
}

fn remotes(cache: &Path) -> Arc<Remotes> {
    Remotes::new(RemotesConfig {
        known_hosts: None,
        cache_dir: cache.to_path_buf(),
        secrets: Arc::new(crate::creds::NoSecrets),
        transport: Arc::new(NoHttp),
        portable: Arc::new(crate::mtp::NoDevices),
    })
}

/// #1030: an RSA key file signs in to a real OpenSSH server, which the test server can't check
/// (russh without RSA). `ARKE_TEST_SFTP` is the server (`sftp://user@host/`), `ARKE_TEST_KEY` a key
/// file it takes.
#[test]
#[ignore = "needs an OpenSSH server and a key it takes; run by hand"]
fn an_rsa_key_signs_in_to_openssh() {
    let (cache, _cache) = temp_dir("rsa");
    let hub = remotes(&cache);
    let url =
        RemoteUrl::from_path(Path::new(&std::env::var_os("ARKE_TEST_SFTP").unwrap())).unwrap();
    hub.set_key_file(&url, std::env::var_os("ARKE_TEST_KEY").map(PathBuf::from));
    match hub.list(&url) {
        Err(RemoteError::HostKeyUnknown(key)) => hub.trust(&key).unwrap(),
        other => panic!("expected an unknown host key, got {other:?}"),
    }
    hub.sign_in(&url, None, false).unwrap();
    assert!(!hub.list(&url).unwrap().is_empty());
}

/// #1628: with the password left empty the SSH agent's keys are tried, and when the server takes
/// none the failure says so, instead of the bare "sign in" that reads as if an empty password
/// weren't allowed. The button stays the sign-in one.
#[test]
fn an_empty_password_says_when_no_agent_key_was_taken() {
    let (root, _root) = temp_dir("agent-root");
    let (cache, _cache) = temp_dir("agent-cache");
    let port = serve(root, 7);
    let hub = remotes(&cache);
    let url = RemoteUrl::from_path(Path::new(&format!("sftp://{USER}@127.0.0.1:{port}/"))).unwrap();
    match hub.list(&url) {
        Err(RemoteError::HostKeyUnknown(key)) => hub.trust(&key).unwrap(),
        other => panic!("expected an unknown host key, got {other:?}"),
    }
    let bare = RemoteError::NeedsLogin.to_string();
    for err in [
        hub.list(&url).unwrap_err(),
        hub.sign_in(&url, None, false).unwrap_err(),
    ] {
        assert_ne!(err.to_string(), bare, "{err:?}");
        assert_eq!(err.fail_kind(), arke_core::net::FailKind::NeedsLogin);
    }
}

#[test]
fn browses_and_changes_a_real_sftp_server() {
    let (root, _root) = temp_dir("root");
    let (cache, _cache) = temp_dir("cache");
    std::fs::create_dir(root.join("docs")).unwrap();
    std::fs::write(root.join("docs").join("readme.txt"), b"hello over ssh").unwrap();
    std::fs::write(root.join("報告.txt"), vec![b'x'; 300_000]).unwrap();
    let port = serve(root.clone(), 7);
    let hub = remotes(&cache);
    let url = RemoteUrl::from_path(Path::new(&format!("sftp://{USER}@127.0.0.1:{port}/"))).unwrap();

    // First contact: the key must be confirmed.
    let key = match hub.list(&url) {
        Err(RemoteError::HostKeyUnknown(key)) => key,
        other => panic!("expected an unknown host key, got {other:?}"),
    };
    assert_eq!(key.host, format!("[127.0.0.1]:{port}"));
    assert!(key.fingerprint.starts_with("SHA256:"));
    hub.trust(&key).unwrap();

    // No password yet (and no agent key the test server accepts).
    assert!(matches!(
        hub.list(&url),
        Err(RemoteError::NoAgentKey | RemoteError::AgentRefused)
    ));
    assert!(matches!(
        hub.sign_in(&url, Some("wrong".into()), false),
        Err(RemoteError::LoginFailed)
    ));
    hub.sign_in(&url, Some(PASSWORD.into()), false).unwrap();

    let mut names: Vec<(String, EntryKind)> = hub
        .list(&url)
        .unwrap()
        .into_iter()
        .map(|e| (e.name.to_string(), e.kind))
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            ("docs".to_owned(), EntryKind::Dir),
            ("報告.txt".to_owned(), EntryKind::File)
        ]
    );
    let report = url.join("報告.txt");
    assert_eq!(hub.stat(&report).unwrap().size, 300_000);
    assert_eq!(
        hub.read_head(&url.join("docs/readme.txt"), 5).unwrap(),
        b"hello"
    );
    assert!(matches!(
        hub.stat(&url.join("missing")),
        Err(RemoteError::NotFound)
    ));

    // Cached copy for previews: fetched once, reused while unchanged.
    let local = hub.fetch(&report, u64::MAX).unwrap();
    assert!(local.starts_with(&cache));
    assert_eq!(std::fs::metadata(&local).unwrap().len(), 300_000);
    assert!(matches!(
        hub.fetch(&report, 1000),
        Err(RemoteError::TooLarge)
    ));

    // Upload, new folder, rename (never over an existing name), delete.
    let mut data: &[u8] = b"uploaded bytes";
    hub.upload_file(
        Path::new("up.bin"),
        &url.join("docs/up.bin"),
        &mut data,
        14,
        &NoProgress,
    )
    .unwrap();
    assert_eq!(
        std::fs::read(root.join("docs").join("up.bin")).unwrap(),
        b"uploaded bytes"
    );
    hub.mkdir(&url.join("new")).unwrap();
    assert!(root.join("new").is_dir());
    assert!(matches!(
        hub.rename(&url.join("docs/up.bin"), &url.join("docs/readme.txt")),
        Err(RemoteError::Exists)
    ));
    hub.rename(&url.join("docs/up.bin"), &url.join("new/moved.bin"))
        .unwrap();
    assert!(root.join("new").join("moved.bin").is_file());
    let down = cache.join("down.bin");
    hub.download_file(&url.join("new/moved.bin"), &down, &NoProgress)
        .unwrap();
    assert_eq!(std::fs::read(&down).unwrap(), b"uploaded bytes");
    hub.delete(&url.join("new"), &NoProgress).unwrap();
    assert!(
        !root.join("new").exists(),
        "folders are deleted with their contents"
    );

    // A dropped connection is reopened transparently.
    hub.disconnect(&url);
    assert_eq!(hub.list(&url).unwrap().len(), 2);
}

#[test]
fn a_changed_host_key_is_refused() {
    let (root, _root) = temp_dir("changed");
    let (cache, _cache) = temp_dir("changed-cache");
    let port = serve(root, 9);
    let hub = remotes(&cache);
    let url = RemoteUrl::from_path(Path::new(&format!("sftp://{USER}@127.0.0.1:{port}/"))).unwrap();
    // Pretend another key was trusted for this server earlier.
    let other = PrivateKey::from(russh::keys::ssh_key::private::Ed25519Keypair::from_seed(
        &[1; 32],
    ));
    let openssh = other.public_key().to_openssh().unwrap();
    hub.trust(&HostKey {
        host: format!("[127.0.0.1]:{port}"),
        algorithm: "ssh-ed25519".into(),
        fingerprint: String::new(),
        key: openssh.split_whitespace().nth(1).unwrap().into(),
    })
    .unwrap();
    hub.sign_in(&url, Some(PASSWORD.into()), false).unwrap_err();
    assert!(matches!(
        hub.list(&url),
        Err(RemoteError::HostKeyChanged(_))
    ));
}

#[test]
fn unreachable_servers_fail_fast() {
    let (cache, _cache) = temp_dir("down");
    let hub = remotes(&cache);
    // Bind and drop: nothing listens on this port now.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let url = RemoteUrl::from_path(Path::new(&format!("sftp://u@127.0.0.1:{port}/"))).unwrap();
    let started = std::time::Instant::now();
    assert!(matches!(hub.list(&url), Err(RemoteError::Unreachable(_))));
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    let bad = RemoteUrl::from_path(Path::new("sftp://u@arke-test.invalid/")).unwrap();
    assert!(matches!(hub.list(&bad), Err(RemoteError::NoSuchHost(_))));
}

/// WebDAV through the real WinHTTP transport against the local test server.
#[cfg(windows)]
#[test]
fn browses_and_changes_a_webdav_server_over_winhttp() {
    let (root, _root) = temp_dir("dav-root");
    let (cache, _cache) = temp_dir("dav-cache");
    std::fs::create_dir(root.join("My Docs")).unwrap();
    std::fs::write(root.join("My Docs").join("報告 #1.txt"), b"dav says hi").unwrap();
    let port = crate::testing_dav::serve_dav(root.clone());
    let hub = Remotes::new(RemotesConfig {
        known_hosts: None,
        cache_dir: cache,
        secrets: Arc::new(crate::creds::NoSecrets),
        transport: Arc::new(crate::http::WinHttp::new().unwrap()),
        portable: Arc::new(crate::mtp::NoDevices),
    });
    let anonymous = RemoteUrl::from_path(Path::new(&format!("http://127.0.0.1:{port}/"))).unwrap();
    assert!(matches!(hub.list(&anonymous), Err(RemoteError::NeedsLogin)));
    let url = RemoteUrl::from_path(Path::new(&format!("http://{USER}@127.0.0.1:{port}/"))).unwrap();
    assert!(matches!(
        hub.sign_in(&url, Some("nope".into()), false),
        Err(RemoteError::LoginFailed)
    ));
    hub.sign_in(&url, Some(PASSWORD.into()), false).unwrap();
    let names: Vec<_> = hub
        .list(&url)
        .unwrap()
        .into_iter()
        .map(|e| (e.name.to_string(), e.kind))
        .collect();
    assert_eq!(names, [("My Docs".to_owned(), EntryKind::Dir)]);
    let docs = url.join("My Docs");
    let file = docs.join("報告 #1.txt");
    assert_eq!(hub.stat(&file).unwrap().size, 11);
    assert_eq!(hub.read_head(&file, 3).unwrap(), b"dav");
    let local = hub.fetch(&file, u64::MAX).unwrap();
    assert_eq!(std::fs::read(local).unwrap(), b"dav says hi");

    let mut data: &[u8] = b"put me";
    hub.upload_file(
        Path::new("x"),
        &docs.join("new.txt"),
        &mut data,
        6,
        &NoProgress,
    )
    .unwrap();
    assert_eq!(
        std::fs::read(root.join("My Docs").join("new.txt")).unwrap(),
        b"put me"
    );
    hub.mkdir(&url.join("Sub")).unwrap();
    assert!(matches!(
        hub.mkdir(&url.join("Sub")),
        Err(RemoteError::Exists)
    ));
    assert!(matches!(
        hub.rename(&docs.join("new.txt"), &file),
        Err(RemoteError::Exists)
    ));
    hub.rename(&docs.join("new.txt"), &url.join("Sub/moved.txt"))
        .unwrap();
    assert!(root.join("Sub").join("moved.txt").is_file());
    hub.delete(&url.join("Sub"), &NoProgress).unwrap();
    assert!(!root.join("Sub").exists());
}

/// A WebDAV server that hands its downloads to another server (#381, #1404), through the real
/// WinHTTP transport: the download stops at the other server until it is allowed for the
/// location, then comes from there, and the sign-in never goes along.
#[cfg(windows)]
#[test]
fn a_download_sent_to_another_server_waits_to_be_allowed_over_winhttp() {
    use crate::testing_dav::{DavOptions, serve_dav_with};
    let (root, _root) = temp_dir("dav-front");
    let (blobs, _blobs) = temp_dir("dav-blobs");
    let (cache, _cache) = temp_dir("dav-hop-cache");
    std::fs::write(root.join("a.txt"), b"front copy!!").unwrap();
    std::fs::write(blobs.join("a.txt"), b"from the cdn").unwrap();
    let cdn = DavOptions {
        open: true,
        ..DavOptions::default()
    };
    let cdn_saw_auth = Arc::clone(&cdn.saw_auth);
    let cdn_port = serve_dav_with(blobs, cdn);
    // "localhost" is another server than "127.0.0.1", as a cloud drive's download host is.
    let other = format!("http://localhost:{cdn_port}");
    let front_port = serve_dav_with(
        root,
        DavOptions {
            redirect_gets: Some(other.clone()),
            ..DavOptions::default()
        },
    );
    let hub = Remotes::new(RemotesConfig {
        known_hosts: None,
        cache_dir: cache,
        secrets: Arc::new(crate::creds::NoSecrets),
        transport: Arc::new(crate::http::WinHttp::new().unwrap()),
        portable: Arc::new(crate::mtp::NoDevices),
    });
    let url =
        RemoteUrl::from_path(Path::new(&format!("http://{USER}@127.0.0.1:{front_port}/"))).unwrap();
    hub.sign_in(&url, Some(PASSWORD.into()), false).unwrap();
    let file = url.join("a.txt");
    match hub.fetch(&file, u64::MAX) {
        Err(RemoteError::Elsewhere(server)) => assert_eq!(server, other),
        other => panic!("expected the other server to be asked about, got {other:?}"),
    }
    hub.set_redirect_allowed(&file, &other, true);
    let local = hub.fetch(&file, u64::MAX).unwrap();
    assert_eq!(std::fs::read(local).unwrap(), b"from the cdn");
    assert!(
        !cdn_saw_auth.load(std::sync::atomic::Ordering::SeqCst),
        "the sign-in went to the other server"
    );
}

/// The names and sizes of a folder's items, in order.
#[cfg(windows)]
fn listed(hub: &Remotes, at: &RemoteUrl) -> Vec<(String, u64)> {
    let mut items: Vec<(String, u64)> = hub
        .list(at)
        .unwrap()
        .into_iter()
        .map(|e| (e.name.to_string(), e.size))
        .collect();
    items.sort();
    items
}

/// Cancels once `0` bytes are left of it.
#[cfg(windows)]
struct CancelAfter(std::cell::Cell<u64>);

#[cfg(windows)]
impl TransferSink for CancelAfter {
    fn cancelled(&self) -> bool {
        self.0.get() == 0
    }
    fn add_bytes(&self, n: u64) {
        self.0.set(self.0.get().saturating_sub(n));
    }
}

/// Prints what Tetra logs, with the time since the first line.
#[cfg(windows)]
struct Printed(std::time::Instant);

#[cfg(windows)]
#[expect(clippy::print_stdout, reason = "a log for a test run by hand")]
impl log::Log for Printed {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, record: &log::Record<'_>) {
        println!("     {:6} {}", self.0.elapsed().as_millis(), record.args());
    }
    fn flush(&self) {}
}

/// A big folder of a real phone is listed, again and again, and the phone still takes a change
/// after it: `ARKE_TEST_PHONE` is that folder, as for [`a_real_phone_takes_every_change`]. One
/// folder of its own is made there and deleted.
#[cfg(windows)]
#[test]
#[ignore = "needs a phone plugged in; run by hand"]
#[expect(clippy::print_stdout, reason = "the result")]
fn a_real_phone_lists_a_big_folder_and_goes_on() {
    let given = std::env::var("ARKE_TEST_PHONE").unwrap();
    let (name, folder) = given.split_once('/').unwrap();
    let (cache, _cache) = temp_dir("phone-list");
    log::set_logger(Box::leak(Box::new(Printed(std::time::Instant::now())))).unwrap();
    log::set_max_level(log::LevelFilter::Debug);
    let hub = Remotes::new(RemotesConfig {
        known_hosts: None,
        cache_dir: cache,
        secrets: Arc::new(crate::creds::NoSecrets),
        transport: Arc::new(NoHttp),
        portable: Arc::new(crate::wpd::Wpd::new()),
    });
    let devices = hub.portable_devices().unwrap();
    let device = devices.iter().find(|d| d.name == name).unwrap();
    let home = RemoteUrl::from_path(Path::new(&format!("mtp://{}/{folder}", device.key))).unwrap();
    let timed = |what: &str, run: &dyn Fn() -> crate::RemoteResult<String>| {
        let started = std::time::Instant::now();
        let said = run();
        println!("{what}: {said:?} ({} ms)", started.elapsed().as_millis());
        said.unwrap();
    };
    let count = |url: &RemoteUrl| hub.list(url).map(|entries| entries.len().to_string());
    let mine = home.join(&format!("tetra-live-{}", std::process::id()));
    timed("list", &|| count(&home));
    timed("list again", &|| count(&home));
    timed("make a folder", &|| {
        hub.mkdir(&mine).map(|()| String::new())
    });
    timed("list it", &|| count(&mine));
    timed("delete it", &|| {
        hub.delete(&mine, &NoProgress).map(|()| String::new())
    });
    timed("list once more", &|| count(&home));
}

/// A real phone taken away while a big file is written to it, as a pulled cable does: Windows
/// restarts its USB device (`ARKE_TEST_PHONE_ID`, as `pnputil` names it; needs an administrator).
/// What is left of the file is removed, or the error names it; once the phone is back, nothing of
/// it is there. The folder of its own is deleted at the end.
#[cfg(windows)]
#[test]
#[ignore = "needs a phone plugged in and an administrator; run by hand"]
#[expect(clippy::print_stdout, reason = "the result")]
fn a_real_phone_pulled_halfway_keeps_no_part() {
    let given = std::env::var("ARKE_TEST_PHONE").unwrap();
    let usb = std::env::var("ARKE_TEST_PHONE_ID").unwrap();
    let (name, folder) = given.split_once('/').unwrap();
    let (cache, _cache) = temp_dir("phone-pull");
    log::set_logger(Box::leak(Box::new(Printed(std::time::Instant::now())))).unwrap();
    log::set_max_level(log::LevelFilter::Info);
    let hub = Remotes::new(RemotesConfig {
        known_hosts: None,
        cache_dir: cache,
        secrets: Arc::new(crate::creds::NoSecrets),
        transport: Arc::new(NoHttp),
        portable: Arc::new(crate::wpd::Wpd::new()),
    });
    let device = hub
        .portable_devices()
        .unwrap()
        .into_iter()
        .find(|d| d.name == name)
        .unwrap();
    let home = RemoteUrl::from_path(Path::new(&format!("mtp://{}/{folder}", device.key))).unwrap();
    let mine = home.join(&format!("tetra-live-{}", std::process::id()));
    hub.mkdir(&mine).unwrap();
    let big = vec![5u8; 600 * 1024 * 1024];
    let file = mine.join("big.bin");
    let pull = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let out = std::process::Command::new("pnputil")
            .args(["/restart-device", &usb])
            .output();
        println!("pulled: {:?}", out.map(|o| o.status));
    });
    let started = std::time::Instant::now();
    let written = hub.upload_file(
        Path::new("big.bin"),
        &file,
        &mut &big[..],
        big.len() as u64,
        &NoProgress,
    );
    println!(
        "write: {written:?} after {} ms",
        started.elapsed().as_millis()
    );
    pull.join().unwrap();
    assert!(written.is_err(), "the write went through");
    // Back: Windows lists it again within some seconds.
    let back = (0..30).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_secs(1));
        hub.list(&mine).ok()
    });
    println!("after it came back: {back:?}");
    let left = back.unwrap();
    hub.delete(&mine, &NoProgress).unwrap();
    assert!(
        left.is_empty(),
        "left on the phone: {:?}, said {written:?}",
        left.iter().map(|e| (&e.name, e.size)).collect::<Vec<_>>()
    );
}

/// #737: everything Tetra does on a phone, on a real one. `ARKE_TEST_PHONE` is the folder on it to
/// work in, by the names the phone shows (`Pixel 7/Internal shared storage/Download`). It makes
/// one folder of its own there, changes nothing else, and deletes the folder at the end, also
/// when a step failed. Each step is printed, and all that went wrong is told at the end.
#[cfg(windows)]
#[test]
#[ignore = "needs a phone plugged in; run by hand"]
#[expect(clippy::print_stdout, reason = "the result")]
#[expect(clippy::too_many_lines, reason = "one step after the other")]
fn a_real_phone_takes_every_change() {
    let given = std::env::var("ARKE_TEST_PHONE").unwrap();
    let (name, folder) = given.split_once('/').unwrap();
    let (cache, _cache) = temp_dir("phone");
    log::set_logger(Box::leak(Box::new(Printed(std::time::Instant::now())))).unwrap();
    log::set_max_level(log::LevelFilter::Debug);
    let hub = Remotes::new(RemotesConfig {
        known_hosts: None,
        cache_dir: cache.clone(),
        secrets: Arc::new(crate::creds::NoSecrets),
        transport: Arc::new(NoHttp),
        portable: Arc::new(crate::wpd::Wpd::new()),
    });
    let device = hub
        .portable_devices()
        .unwrap()
        .into_iter()
        .find(|d| d.name == name)
        .unwrap();
    let home = RemoteUrl::from_path(Path::new(&format!("mtp://{}/{folder}", device.key))).unwrap();
    println!("access: {:?}", hub.ask_phone_access(&home));
    for entry in hub.list(&home).unwrap() {
        // Left by a run that was cut off.
        if entry.name.starts_with("tetra-live-")
            || entry.name.starts_with("arke-live-")
            || entry.name.starts_with("arke-step-")
        {
            let gone = hub.delete(&home.join(&entry.name), &NoProgress);
            println!("an earlier run's {}: {gone:?}", entry.name);
        }
    }
    let mine = home.join(&format!("tetra-live-{}", std::process::id()));
    hub.mkdir(&mine).unwrap();

    let wrong = std::cell::RefCell::new(Vec::new());
    let step = |what: &str, right: bool, said: String, took: std::time::Duration| {
        println!(
            "{} {what}: {said} ({} ms)",
            if right { "ok  " } else { "FAIL" },
            took.as_millis()
        );
        if !right {
            wrong.borrow_mut().push(format!("{what}: {said}"));
        }
    };
    let does = |what: &str, run: &dyn Fn() -> crate::RemoteResult<()>| {
        let start = std::time::Instant::now();
        let result = run();
        step(what, result.is_ok(), format!("{result:?}"), start.elapsed());
    };
    let refuses = |what: &str, run: &dyn Fn() -> crate::RemoteResult<()>| {
        let start = std::time::Instant::now();
        let result = run();
        step(
            what,
            matches!(result, Err(RemoteError::Exists)),
            format!("{result:?}"),
            start.elapsed(),
        );
    };
    let holds = |what: &str, folder: &RemoteUrl, names: &[&str]| {
        let start = std::time::Instant::now();
        let mut there: Vec<String> = match hub.list(folder) {
            Ok(entries) => entries.iter().map(|e| e.name.to_string()).collect(),
            Err(err) => vec![format!("{err:?}")],
        };
        there.sort();
        step(what, there == names, format!("{there:?}"), start.elapsed());
    };
    let write = |url: &RemoteUrl, bytes: &[u8], sink: &dyn TransferSink| {
        hub.upload_file(
            Path::new("a"),
            url,
            &mut &bytes[..],
            bytes.len() as u64,
            sink,
        )
    };

    let a = mine.join("a.txt");
    let sub = mine.join("sub");
    let big = vec![7u8; 24 * 1024 * 1024];
    does("write a file", &|| write(&a, b"hello phone", &NoProgress));
    does("make an empty file", &|| {
        hub.create_empty(&mine.join("empty.txt"))
    });
    does("make a folder", &|| hub.mkdir(&sub));
    does("write 24 MB", &|| {
        write(&mine.join("big.bin"), &big, &NoProgress)
    });
    does("write a name with Chinese characters", &|| {
        write(&mine.join("報告 (1).txt"), b"x", &NoProgress)
    });
    refuses("write over a taken name", &|| write(&a, b"no", &NoProgress));
    refuses("make a folder that is there", &|| hub.mkdir(&sub));
    let cancelled = write(
        &mine.join("gone.bin"),
        &big,
        &CancelAfter(std::cell::Cell::new(4 * 1024 * 1024)),
    );
    step(
        "cancel a write",
        matches!(cancelled, Err(RemoteError::Cancelled)),
        format!("{cancelled:?}"),
        std::time::Duration::ZERO,
    );
    let all = ["a.txt", "big.bin", "empty.txt", "sub", "報告 (1).txt"];
    holds("listed after writing", &mine, &all);
    hub.disconnect(&mine);
    holds("listed again, asked anew", &mine, &all);
    let dest = cache.join("back.bin");
    does("read the 24 MB back", &|| {
        hub.download_file(&mine.join("big.bin"), &dest, &NoProgress)
    });
    step(
        "it is the same",
        std::fs::read(&dest).is_ok_and(|b| b == big),
        String::new(),
        std::time::Duration::ZERO,
    );
    does("rename a file", &|| hub.rename(&a, &mine.join("b.txt")));
    does("rename a folder", &|| hub.rename(&sub, &mine.join("inner")));
    let now = hub.list(&mine).unwrap();
    let named = |new: &str, old: &str| {
        let name = if now.iter().any(|e| &*e.name == new) {
            new
        } else {
            old
        };
        mine.join(name)
    };
    let (b, inner) = (named("b.txt", "a.txt"), named("inner", "sub"));
    let name = b.name().unwrap().to_owned();
    does("copy into a folder", &|| {
        // As the shell does it: by way of the PC.
        let here = cache.join("copied.txt");
        hub.download_file(&b, &here, &NoProgress)?;
        write(&inner.join(&name), &std::fs::read(&here)?, &NoProgress)
    });
    holds("the copy is there", &inner, &[&name]);
    refuses("move onto a taken name", &|| {
        hub.rename(&b, &inner.join(&name))
    });
    does("delete the copy", &|| {
        hub.delete(&inner.join(&name), &NoProgress)
    });
    does("move into a folder", &|| hub.rename(&b, &inner.join(&name)));
    holds("it moved", &inner, &[&name]);
    does("move back under another name", &|| {
        hub.rename(&inner.join(&name), &mine.join("c.txt"))
    });
    does("move a folder into another", &|| {
        hub.mkdir(&mine.join("outer"))?;
        hub.rename(
            &inner,
            &mine.join(&format!("outer/{}", inner.name().unwrap())),
        )
    });
    println!("left: {:?}", listed(&hub, &mine));
    does("delete the folder with all in it", &|| {
        hub.delete(&mine, &NoProgress)
    });
    let left = hub.stat(&mine);
    step(
        "nothing stays",
        matches!(left, Err(RemoteError::NotFound)),
        format!("{:?}", left.map(|e| e.name)),
        std::time::Duration::ZERO,
    );
    let wrong = wrong.into_inner();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
