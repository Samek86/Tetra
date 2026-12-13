<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="112" alt="Tetra logo"></p>

<h1 align="center">Tetra</h1>

<p align="center"><b>A Windows file explorer with up to four panes.</b><br>
Rust, GPUI, one executable.</p>

<p align="center">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-14343A" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="AGPL-3.0"></a>
</p>

<p align="center">
  <b>English</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>
</p>

> **Tetra is a fork of [Arke](https://github.com/Koimsurai/Arke)** by
> [Koimsurai](https://github.com/Koimsurai) — original repository:
> **https://github.com/Koimsurai/Arke**
>
> Thank you to the Arke author and contributors for building such a fast,
> thoughtful file explorer and for releasing it under the AGPL-3.0. Tetra
> exists because Arke did. The Arke copyright notices, `LICENSE`, and the
> third-party notice files are kept as they are.

<p align="center"><img src=".github/assets/tetra-hero.webp" alt="Tetra main window" width="860"></p>

<p align="center"><a href=".github/assets/tetra-promo-en.mp4"><img src=".github/assets/tetra-promo-en.jpg" alt="Watch the 60-second Tetra intro video" width="300"></a><br>
<b>▶ Watch the 60-second intro</b> (also in <a href=".github/assets/tetra-promo-ja.mp4">Japanese</a>)</p>

## What Tetra adds

Tetra keeps Arke's speed and polish, and grows it in the direction of a
multi-pane power tool:

- **Up to four panes** — 1, 2 side by side, 2 stacked, 2×2, or 3 panes in one tab
- **Freer favorites** — groups you can arrange the way you actually work
- **Features ported from Panegrid/Maguro** — the author's earlier explorers,
  folded into one app
- **Teal identity** — the Tetra teal theme (`#0F766E` light / `#2DD4BF` dark)
  with Pretendard JP
- **Signed auto-updates** — updates come from this repository's releases and
  install only with a valid minisign signature from Tetra's built-in key

Everything Arke already did well is still here: instant search backed by its
own index service, Quick Look previews, split-view compare, themes, and a
single portable executable.

<table>
  <tr>
    <td><img src=".github/assets/tetra-hero.webp" alt="Four panes, one tab"></td>
    <td><img src=".github/assets/tetra-photos.webp" alt="Photo wall"></td>
  </tr>
  <tr>
    <td align="center"><sub>Four panes, one tab</sub></td>
    <td align="center"><sub>Photo wall</sub></td>
  </tr>
  <tr>
    <td><img src=".github/assets/tetra-dark.webp" alt="Dark theme, split view"></td>
    <td><img src=".github/assets/tetra-design.webp" alt="Icon grid"></td>
  </tr>
  <tr>
    <td align="center"><sub>Dark theme, split view</sub></td>
    <td align="center"><sub>Icon grid</sub></td>
  </tr>
</table>

<sub>Screenshots captured from Tetra itself with a demo library.</sub>

## Download

Grab the latest build from
[GitHub Releases](https://github.com/Samek86/Tetra/releases). Tetra is a
single executable — no installer required.

Tetra checks this repository's releases for updates at most once a day. The
automatic check is on by default and can be turned off under
**Settings › About and updates › Update automatically**. An update installs
only when the downloaded file carries a valid minisign signature from
Tetra's built-in release key. The exe is not Authenticode-signed yet, so
Windows SmartScreen may warn on first run.

Settings and logs live under `%APPDATA%\Tetra` and `%LOCALAPPDATA%\Tetra`,
so an installed Arke is left alone.

## Building from source

Tetra builds for Windows only. You need Windows 10 or 11, the MSVC build
tools, and rustup.

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

On another operating system the app crate refuses to build unless
`ARKE_UNPORTED=1` is set. That switch only checks that shared code compiles;
it is not a working Linux or macOS build. `tetra-indexd` reads the NTFS
master file table and builds on Windows only.

## Direction

Where this fork is headed — four panes, freer favorites, and the
Panegrid/Maguro ports — is written in [docs/plan.md](docs/plan.md).

## License

[AGPL-3.0](LICENSE), same as Arke. Tetra is a personal fork maintained at
[https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra).
Upstream: [https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke).
