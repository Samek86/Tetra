<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra logo"></p>

<h1 align="center">Tetra</h1>

<p align="center"><b>A Windows file explorer, forked from Arke.</b><br>
Rust, GPUI, one executable.</p>

<p align="center">
  <a href="https://github.com/Samek86/Tetra"><img src="https://img.shields.io/badge/source-Samek86%2FTetra-14343A" alt="Source"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-14343A" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="AGPL-3.0"></a>
</p>

Tetra is a personal fork of [Arke](https://github.com/Koimsurai/Arke) (AGPL-3.0).
The Arke copyright notices, `LICENSE`, and the third-party notice files stay as they are.
This repository is [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra).

Tetra checks [this repository's GitHub releases](https://github.com/Samek86/Tetra/releases) for
updates about once an hour. The automatic check is on by default and can be turned off under
**Settings › About and updates › Update automatically**. Updates are downloaded from this
repository and installed only when the file has a valid minisign signature from Tetra's built-in
release key. The exe and installer are not Authenticode-signed. Settings and logs live under
`%APPDATA%\Tetra` and `%LOCALAPPDATA%\Tetra`, so an installed Arke is left alone.

Where this fork is headed (up to four panes, freer favorites, and features to port from
Panegrid/Maguro) is written in [docs/plan.md](docs/plan.md).

## Building from source

Tetra builds for Windows only. You need Windows 10 or 11, the MSVC build tools, and rustup.

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

On another operating system the app crate refuses to build unless `ARKE_UNPORTED=1` is set.
That switch only checks that shared code compiles. It is not a working Linux or macOS build.
`tetra-indexd` reads the NTFS master file table and builds on Windows only.

[CONTRIBUTING.md](CONTRIBUTING.md) has the conventions,
[docs/architecture.md](docs/architecture.md) how the code is laid out.
Those notes still use the upstream name in places. The crate names (`arke-app`, `arke-core`, …)
are unchanged. The programs you run are `tetra.exe` and `tetra-indexd.exe`.

## Privacy

Tetra does not collect or send data about you or your files. It contacts GitHub to check for new
versions (about once an hour; automatic checks are on by default and can be turned off in
Settings › About and updates › Update automatically) and to download updates. It goes online
otherwise only to reach the network locations you open yourself
([details](docs/system-changes.md#network-access)).

## Acknowledgements

Tetra is built on [Arke](https://github.com/Koimsurai/Arke) by its contributors, and on
[GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework of the
Zed editor. The search syntax follows [Everything](https://www.voidtools.com/), the look owes a
lot to the [Files](https://files.community/) app, and the tab sidebar is a nod to the Arc browser.
