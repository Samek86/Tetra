<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">A fast multi-pane file explorer for Windows.</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/Download%20for%20Windows-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="Download for Windows"></a> <a href="https://samek86.github.io/Tetra/help/en/"><img src="https://img.shields.io/badge/Help%20%26%20User%20Guide-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="Help &amp; User Guide"></a></p>

> **Tetra is a fork of [Arke](https://github.com/Koimsurai/Arke)** by [Koimsurai](https://github.com/Koimsurai) — original repository: **https://github.com/Koimsurai/Arke**

Thank you to the Arke author and contributors for building such a fast, thoughtful file explorer and for releasing it under the AGPL-3.0. Tetra exists because Arke did. The Arke copyright notices, `LICENSE`, and the third-party notice files are kept as they are.

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><strong>English</strong> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.zh-TW.md">繁體中文</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.de.md">Deutsch</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.ru.md">Русский</a> | <a href="README.fr.md">Français</a> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images-v13/en/dark.png">
    <img src="docs/images-v13/en/hero.png" alt="Tetra main window, four panes" width="860">
  </picture>
</p>

Tetra keeps Arke's speed and polish, and grows it into a multi-pane power tool: up to four folders in one tab, favorites organized like browser bookmarks, and the features the author missed from earlier explorers (Panegrid and Maguro) folded back in.

One portable executable, no installer. Settings live under `%APPDATA%\Tetra`, so an installed Arke is left alone. Updates come from this repository's releases, are checked at most once a day, and install only with a valid minisign signature from Tetra's built-in key.

> **Tip: Double-click empty space in a folder to go up to the parent folder.** No need to reach for the Up button — double-click any blank area of the file list (Details or Icons view) and Tetra moves up one level. On by default; turn it off in Settings if you prefer.

## Features

### 1. Up to four panes in one tab

Split the tab into 1, 2 side by side, 2 stacked, 2×2, or 3 panes. The **→** and **↓** buttons to the right of the search box duplicate the active pane to the right or below, in your accent color so they are easy to find. Each pane keeps its own folder, view, and selection.

<p align="center"><img src="docs/images-v13/en/hero.png" alt="Four panes in one tab" width="760"></p>

<p align="center"><img src="docs/images-v13/en/panes.png" alt="Three-pane layout" width="760"></p>

### 2. Favorites, like browser bookmarks — one list, three places

Group your folders the way you actually work — Work, Media, Design, whatever fits. Arrange, rename, and nest groups freely. There is exactly one favorites list: add from a tab, a pane, the Ctrl+D popup, or by dragging, and it lands in the same place everywhere.

Put the favorites bar where it suits you — across the top as chips, or as a tree down the left or right side. Switch in Settings or from the gear menu. The side tree shows Quick access, This PC, Network, and your groups; drag its edge to resize (double-click resets), and collapse groups you don't need right now. Hovering a favorite shows its full path.

<p align="center"><img src="docs/images-v13/en/favorites-top.png" alt="Favorites bar across the top" width="760"></p>

<p align="center"><img src="docs/images-v13/en/favorites-left.png" alt="Favorites tree on the left" width="760"></p>

<p align="center"><img src="docs/images-v13/en/favorites-right.png" alt="Favorites tree on the right" width="760"></p>

This PC comes with Desktop, Downloads, Documents, Pictures, Music, and Videos. Don't use some of them? Right-click to hide; hidden places stay dimmed in Favorites management, where a right-click brings them back.

The new-tab home shows the same favorites as group sections — ungrouped items first, then each group under its name, collapsed groups as a title only. Files work as favorites too, not just folders.

<p align="center"><img src="docs/images-v13/en/favorites-home.png" alt="New-tab home with favorite groups" width="760"></p>

### 3. Add to favorites with Ctrl+D

Press **Ctrl+D** and a small popup asks for a name and a group, just like bookmarking a page in Chrome. Enter confirms, Esc cancels. Already a favorite? The same popup moves it to another group or removes it.

<p align="center"><img src="docs/images-v13/en/favorite-popup.png" alt="Add to favorites popup" width="760"></p>

### 4. Vertical tabs — or horizontal

Tabs run down the left edge by default, where folder names stay readable no matter how many you open. One accent-colored tab marks where you are; the rest stay quiet.

<p align="center"><img src="docs/images-v13/en/photos.png" alt="Vertical tabs and photo wall" width="760"></p>

Prefer the classic layout? Switch to horizontal tabs across the top in Settings — colors, lock, and splits work exactly the same.

<p align="center"><img src="docs/images-v13/en/tabs-horizontal.png" alt="Horizontal tabs across the top" width="760"></p>

### 5. Tab colors and lock

Right-click a tab to give it one of eight colors, so the tabs you live in stand out at a glance. The same menu locks a tab: a locked tab is spared by Ctrl+W, Close other tabs, and Close all tabs. Colors and locks are saved with the session.

<p align="center"><img src="docs/images-v13/en/tab-colors.png" alt="Colored and locked tabs" width="760"></p>

### 6. A folder tree that follows you

Press **Ctrl+Shift+E** (or use the gear menu) to show one folder tree beside the tabs. There is only one tree, and it follows the active pane — switch panes and it re-expands to that folder. Click a folder in the tree and the active pane goes there. Off by default.

<p align="center"><img src="docs/images-v13/en/tree.png" alt="Folder tree panel" width="760"></p>

### 7. File basket

Collect files from anywhere into a small always-on-top basket, then copy or move them together into any pane. Drag files onto the basket window, or add the current selection from the menu. The basket stays above other windows while you work.

<p align="center"><img src="docs/images-v13/en/basket.png" alt="File basket" width="760"></p>

### 8. Folder compare

Press **Ctrl+Shift+D** to compare two folders side by side. Files are badged Newer, Older, or Only here, and the footer counts what differs so you can select and sync in one go.

<p align="center"><img src="docs/images-v13/en/compare.png" alt="Folder compare" width="760"></p>

### 9. Built for speed, on Arke

Tetra is written in Rust on top of Arke, a fast GPUI file explorer with its own index service for instant search and Quick Look previews. The speed is Arke's; the four panes, favorite groups, tree, and basket are what Tetra adds.

### 10. Dark theme and your accent color

Light and dark themes with the Tetra teal accent (`#0F766E` light / `#2DD4BF` dark) — or pick your own accent color and the split buttons, selection, and highlights follow it.

<p align="center"><img src="docs/images-v13/en/dark.png" alt="Dark theme" width="760"></p>

### 11. Set up in seconds, in 11 languages

First run asks a few things — which file manager you come from, appearance, folder opening, quick-access import — and shows what Tetra adds. Pick your language right there; the whole UI switches instantly.

<p align="center"><img src="docs/images-v13/en/onboarding.png" alt="Welcome screen" width="760"></p>

<sub>Screenshots captured from Tetra itself with a demo library.</sub>

## Download

Grab the latest build from [GitHub Releases](https://github.com/Samek86/Tetra/releases). Tetra is a single executable, `Tetra.exe` — no installer required. The exe is not Authenticode-signed yet, so Windows SmartScreen may warn on first run.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| Double-click empty space | Go up to the parent folder |
| `Ctrl+D` | Add to favorites (name + group popup) |
| `Ctrl+Shift+E` | Show / hide the folder tree |
| `Ctrl+Shift+D` | Compare folders |
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close tab |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+Shift+A` | Search open and recently closed tabs |
| `Ctrl+Shift+P` | Command palette |
| `Ctrl+L` | Edit path |
| `Ctrl+F` | Filter / search this folder |
| `Ctrl+Shift+F` | Search this folder and subfolders |
| `Ctrl+K` | Search this PC |
| `Space` | Quick Look preview |
| `F2` | Rename |
| `Ctrl+Shift+N` | New folder |
| `Ctrl+Shift+C` | Copy path |
| `Ctrl+Shift+B` | Show / hide the favorites bar |
| `Ctrl+Shift+O` | Manage favorites |
| `Alt+C` / `Alt+M` | Copy / move to the other pane |
| `Ctrl+,` | Settings |

The full list is in [docs/keyboard.md](docs/keyboard.md). Every shortcut can be changed in Settings.

## Building from source

Tetra builds for Windows only. You need Windows 10 or 11, the MSVC build tools, and rustup.

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

On another operating system the app crate refuses to build unless `ARKE_UNPORTED=1` is set. That switch only checks that shared code compiles; it is not a working Linux or macOS build.

## License

[AGPL-3.0](LICENSE), same as Arke. Tetra is a personal fork maintained at [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra). Upstream: [https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke).
