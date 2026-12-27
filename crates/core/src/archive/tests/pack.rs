//! Making archives ([`pack`], [`pack_single`]): every format and level round-trips, passwords
//! protect zip and 7z, split volumes read back as one archive, and [`verify`] catches damage.
//!
//! The password tests are not run on Windows: a test process that writes encrypted files is
//! what anti-ransomware tools quarantine there (see `formats.rs`). They run everywhere else,
//! and the protected fixtures made by 7-Zip cover reading on Windows.

use super::tree::{paths, tree_of};
use super::*;

/// What is packed: a folder with a subfolder, an empty folder, an empty file, a name outside
/// ASCII, and a body that compresses.
fn sample(sb: &Sandbox) -> PathBuf {
    let src = sb.0.join("project");
    fs::create_dir_all(src.join("sub")).unwrap();
    fs::create_dir_all(src.join("empty")).unwrap();
    fs::write(src.join("a.txt"), body()).unwrap();
    fs::write(src.join("sub").join("中文.md"), "# Title\n").unwrap();
    fs::write(src.join("zero.bin"), b"").unwrap();
    src
}

fn body() -> Vec<u8> {
    b"Arke packs this and reads it back unchanged. ".repeat(400)
}

fn pack_opts(cancel: &AtomicBool) -> PackOptions<'_> {
    PackOptions {
        cancel,
        progress: &|_| {},
        local_time: &fixed_local_time,
        level: CompressionLevel::Normal,
        password: None,
        encrypt_names: false,
        workers: 1,
        split_size: None,
        verify: false,
    }
}

fn packed(
    sb: &Sandbox,
    src: &Path,
    name: &str,
    kind: ArchiveKind,
    opts: &PackOptions<'_>,
) -> PathBuf {
    let dest = sb.0.join(name);
    let summary = pack(&[src.to_path_buf()], &dest, kind, opts)
        .unwrap_or_else(|e| panic!("pack {name}: {e:?}"));
    assert!(!summary.cancelled, "{name}");
    assert_eq!((summary.files, summary.dirs), (3, 3), "{name}: {summary:?}");
    assert!(summary.skipped.is_empty(), "{name}: {summary:?}");
    dest
}

/// Extracts `archive` and checks the sample came back whole.
fn round_trip(sb: &Sandbox, archive: &Path, kind: ArchiveKind, tag: &str) {
    let out = sb.0.join(format!("out-{tag}"));
    let cancel = AtomicBool::new(false);
    let summary = extract(archive, &out, kind, &opts(&cancel, &|_| {}))
        .unwrap_or_else(|e| panic!("extract {tag}: {e:?}"));
    assert_eq!((summary.files, summary.dirs), (3, 3), "{tag}: {summary:?}");
    assert_eq!(
        fs::read(out.join("project/a.txt")).unwrap(),
        body(),
        "{tag}"
    );
    assert_eq!(
        fs::read_to_string(out.join("project/sub/中文.md")).unwrap(),
        "# Title\n",
        "{tag}"
    );
    assert_eq!(
        fs::read(out.join("project/zero.bin")).unwrap(),
        b"",
        "{tag}"
    );
    assert!(out.join("project/empty").is_dir(), "{tag}");
}

const KINDS: [(ArchiveKind, &str); 9] = [
    (ArchiveKind::Zip, "x.zip"),
    (ArchiveKind::SevenZip, "x.7z"),
    (ArchiveKind::Tar, "x.tar"),
    (ArchiveKind::TarGz, "x.tar.gz"),
    (ArchiveKind::TarXz, "x.tar.xz"),
    (ArchiveKind::TarBz2, "x.tar.bz2"),
    (ArchiveKind::TarZst, "x.tar.zst"),
    (ArchiveKind::TarLz4, "x.tar.lz4"),
    (ArchiveKind::TarBr, "x.tar.br"),
];

#[test]
fn every_format_and_level_round_trips() {
    let sb = Sandbox::new("pack-all");
    let src = sample(&sb);
    for (kind, name) in KINDS {
        for level in [
            CompressionLevel::Store,
            CompressionLevel::Fast,
            CompressionLevel::Normal,
            CompressionLevel::Max,
        ] {
            let cancel = AtomicBool::new(false);
            let popts = PackOptions {
                level,
                verify: true,
                ..pack_opts(&cancel)
            };
            let dest = packed(&sb, &src, &format!("{level:?}-{name}"), kind, &popts);
            round_trip(&sb, &dest, kind, &format!("{level:?}-{name}"));
            // The tree and the listing see the same archive.
            let listing = list_path(kind, &dest, 100, &fake_big5).unwrap();
            assert_eq!((listing.files, listing.dirs), (3, 3), "{level:?} {name}");
            assert!(listing.complete, "{level:?} {name}");
        }
        let tree = tree_of(&sb.0.join(format!("Normal-{name}")));
        assert_eq!(
            paths(&tree),
            [
                "project/",
                "project/a.txt",
                "project/empty/",
                "project/sub/",
                "project/sub/中文.md",
                "project/zero.bin",
            ],
            "{name}"
        );
    }
}

#[test]
fn levels_change_the_size() {
    let sb = Sandbox::new("pack-levels");
    let src = sample(&sb);
    for (kind, name) in KINDS {
        if kind == ArchiveKind::Tar {
            continue;
        }
        let size = |level| {
            let cancel = AtomicBool::new(false);
            let popts = PackOptions {
                level,
                ..pack_opts(&cancel)
            };
            let dest = packed(&sb, &src, &format!("{level:?}-{name}"), kind, &popts);
            fs::metadata(dest).unwrap().len()
        };
        let (store, normal) = (
            size(CompressionLevel::Store),
            size(CompressionLevel::Normal),
        );
        // bzip2 has no stored mode: Store and Fast are both level 1, and this small repeating
        // sample can come out the same size at Normal (level 6). xz's preset 0 still
        // compresses, so Store can match Normal on it too. LZ4 has no levels either:
        // Store/Fast write independent 64 KiB blocks, Normal linked 1 MiB blocks, and the
        // same sample can land on the same size. The other codecs do shrink Store to Normal.
        if matches!(
            kind,
            ArchiveKind::TarBz2 | ArchiveKind::TarLz4 | ArchiveKind::TarXz
        ) {
            assert!(store >= normal, "{name}: stored {store} vs normal {normal}");
        } else {
            assert!(store > normal, "{name}: stored {store} vs normal {normal}");
        }
    }
}

#[test]
fn rar_and_tar_passwords_are_refused() {
    let sb = Sandbox::new("pack-refused");
    let src = sample(&sb);
    let cancel = AtomicBool::new(false);
    let err = pack(
        std::slice::from_ref(&src),
        &sb.0.join("x.rar"),
        ArchiveKind::Rar,
        &pack_opts(&cancel),
    )
    .unwrap_err();
    assert!(
        matches!(err, ArchiveError::PackUnsupported { .. }),
        "{err:?}"
    );
    let popts = PackOptions {
        password: Some("secret"),
        ..pack_opts(&cancel)
    };
    let err = pack(&[src], &sb.0.join("x.tar.gz"), ArchiveKind::TarGz, &popts).unwrap_err();
    assert!(
        matches!(err, ArchiveError::PackPasswordUnsupported { .. }),
        "{err:?}"
    );
    assert!(!sb.0.join("x.rar").exists() && !sb.0.join("x.tar.gz").exists());
}

#[cfg(not(windows))]
#[test]
fn zip_and_7z_passwords_protect() {
    let sb = Sandbox::new("pack-password");
    let src = sample(&sb);
    for (kind, name, encrypt_names) in [
        (ArchiveKind::Zip, "x.zip", false),
        (ArchiveKind::SevenZip, "names.7z", true),
        (ArchiveKind::SevenZip, "plain-names.7z", false),
    ] {
        let cancel = AtomicBool::new(false);
        let popts = PackOptions {
            password: Some("secret"),
            encrypt_names,
            verify: true,
            ..pack_opts(&cancel)
        };
        let dest = packed(&sb, &src, name, kind, &popts);
        let extract_with = |password| {
            let cancel = AtomicBool::new(false);
            let options = ExtractOptions {
                password,
                ..opts(&cancel, &|_| {})
            };
            extract(&dest, &sb.0.join(format!("out-{name}")), kind, &options)
        };
        // Names: a zip's always list, a 7z's only when they weren't encrypted.
        let listing = list_path(kind, &dest, 100, &fake_big5);
        if encrypt_names {
            assert!(matches!(listing, Err(ArchiveError::Encrypted)), "{name}");
        } else {
            assert_eq!(listing.unwrap().files, 3, "{name}");
        }
        assert!(
            matches!(extract_with(None), Err(ArchiveError::Encrypted)),
            "{name}"
        );
        assert!(
            matches!(
                extract_with(Some("wrong")),
                Err(ArchiveError::WrongPassword)
            ),
            "{name}"
        );
        extract_with(Some("secret")).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(
            fs::read(sb.0.join(format!("out-{name}/project/a.txt"))).unwrap(),
            body(),
            "{name}"
        );
        // Verifying needs the password too, and takes it.
        let cancel = AtomicBool::new(false);
        let verify_opts = |password| VerifyOptions {
            cancel: &cancel,
            progress: &|_| {},
            decode_legacy: &fake_big5,
            local_time: &fixed_local_time,
            password,
            workers: 1,
        };
        assert!(matches!(
            verify(&dest, kind, &verify_opts(None)),
            Err(ArchiveError::Encrypted)
        ));
        let summary = verify(&dest, kind, &verify_opts(Some("secret"))).unwrap();
        assert_eq!(summary.files, 3, "{name}");
    }
}

#[test]
fn a_7z_of_many_files_packs_in_parallel() {
    let sb = Sandbox::new("pack-7z-parallel");
    let src = sb.0.join("many");
    fs::create_dir_all(&src).unwrap();
    // More entries than one block holds, so several blocks are prepared side by side.
    for i in 0..600 {
        fs::write(src.join(format!("f{i:03}.txt")), body()).unwrap();
    }
    for workers in [1, 4] {
        let cancel = AtomicBool::new(false);
        let popts = PackOptions {
            workers,
            verify: true,
            ..pack_opts(&cancel)
        };
        let dest = sb.0.join(format!("many-{workers}.7z"));
        let summary = pack(
            std::slice::from_ref(&src),
            &dest,
            ArchiveKind::SevenZip,
            &popts,
        )
        .unwrap();
        assert_eq!(summary.files, 600, "workers {workers}");
        let out = sb.0.join(format!("out-{workers}"));
        let cancel = AtomicBool::new(false);
        let extracted =
            extract(&dest, &out, ArchiveKind::SevenZip, &opts(&cancel, &|_| {})).unwrap();
        assert_eq!(extracted.files, 600, "workers {workers}");
        assert_eq!(fs::read(out.join("many/f599.txt")).unwrap(), body());
    }
}

#[test]
fn split_volumes_read_back_as_one_archive() {
    let sb = Sandbox::new("pack-split");
    let src = sample(&sb);
    for (kind, name) in [(ArchiveKind::Zip, "x.zip"), (ArchiveKind::SevenZip, "x.7z")] {
        let cancel = AtomicBool::new(false);
        let popts = PackOptions {
            // Stored, so the archive is big enough to cut several times.
            level: CompressionLevel::Store,
            split_size: Some(4096),
            verify: true,
            ..pack_opts(&cancel)
        };
        let dest = sb.0.join(name);
        let summary = pack(std::slice::from_ref(&src), &dest, kind, &popts).unwrap();
        assert!(!dest.exists(), "{name}: the destination itself is not made");
        assert!(summary.volumes.len() > 2, "{name}: {:?}", summary.volumes);
        for (index, volume) in summary.volumes.iter().enumerate() {
            assert_eq!(
                volume.file_name().unwrap().to_string_lossy(),
                format!("{name}.{:03}", index + 1),
                "{name}"
            );
            assert!(fs::metadata(volume).unwrap().len() <= 4096, "{name}");
        }
        let first = &summary.volumes[0];
        assert_eq!(
            archive_kind(&first.file_name().unwrap().to_string_lossy()),
            Some(kind),
            "{name}"
        );
        round_trip(&sb, first, kind, &format!("split-{name}"));
        let listing = list_path(kind, first, 100, &fake_big5).unwrap();
        assert_eq!(listing.files, 3, "{name}");
        assert_eq!(paths(&tree_of(first)).len(), 6, "{name}");
        // Verifying the set from its first volume.
        let cancel = AtomicBool::new(false);
        let summary = verify(
            first,
            kind,
            &VerifyOptions {
                cancel: &cancel,
                progress: &|_| {},
                decode_legacy: &fake_big5,
                local_time: &fixed_local_time,
                password: None,
                workers: 1,
            },
        )
        .unwrap();
        assert_eq!(summary.files, 3, "{name}");
    }
    // The tar family is not cut; a set already made is still read (below).
    for (kind, name) in [
        (ArchiveKind::Tar, "x.tar"),
        (ArchiveKind::TarGz, "x.tar.gz"),
        (ArchiveKind::TarXz, "x.tar.xz"),
        (ArchiveKind::TarBz2, "x.tar.bz2"),
        (ArchiveKind::TarZst, "x.tar.zst"),
        (ArchiveKind::TarLz4, "x.tar.lz4"),
        (ArchiveKind::TarBr, "x.tar.br"),
    ] {
        let cancel = AtomicBool::new(false);
        let popts = PackOptions {
            split_size: Some(4096),
            ..pack_opts(&cancel)
        };
        let dest = sb.0.join(name);
        let err = pack(std::slice::from_ref(&src), &dest, kind, &popts).unwrap_err();
        assert!(
            matches!(err, ArchiveError::PackSplitUnsupported { .. }),
            "{name}: {err:?}"
        );
        assert!(!dest.exists(), "{name}");
        assert!(!sb.0.join(format!("{name}.001")).exists(), "{name}");
    }
    // A tar.gz cut by hand still reads as one archive from its first volume.
    let cancel = AtomicBool::new(false);
    let store = PackOptions {
        level: CompressionLevel::Store,
        ..pack_opts(&cancel)
    };
    let dest = packed(&sb, &src, "hand.tar.gz", ArchiveKind::TarGz, &store);
    let bytes = fs::read(&dest).unwrap();
    fs::remove_file(&dest).unwrap();
    let mut first = PathBuf::new();
    for (index, part) in bytes.chunks(4096).enumerate() {
        let volume = sb.0.join(format!("hand.tar.gz.{:03}", index + 1));
        fs::write(&volume, part).unwrap();
        if index == 0 {
            first = volume;
        }
    }
    assert!(bytes.len() > 4096, "the stored tar.gz is big enough to cut");
    round_trip(&sb, &first, ArchiveKind::TarGz, "hand-split-tar-gz");
}

#[test]
fn a_split_that_fits_is_one_volume_and_never_overwrites() {
    let sb = Sandbox::new("pack-split-one");
    let src = sample(&sb);
    let cancel = AtomicBool::new(false);
    let popts = PackOptions {
        split_size: Some(1 << 30),
        ..pack_opts(&cancel)
    };
    let dest = sb.0.join("x.zip");
    let summary = pack(std::slice::from_ref(&src), &dest, ArchiveKind::Zip, &popts).unwrap();
    assert_eq!(summary.volumes, [sb.0.join("x.zip.001")]);
    // Again: the volume that is there is never overwritten.
    let err = pack(&[src], &dest, ArchiveKind::Zip, &popts).unwrap_err();
    assert!(matches!(err, ArchiveError::Exists { .. }), "{err:?}");
}

#[test]
fn verify_catches_damage() {
    let sb = Sandbox::new("pack-verify");
    let src = sample(&sb);
    let cancel = AtomicBool::new(false);
    let verify_opts = VerifyOptions {
        cancel: &cancel,
        progress: &|_| {},
        decode_legacy: &fake_big5,
        local_time: &fixed_local_time,
        password: None,
        workers: 1,
    };
    // A stored zip with one byte of a file flipped: its CRC-32 says so.
    let popts = PackOptions {
        level: CompressionLevel::Store,
        ..pack_opts(&cancel)
    };
    let dest = packed(&sb, &src, "x.zip", ArchiveKind::Zip, &popts);
    let summary = verify(&dest, ArchiveKind::Zip, &verify_opts).unwrap();
    assert_eq!(summary.files, 3);
    assert!(summary.bytes > body().len() as u64);
    let mut bytes = fs::read(&dest).unwrap();
    let at = bytes
        .windows(16)
        .position(|w| w == &body()[..16])
        .expect("the stored body is in the zip");
    bytes[at] ^= 0xff;
    fs::write(&dest, bytes).unwrap();
    assert!(verify(&dest, ArchiveKind::Zip, &verify_opts).is_err());
    // A tar.gz whose gzip CRC is wrong: only reading the stream to its end finds it.
    let dest = packed(
        &sb,
        &src,
        "x.tar.gz",
        ArchiveKind::TarGz,
        &pack_opts(&cancel),
    );
    let mut bytes = fs::read(&dest).unwrap();
    let len = bytes.len();
    bytes[len - 8] ^= 0xff;
    fs::write(&dest, bytes).unwrap();
    assert!(verify(&dest, ArchiveKind::TarGz, &verify_opts).is_err());
}

#[test]
fn aliases_are_recognized() {
    for (name, kind) in [
        ("comic.cbz", ArchiveKind::Zip),
        ("book.epub", ArchiveKind::Zip),
        ("app.jar", ArchiveKind::Zip),
        ("app.apk", ArchiveKind::Zip),
        ("app.ipa", ArchiveKind::Zip),
        ("ext.xpi", ArchiveKind::Zip),
        ("ext.vsix", ArchiveKind::Zip),
        ("comic.cbt", ArchiveKind::Tar),
        ("comic.cb7", ArchiveKind::SevenZip),
        ("comic.cbr", ArchiveKind::Rar),
        ("x.tar.lz4", ArchiveKind::TarLz4),
        ("x.tar.br", ArchiveKind::TarBr),
        ("x.tar.zstd", ArchiveKind::TarZst),
        ("x.tar.gz.001", ArchiveKind::TarGz),
        ("x.7z.002", ArchiveKind::SevenZip),
    ] {
        // Later volumes aren't offered on their own.
        let expected = (!name.ends_with(".002")).then_some(kind);
        assert_eq!(archive_kind(name), expected, "{name}");
    }
    assert_eq!(folder_name_for("comic.cbz"), "comic");
    assert_eq!(folder_name_for("x.tar.lz4"), "x");
    assert_eq!(folder_name_for("x.tar.gz.001"), "x");
    // A zip by another name is never changed in place; a plain zip may be.
    assert_eq!(
        Unchangeable::by_name("book.epub"),
        Some(Unchangeable::Format)
    );
    assert_eq!(Unchangeable::by_name("x.zip"), None);
    assert_eq!(
        Unchangeable::by_name("x.zip.001"),
        Some(Unchangeable::Split)
    );
    // First bytes: LZ4 frame and legacy, a zstd skippable frame.
    assert_eq!(
        kind_by_head(&[0x04, 0x22, 0x4d, 0x18]),
        Some(ArchiveKind::TarLz4)
    );
    assert_eq!(
        kind_by_head(&[0x02, 0x21, 0x4c, 0x18]),
        Some(ArchiveKind::TarLz4)
    );
    assert_eq!(
        kind_by_head(&0x184d_2a50_u32.to_le_bytes()),
        Some(ArchiveKind::TarZst)
    );
}

#[test]
fn cancelling_and_existing_destinations_leave_nothing() {
    let sb = Sandbox::new("pack-cancel");
    let src = sample(&sb);
    let cancel = AtomicBool::new(true);
    let dest = sb.0.join("x.tar.xz");
    let summary = pack(
        std::slice::from_ref(&src),
        &dest,
        ArchiveKind::TarXz,
        &pack_opts(&cancel),
    )
    .unwrap();
    assert!(summary.cancelled);
    assert!(!dest.exists());
    assert_eq!(
        fs::read_dir(&sb.0).unwrap().count(),
        1,
        "no partial is left"
    );
    let cancel = AtomicBool::new(false);
    fs::write(&dest, b"here").unwrap();
    let err = pack(&[src], &dest, ArchiveKind::TarXz, &pack_opts(&cancel)).unwrap_err();
    assert!(matches!(err, ArchiveError::Exists { .. }), "{err:?}");
    assert_eq!(fs::read(&dest).unwrap(), b"here");
}

#[test]
fn one_file_codecs_round_trip() {
    let sb = Sandbox::new("pack-single");
    let source = sb.0.join("notes.txt");
    fs::write(&source, body()).unwrap();
    for (kind, name) in [
        (SingleKind::Gzip, "notes.txt.gz"),
        (SingleKind::Bzip2, "notes.txt.bz2"),
        (SingleKind::Xz, "notes.txt.xz"),
        (SingleKind::Zstd, "notes.txt.zst"),
        (SingleKind::Lz4, "notes.txt.lz4"),
        (SingleKind::Brotli, "notes.txt.br"),
    ] {
        assert_eq!(single_kind(name), Some(kind), "{name}");
        for level in [
            CompressionLevel::Store,
            CompressionLevel::Normal,
            CompressionLevel::Max,
        ] {
            let cancel = AtomicBool::new(false);
            let popts = PackOptions {
                level,
                verify: true,
                ..pack_opts(&cancel)
            };
            let dest = sb.0.join(format!("{level:?}-{name}"));
            let summary = pack_single(&source, &dest, kind, &popts).unwrap();
            assert_eq!(summary.files, 1, "{name}");
            let out = sb.0.join(format!("{level:?}-{name}.out"));
            let cancel = AtomicBool::new(false);
            let summary = unpack_single(&dest, &out, kind, &opts(&cancel, &|_| {})).unwrap();
            assert_eq!(summary.files, 1, "{name}");
            assert_eq!(fs::read(&out).unwrap(), body(), "{level:?} {name}");
            // An existing destination is left alone and counted.
            let summary = unpack_single(&dest, &out, kind, &opts(&cancel, &|_| {})).unwrap();
            assert_eq!(summary.skipped_existing, 1, "{name}");
        }
    }
    // A tar by its name is an archive, not a one-file stream.
    assert_eq!(single_kind("x.tar.gz"), None);
    assert_eq!(single_kind("x.tgz"), None);
    assert_eq!(single_kind("x.txt"), None);
}

#[test]
fn one_file_split_and_multi_stream() {
    let sb = Sandbox::new("pack-single-split");
    let source = sb.0.join("notes.txt");
    fs::write(&source, body()).unwrap();
    // One-file codecs are not cut into volumes.
    let cancel = AtomicBool::new(false);
    let popts = PackOptions {
        level: CompressionLevel::Store,
        split_size: Some(4096),
        verify: true,
        ..pack_opts(&cancel)
    };
    let dest = sb.0.join("notes.txt.gz");
    let err = pack_single(&source, &dest, SingleKind::Gzip, &popts).unwrap_err();
    assert!(
        matches!(err, ArchiveError::PackSplitUnsupported { .. }),
        "{err:?}"
    );
    assert!(!dest.exists() && !sb.0.join("notes.txt.gz.001").exists());
    // A set cut by hand still reads from its first volume (`x.gz.001`, `x.gz.002`...).
    let packed = sb.0.join("notes.txt.gz");
    let store = PackOptions {
        level: CompressionLevel::Store,
        ..pack_opts(&cancel)
    };
    pack_single(&source, &packed, SingleKind::Gzip, &store).unwrap();
    let bytes = fs::read(&packed).unwrap();
    fs::remove_file(&packed).unwrap();
    assert!(bytes.len() > 4096, "the stored gzip is big enough to cut");
    let mut first = PathBuf::new();
    for (index, part) in bytes.chunks(4096).enumerate() {
        let volume = sb.0.join(format!("notes.txt.gz.{:03}", index + 1));
        fs::write(&volume, part).unwrap();
        if index == 0 {
            first = volume;
        }
    }
    let out = sb.0.join("notes.out");
    let cancel = AtomicBool::new(false);
    unpack_single(&first, &out, SingleKind::Gzip, &opts(&cancel, &|_| {})).unwrap();
    assert_eq!(fs::read(&out).unwrap(), body());
    // Streams back to back (pigz members, concatenated frames) decode whole.
    // xz streams are already multiples of four bytes, so laying two end to end is valid
    // with empty Stream Padding; extra padding is allowed too. `opts` uses four workers,
    // which is the XzReaderMt path for a single stream and the fallback for several.
    for (kind, name) in [
        (SingleKind::Gzip, "m.gz"),
        (SingleKind::Bzip2, "m.bz2"),
        (SingleKind::Xz, "m.xz"),
        (SingleKind::Zstd, "m.zst"),
        (SingleKind::Lz4, "m.lz4"),
        (SingleKind::Brotli, "m.br"),
    ] {
        let cancel = AtomicBool::new(false);
        let one = sb.0.join(name);
        pack_single(&source, &one, kind, &pack_opts(&cancel)).unwrap();
        let bytes = fs::read(&one).unwrap();
        let both = sb.0.join(format!("both-{name}"));
        fs::write(&both, [&bytes[..], &bytes[..]].concat()).unwrap();
        let out = sb.0.join(format!("both-{name}.out"));
        let cancel = AtomicBool::new(false);
        unpack_single(&both, &out, kind, &opts(&cancel, &|_| {}))
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(fs::read(&out).unwrap(), [body(), body()].concat(), "{name}");
        if kind == SingleKind::Xz {
            assert_eq!(bytes.len() % 4, 0, "an xz Stream is a multiple of four");
            let padded = sb.0.join("padded-m.xz");
            let mut padded_bytes = bytes.clone();
            padded_bytes.extend_from_slice(&[0, 0, 0, 0]);
            padded_bytes.extend_from_slice(&bytes);
            fs::write(&padded, padded_bytes).unwrap();
            for workers in [1, 4] {
                let out = sb.0.join(format!("padded-{workers}.out"));
                let cancel = AtomicBool::new(false);
                let options = ExtractOptions {
                    workers,
                    ..opts(&cancel, &|_| {})
                };
                unpack_single(&padded, &out, SingleKind::Xz, &options)
                    .unwrap_or_else(|e| panic!("padded xz workers {workers}: {e:?}"));
                assert_eq!(
                    fs::read(&out).unwrap(),
                    [body(), body()].concat(),
                    "padded xz workers {workers}"
                );
            }
        }
    }
}

#[test]
fn a_split_publishes_nothing_until_every_volume_is_written() {
    let sb = Sandbox::new("pack-split-atomic");
    let src = sample(&sb);
    // A later volume already there: the whole split is refused and no earlier
    // volume (or partial) is left beside it.
    fs::write(sb.0.join("x.zip.002"), b"here").unwrap();
    let cancel = AtomicBool::new(false);
    let popts = PackOptions {
        level: CompressionLevel::Store,
        split_size: Some(4096),
        ..pack_opts(&cancel)
    };
    let err = pack(
        std::slice::from_ref(&src),
        &sb.0.join("x.zip"),
        ArchiveKind::Zip,
        &popts,
    )
    .unwrap_err();
    assert!(matches!(err, ArchiveError::Exists { .. }), "{err:?}");
    assert!(
        !sb.0.join("x.zip.001").exists(),
        "no first volume published"
    );
    assert_eq!(fs::read(sb.0.join("x.zip.002")).unwrap(), b"here");
    let leftovers: Vec<_> = fs::read_dir(&sb.0)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("partial"))
        .collect();
    assert!(leftovers.is_empty(), "partials left: {leftovers:?}");

    // An exact multiple of the volume size gets no trailing empty volume, and a
    // cancel before the cut leaves nothing.
    let partial = sb.0.join("y.zip.partial");
    fs::write(&partial, vec![7_u8; 8192]).unwrap();
    let cancel = AtomicBool::new(false);
    let volumes = crate::archive::pack::split_into_volumes(
        &partial,
        &sb.0.join("y.zip"),
        ArchiveKind::Zip,
        4096,
        &cancel,
        &|| {},
    )
    .unwrap()
    .expect("not cancelled");
    assert_eq!(volumes.len(), 2);
    assert!(!sb.0.join("y.zip.003").exists());
    let joined: Vec<u8> = volumes
        .iter()
        .flat_map(|volume| fs::read(volume).unwrap())
        .collect();
    assert_eq!(joined, vec![7_u8; 8192]);

    let cancel = AtomicBool::new(true);
    let none = crate::archive::pack::split_into_volumes(
        &partial,
        &sb.0.join("z.zip"),
        ArchiveKind::Zip,
        4096,
        &cancel,
        &|| {},
    )
    .unwrap();
    assert!(none.is_none(), "cancelled");
    assert!(!sb.0.join("z.zip.001").exists());
}

#[test]
fn a_large_brotli_stream_round_trips() {
    // Incompressible enough that the decoder is fed many chunks: its input buffer
    // must not grow to the whole stream, and the bytes must come back whole.
    let sb = Sandbox::new("pack-brotli-large");
    let source = sb.0.join("big.bin");
    let mut state = 0x1234_5678_u32;
    let data: Vec<u8> = (0..2 * 1024 * 1024)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    fs::write(&source, &data).unwrap();
    let cancel = AtomicBool::new(false);
    let dest = sb.0.join("big.bin.br");
    pack_single(&source, &dest, SingleKind::Brotli, &pack_opts(&cancel)).unwrap();
    let out = sb.0.join("big.out");
    unpack_single(&dest, &out, SingleKind::Brotli, &opts(&cancel, &|_| {})).unwrap();
    assert_eq!(fs::read(&out).unwrap(), data);
}

#[test]
fn duplicate_and_empty_sources_are_refused() {
    let sb = Sandbox::new("pack-duplicate-empty");
    let cancel = AtomicBool::new(false);
    // Nothing to pack: no empty archive that looks like a backup.
    let dest = sb.0.join("none.zip");
    assert!(matches!(
        pack(&[], &dest, ArchiveKind::Zip, &pack_opts(&cancel)),
        Err(ArchiveError::PackNothing)
    ));
    assert!(!dest.exists());
    let missing = sb.0.join("gone.txt");
    assert!(matches!(
        pack(
            &[missing],
            &dest,
            ArchiveKind::SevenZip,
            &pack_opts(&cancel)
        ),
        Err(ArchiveError::PackNothing)
    ));
    // The same name from two folders, and names differing only in case: extraction
    // would keep one, so packing refuses before writing anything.
    for (a, b) in [("same.txt", "same.txt"), ("Same.txt", "same.txt")] {
        let one = sb.0.join("one");
        let two = sb.0.join("two");
        fs::create_dir_all(&one).unwrap();
        fs::create_dir_all(&two).unwrap();
        fs::write(one.join(a), b"one").unwrap();
        fs::write(two.join(b), b"two").unwrap();
        for kind in [ArchiveKind::Zip, ArchiveKind::SevenZip, ArchiveKind::TarGz] {
            let dest = sb.0.join("dup.out");
            let result = pack(
                &[one.join(a), two.join(b)],
                &dest,
                kind,
                &pack_opts(&cancel),
            );
            assert!(
                matches!(result, Err(ArchiveError::PackDuplicate { .. })),
                "{kind:?}: {result:?}"
            );
            assert!(!dest.exists());
        }
        fs::remove_dir_all(&one).unwrap();
        fs::remove_dir_all(&two).unwrap();
    }
}

#[test]
fn a_tar_file_that_shrinks_while_packing_fails() {
    // The progress callback shrinks the source mid-read: the tar must fail rather
    // than pad the missing tail with zeroes and pass its own integrity test.
    let sb = Sandbox::new("pack-tar-shrink");
    let source = sb.0.join("big.bin");
    fs::write(&source, vec![7_u8; 2_000_000]).unwrap();
    let cancel = AtomicBool::new(false);
    let shrunk = AtomicBool::new(false);
    let progress = |_: ExtractProgress| {
        if !shrunk.swap(true, std::sync::atomic::Ordering::Relaxed) {
            let _ = fs::write(&source, vec![7_u8; 1000]);
        }
    };
    let mut opts = pack_opts(&cancel);
    opts.progress = &progress;
    opts.verify = true;
    let dest = sb.0.join("big.tar.gz");
    assert!(
        pack(
            std::slice::from_ref(&source),
            &dest,
            ArchiveKind::TarGz,
            &opts
        )
        .is_err()
    );
    assert!(!dest.exists());
}

#[test]
fn an_empty_lz4_is_damaged_not_empty() {
    let sb = Sandbox::new("pack-lz4-empty");
    let empty = sb.0.join("x.tar.lz4");
    fs::write(&empty, b"").unwrap();
    let cancel = AtomicBool::new(false);
    assert!(
        verify(
            &empty,
            ArchiveKind::TarLz4,
            &VerifyOptions {
                cancel: &cancel,
                progress: &|_| {},
                decode_legacy: &|raw| String::from_utf8_lossy(raw).into_owned(),
                local_time: &fixed_local_time,
                password: None,
                workers: 1,
            },
        )
        .is_err()
    );
}
