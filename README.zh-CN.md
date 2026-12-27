<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">快速的多窗格 Windows 文件管理器。</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD%20Windows%20%E7%89%88-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="下载 Windows 版"></a> <a href="https://samek86.github.io/Tetra/help/zh-cn/"><img src="https://img.shields.io/badge/%E5%B8%AE%E5%8A%A9%E4%B8%8E%E4%BD%BF%E7%94%A8%E6%8C%87%E5%8D%97-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="帮助与使用指南"></a></p>

> **Tetra 是 [Koimsurai](https://github.com/Koimsurai) 的 [Arke](https://github.com/Koimsurai/Arke) 的分支（fork）** — 原始仓库：**https://github.com/Koimsurai/Arke**

感谢 Arke 的作者与贡献者打造了如此快速、用心的文件管理器，并以 AGPL-3.0 许可发布。没有 Arke，就没有 Tetra。Arke 的版权声明、`LICENSE` 与第三方声明文件均原样保留。

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.zh-TW.md">繁體中文</a> | <strong>简体中文</strong> | <a href="README.de.md">Deutsch</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.ru.md">Русский</a> | <a href="README.fr.md">Français</a> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/help/zh-cn/dark.jpg">
    <img src="docs/help/zh-cn/hero.jpg" alt="Tetra 主窗口，四个窗格" width="860">
  </picture>
</p>

Tetra 保留 Arke 的速度与精致，并将它发展成多窗格的强力工具：一个标签页最多放四个文件夹、像浏览器书签一样整理收藏夹，并把作者在先前文件管理器（Panegrid 与 Maguro）中怀念的功能带回来。

单一便携式可执行文件，无需安装。设置存放在 `%APPDATA%\Tetra`，不会影响已安装的 Arke。更新来自本仓库的发布版，每天最多检查一次，且仅在 Tetra 内置密钥的 minisign 签名有效时才会安装。

> **小提示：在文件夹的空白处双击，即可前往上一级文件夹。**无需移动鼠标去点“向上一级”按钮——只要在文件列表（详细信息／图标视图）的空白区域双击，Tetra 就会向上移动一层。此功能默认开启，不需要时可在设置中关闭。

## 功能

### 1. 一个标签页最多四个窗格

把标签页拆分为 1 个、左右 2 个、上下 2 个、2×2 或 3 个窗格。搜索框右侧的 **→** 与 **↓** 按钮可将当前窗格复制到右边或下方，并以强调色显示，方便找到。每个窗格各自保留文件夹、视图与所选项目。

<p align="center"><img src="docs/help/zh-cn/hero.jpg" alt="Tetra 主窗口，四个窗格" width="760"></p>

<p align="center"><img src="docs/help/zh-cn/panes.jpg" alt="三窗格布局" width="760"></p>

### 2. 收藏夹就像浏览器书签 — 一份列表，三个位置

按照你的工作方式为文件夹分组 — 工作、媒体、设计，随你命名。分组可自由排列、重命名与嵌套。只有一份收藏夹列表：从标签页、窗格、Ctrl+D 弹出窗口添加，或直接拖放，都会落到同一个地方。

把收藏夹栏放在最顺手的位置 — 顶部以小块显示，或在左侧、右侧以树形显示。可在设置或齿轮菜单中切换。侧边树会显示快速访问、此电脑、网络与你的分组；拖动边缘可调整宽度（双击恢复），不需要的分组可折叠。将指针停在收藏夹上会显示完整路径。

<p align="center"><img src="docs/help/zh-cn/favorites-top.jpg" alt="顶部的收藏夹栏" width="760"></p>

<p align="center"><img src="docs/help/zh-cn/favorites-left.jpg" alt="左侧的收藏夹树" width="760"></p>

<p align="center"><img src="docs/help/zh-cn/favorites-right.jpg" alt="右侧的收藏夹树" width="760"></p>

此电脑默认包含桌面、下载、文档、图片、音乐与视频。不用的项目右键即可隐藏；隐藏的项目会在收藏夹管理中以淡色显示，右键即可恢复。

新标签页主页会把同一份收藏夹以分组区块显示 — 先是未分组项目，接着每个分组以名称为标题，折叠的分组只显示标题。文件也可以添加到收藏夹，不限于文件夹。

<p align="center"><img src="docs/help/zh-cn/favorites-home.jpg" alt="新标签页主页与收藏夹分组" width="760"></p>

### 3. 用 Ctrl+D 添加到收藏夹

按 **Ctrl+D**，就会出现一个小弹出窗口，让你输入名称并选择分组，就像在 Chrome 中添加书签一样。Enter 确认，Esc 取消。已经是收藏夹了吗？同一个弹出窗口可以把它移到其他分组，或将它移除。

<p align="center"><img src="docs/help/zh-cn/favorite-popup.jpg" alt="添加到收藏夹弹出窗口" width="760"></p>

### 4. 垂直标签页 — 或水平标签页

标签页默认沿左边缘垂直排列，无论打开多少个，文件夹名称都清晰可读。一个强调色标签页标示你所在的位置，其余保持低调。

<p align="center"><img src="docs/help/zh-cn/photos.jpg" alt="垂直标签页与照片墙" width="760"></p>

偏好传统布局吗？在设置中切换为顶部的水平标签页 — 颜色、锁定与拆分功能完全相同。

<p align="center"><img src="docs/help/zh-cn/tabs-horizontal.jpg" alt="顶部的水平标签页" width="760"></p>

### 5. 标签页颜色与锁定

在标签页上右键，即可从八种颜色中挑一种着色，常用的标签页一眼就能找到。同一个菜单也能锁定标签页：锁定的标签页不会被 Ctrl+W、“关闭其他标签页”或“关闭所有标签页”关闭。颜色与锁定会随会话一起保存。

<p align="center"><img src="docs/help/zh-cn/tab-colors.jpg" alt="已着色与锁定的标签页" width="760"></p>

### 6. 跟着你走的文件夹树

按 **Ctrl+Shift+E**（或使用齿轮菜单），在标签页旁显示一棵文件夹树。只有一棵树，而且它会跟随当前窗格 — 切换窗格时，它会重新展开到该文件夹。点击树中的文件夹，当前窗格就会前往该处。默认为关闭。

<p align="center"><img src="docs/help/zh-cn/tree.jpg" alt="文件夹树面板" width="760"></p>

### 7. 文件篮

把各处的文件收集到一个小巧、始终置顶的文件篮中，再一次复制或移动到任何窗格。把文件拖到文件篮窗口上，或从菜单添加当前所选项目。工作时文件篮会一直浮在其他窗口上方。

<p align="center"><img src="docs/help/zh-cn/basket.jpg" alt="文件篮" width="760"></p>

### 8. 文件夹比较

按 **Ctrl+Shift+D** 并排比较两个文件夹。文件会标示“较新”“较旧”或“仅在此处”，底部会统计差异数量，让你一次选择并同步。

<p align="center"><img src="docs/help/zh-cn/compare.jpg" alt="文件夹比较" width="760"></p>

### 9. 以 Arke 为基础，为速度而生

Tetra 以 Rust 编写，构建在 Arke 之上 — 一个快速的 GPUI 文件管理器，拥有自己的索引服务，可即时搜索并以 Quick Look 预览。速度来自 Arke；四窗格、收藏夹分组、文件夹树与文件篮则是 Tetra 新增的。

### 10. 深色主题与你的强调色

浅色与深色主题，搭配 Tetra 青绿色强调色（浅色 `#0F766E`／深色 `#2DD4BF`）— 也可以挑选自己的强调色，拆分按钮、所选项目与高亮都会随之改变。

<p align="center"><img src="docs/help/zh-cn/dark.jpg" alt="深色主题" width="760"></p>

### 11. 几秒完成设置，支持 11 种语言

首次运行会询问几件事 — 你原本使用哪个文件管理器、外观、文件夹打开方式、快速访问导入 — 并展示 Tetra 新增的功能。直接在那里选择语言，整个界面会立即切换。

<p align="center"><img src="docs/help/zh-cn/onboarding.jpg" alt="欢迎屏幕" width="760"></p>

<sub>屏幕截图以演示资料库从 Tetra 本身捕获。</sub>

## 下载

从 [GitHub Releases](https://github.com/Samek86/Tetra/releases) 获取最新版本。Tetra 是单一可执行文件 `Tetra.exe` — 无需安装。可执行文件尚未以 Authenticode 签名，因此首次运行时 Windows SmartScreen 可能会发出警告。

## 键盘快捷键

| 按键 | 操作 |
| --- | --- |
| 在空白处双击 | 前往上一级文件夹 |
| `Ctrl+D` | 添加到收藏夹（名称＋分组弹出窗口） |
| `Ctrl+Shift+E` | 显示／隐藏文件夹树 |
| `Ctrl+Shift+D` | 比较文件夹 |
| `Ctrl+T` | 新标签页 |
| `Ctrl+W` | 关闭标签页 |
| `Ctrl+Shift+T` | 重新打开已关闭的标签页 |
| `Ctrl+Shift+A` | 搜索已打开与最近关闭的标签页 |
| `Ctrl+Shift+P` | 命令面板 |
| `Ctrl+L` | 编辑路径 |
| `Ctrl+F` | 筛选／搜索此文件夹 |
| `Ctrl+Shift+F` | 搜索此文件夹与子文件夹 |
| `Ctrl+K` | 搜索此电脑 |
| `Space` | Quick Look 预览 |
| `F2` | 重命名 |
| `Ctrl+Shift+N` | 新建文件夹 |
| `Ctrl+Shift+C` | 复制路径 |
| `Ctrl+Shift+B` | 显示／隐藏收藏夹栏 |
| `Ctrl+Shift+O` | 管理收藏夹 |
| `Alt+C / Alt+M` | 复制／移动到另一个窗格 |
| `Ctrl+,` | 设置 |

完整列表在 [docs/keyboard.md](docs/keyboard.md)。所有快捷键都可以在设置中更改。

## 从源代码构建

Tetra 仅支持 Windows 构建。你需要 Windows 10 或 11、MSVC 构建工具与 rustup。

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

在其他操作系统上，除非设置 `ARKE_UNPORTED=1`，否则 app crate 会拒绝构建。该开关仅用于检查共享代码能否编译；它不是可运行的 Linux 或 macOS 版本。

## 许可

[AGPL-3.0](LICENSE)，与 Arke 相同。Tetra 是维护于 [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra) 的个人分支。上游：[https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke)。
