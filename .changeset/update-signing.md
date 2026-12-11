---
default: patch
---

Updates are now verified with Tetra's own signing key: a downloaded update installs only with a valid minisign signature from the key built into Tetra, checked again before it goes in however long it waited. Direct downloads must come from GitHub, and an update download stops at the size GitHub reported (512 MiB at most). The README and system-changes notes now describe the hourly update check accurately; it can be turned off in Settings.

<!-- zh-TW -->
更新現在以 Tetra 自己的簽署金鑰驗證：下載的更新只有具備 Tetra 內建金鑰的有效 minisign 簽章才會安裝，無論等待多久，安裝前都會再次驗證。直接下載必須來自 GitHub，更新下載會在 GitHub 回報的大小（上限 512 MiB）停止。README 與 system-changes 現在正確說明每小時的更新檢查；可在設定中關閉。

<!-- zh-CN -->
更新现在以 Tetra 自己的签名密钥验证：下载的更新只有具备 Tetra 内置密钥的有效 minisign 签名才会安装，无论等待多久，安装前都会再次验证。直接下载必须来自 GitHub，更新下载会在 GitHub 报告的大小（上限 512 MiB）停止。README 与 system-changes 现在正确说明每小时的更新检查；可在设置中关闭。
