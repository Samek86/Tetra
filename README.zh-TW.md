<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">快速的多窗格 Windows 檔案總管。</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/%E4%B8%8B%E8%BC%89%20Windows%20%E7%89%88-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="下載 Windows 版"></a> <a href="https://samek86.github.io/Tetra/help/zh-tw/"><img src="https://img.shields.io/badge/%E8%AA%AA%E6%98%8E%E8%88%87%E4%BD%BF%E7%94%A8%E6%8C%87%E5%8D%97-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="說明與使用指南"></a></p>

> **Tetra 是 [Koimsurai](https://github.com/Koimsurai) 的 [Arke](https://github.com/Koimsurai/Arke) 的分支（fork）** — 原始儲存庫：**https://github.com/Koimsurai/Arke**

感謝 Arke 的作者與貢獻者打造了如此快速、用心的檔案總管，並以 AGPL-3.0 授權釋出。沒有 Arke，就沒有 Tetra。Arke 的版權聲明、`LICENSE` 與第三方聲明檔案皆原樣保留。

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <strong>繁體中文</strong> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.de.md">Deutsch</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.ru.md">Русский</a> | <a href="README.fr.md">Français</a> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/help/zh-tw/dark.jpg">
    <img src="docs/help/zh-tw/hero.jpg" alt="Tetra 主視窗，四個窗格" width="860">
  </picture>
</p>

Tetra 保留 Arke 的速度與精緻，並將它發展成多窗格的強力工具：一個分頁最多放四個資料夾、像瀏覽器書籤一樣整理最愛，並把作者在先前檔案總管（Panegrid 與 Maguro）中懷念的功能帶回來。

單一可攜式執行檔，無需安裝。設定存放在 `%APPDATA%\Tetra`，不會影響已安裝的 Arke。更新來自本儲存庫的發行版，每天最多檢查一次，且僅在 Tetra 內建金鑰的 minisign 簽章有效時才會安裝。

> **小提示：在資料夾的空白處按兩下，即可前往上一層資料夾。**不必移動滑鼠去按「上一層」按鈕——只要在檔案清單（詳細資料／圖示檢視）的空白區域按兩下，Tetra 就會往上移動一層。此功能預設開啟，不需要時可在設定中關閉。

## 功能

### 1. 一個分頁最多四個窗格

把分頁分割成 1 個、左右 2 個、上下 2 個、2×2 或 3 個窗格。搜尋框右側的 **→** 與 **↓** 按鈕可將目前窗格複製到右邊或下方，並以強調色顯示，方便找到。每個窗格各自保留資料夾、檢視方式與選取項目。

<p align="center"><img src="docs/help/zh-tw/hero.jpg" alt="Tetra 主視窗，四個窗格" width="760"></p>

<p align="center"><img src="docs/help/zh-tw/panes.jpg" alt="三窗格版面" width="760"></p>

### 2. 最愛就像瀏覽器書籤 — 一份清單，三個位置

依照你的工作方式為資料夾分組 — 工作、媒體、設計，隨你命名。群組可自由排列、重新命名與巢狀。只有一份最愛清單：從分頁、窗格、Ctrl+D 彈出視窗加入，或直接拖曳，都會落到同一個地方。

把最愛列放在最順手的位置 — 頂端以晶片顯示，或在左側、右側以樹狀檢視顯示。可在設定或齒輪選單中切換。側邊樹狀檢視會顯示快速存取、此電腦、網路與你的群組；拖曳邊緣可調整寬度（按兩下還原），不需要的群組可收合。將指標停在最愛上會顯示完整路徑。

<p align="center"><img src="docs/help/zh-tw/favorites-top.jpg" alt="頂端的最愛列" width="760"></p>

<p align="center"><img src="docs/help/zh-tw/favorites-left.jpg" alt="左側的最愛樹狀檢視" width="760"></p>

<p align="center"><img src="docs/help/zh-tw/favorites-right.jpg" alt="右側的最愛樹狀檢視" width="760"></p>

此電腦預設包含桌面、下載、文件、圖片、音樂與影片。不用的項目按右鍵即可隱藏；隱藏的項目會在最愛管理中以淡色顯示，按右鍵即可還原。

新分頁首頁會把同一份最愛以群組區段顯示 — 先是未分組項目，接著每個群組以名稱為標題，收合的群組只顯示標題。檔案也可以加入最愛，不限於資料夾。

<p align="center"><img src="docs/help/zh-tw/favorites-home.jpg" alt="新分頁首頁與最愛群組" width="760"></p>

### 3. 用 Ctrl+D 加入最愛

按 **Ctrl+D**，就會出現一個小彈出視窗，讓你輸入名稱並選擇群組，就像在 Chrome 加入書籤一樣。Enter 確認，Esc 取消。已經是最愛了嗎？同一個彈出視窗可以把它移到其他群組，或將它移除。

<p align="center"><img src="docs/help/zh-tw/favorite-popup.jpg" alt="加入最愛彈出視窗" width="760"></p>

### 4. 垂直分頁 — 或水平分頁

分頁預設沿左緣垂直排列，無論開多少個，資料夾名稱都清晰可讀。一個強調色分頁標示你所在的位置，其餘保持低調。

<p align="center"><img src="docs/help/zh-tw/photos.jpg" alt="垂直分頁與照片牆" width="760"></p>

偏好傳統版面嗎？在設定中切換成頂端的水平分頁 — 顏色、鎖定與分割功能完全相同。

<p align="center"><img src="docs/help/zh-tw/tabs-horizontal.jpg" alt="頂端的水平分頁" width="760"></p>

### 5. 分頁顏色與鎖定

在分頁上按右鍵，即可從八種顏色中挑一種上色，常用的分頁一眼就能找到。同一個選單也能鎖定分頁：鎖定的分頁不會被 Ctrl+W、「關閉其他分頁」或「關閉所有分頁」關閉。顏色與鎖定會隨工作階段一起儲存。

<p align="center"><img src="docs/help/zh-tw/tab-colors.jpg" alt="已上色與鎖定的分頁" width="760"></p>

### 6. 跟著你走的資料夾樹

按 **Ctrl+Shift+E**（或使用齒輪選單），在分頁旁顯示一棵資料夾樹。只有一棵樹，而且它會跟隨目前窗格 — 切換窗格時，它會重新展開到該資料夾。點一下樹中的資料夾，目前窗格就會前往該處。預設為關閉。

<p align="center"><img src="docs/help/zh-tw/tree.jpg" alt="資料夾樹面板" width="760"></p>

### 7. 檔案籃

把各處的檔案收集到一個小巧、永遠置頂的檔案籃中，再一次複製或移動到任何窗格。把檔案拖到檔案籃視窗上，或從選單加入目前選取的項目。工作時檔案籃會一直浮在其他視窗上方。

<p align="center"><img src="docs/help/zh-tw/basket.jpg" alt="檔案籃" width="760"></p>

### 8. 資料夾比較

按 **Ctrl+Shift+D** 並排比較兩個資料夾。檔案會標示「較新」「較舊」或「僅在此處」，底部會統計差異數量，讓你一次選取並同步。

<p align="center"><img src="docs/help/zh-tw/compare.jpg" alt="資料夾比較" width="760"></p>

### 9. 以 Arke 為基礎，為速度而生

Tetra 以 Rust 寫成，建構在 Arke 之上 — 一個快速的 GPUI 檔案總管，擁有自己的索引服務，可即時搜尋並以 Quick Look 預覽。速度來自 Arke；四窗格、最愛群組、資料夾樹與檔案籃則是 Tetra 新增的。

### 10. 深色主題與你的強調色

淺色與深色主題，搭配 Tetra 青綠色強調色（淺色 `#0F766E`／深色 `#2DD4BF`）— 也可以挑選自己的強調色，分割按鈕、選取項目與醒目提示都會跟著改變。

<p align="center"><img src="docs/help/zh-tw/dark.jpg" alt="深色主題" width="760"></p>

### 11. 幾秒完成設定，支援 11 種語言

首次執行會詢問幾件事 — 你原本使用哪個檔案總管、外觀、資料夾開啟方式、快速存取匯入 — 並展示 Tetra 新增的功能。直接在那裡選擇語言，整個介面會立即切換。

<p align="center"><img src="docs/help/zh-tw/onboarding.jpg" alt="歡迎畫面" width="760"></p>

<sub>螢幕截圖以示範資料庫從 Tetra 本身擷取。</sub>

## 下載

從 [GitHub Releases](https://github.com/Samek86/Tetra/releases) 取得最新版本。Tetra 是單一執行檔 `Tetra.exe` — 無需安裝。執行檔尚未以 Authenticode 簽署，因此首次執行時 Windows SmartScreen 可能會發出警告。

## 鍵盤快速鍵

| 按鍵 | 動作 |
| --- | --- |
| 在空白處按兩下 | 前往上一層資料夾 |
| `Ctrl+D` | 加入最愛（名稱＋群組彈出視窗） |
| `Ctrl+Shift+E` | 顯示／隱藏資料夾樹 |
| `Ctrl+Shift+D` | 比較資料夾 |
| `Ctrl+T` | 新分頁 |
| `Ctrl+W` | 關閉分頁 |
| `Ctrl+Shift+T` | 重新開啟已關閉的分頁 |
| `Ctrl+Shift+A` | 搜尋已開啟與最近關閉的分頁 |
| `Ctrl+Shift+P` | 命令選擇區 |
| `Ctrl+L` | 編輯路徑 |
| `Ctrl+F` | 篩選／搜尋此資料夾 |
| `Ctrl+Shift+F` | 搜尋此資料夾與子資料夾 |
| `Ctrl+K` | 搜尋此電腦 |
| `Space` | Quick Look 預覽 |
| `F2` | 重新命名 |
| `Ctrl+Shift+N` | 新增資料夾 |
| `Ctrl+Shift+C` | 複製路徑 |
| `Ctrl+Shift+B` | 顯示／隱藏最愛列 |
| `Ctrl+Shift+O` | 管理最愛 |
| `Alt+C / Alt+M` | 複製／移動到另一個窗格 |
| `Ctrl+,` | 設定 |

完整清單在 [docs/keyboard.md](docs/keyboard.md)。所有快速鍵都可以在設定中變更。

## 從原始碼建置

Tetra 僅支援 Windows 建置。你需要 Windows 10 或 11、MSVC 建置工具與 rustup。

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

在其他作業系統上，除非設定 `ARKE_UNPORTED=1`，否則 app crate 會拒絕建置。該開關僅用於檢查共用程式碼能否編譯；它不是可運作的 Linux 或 macOS 版本。

## 授權

[AGPL-3.0](LICENSE)，與 Arke 相同。Tetra 是維護於 [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra) 的個人分支。上游：[https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke)。
