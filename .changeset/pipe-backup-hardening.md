---
default: patch
---

The background Tetra pipe now only accepts the same Windows user, and Tetra verifies the pipe really belongs to Tetra before sending it a folder or API request. If the saved previous folder-handler backup is damaged, Tetra now stops and shows an error instead of silently treating it as no backup and losing the record of the previous handler.

<!-- zh-TW -->
背景 Tetra 管道現在只接受同一位 Windows 使用者，且 Tetra 會先確認管道確實屬於 Tetra，才傳送資料夾或 API 請求。若先前儲存的資料夾處理程式備份損壞，Tetra 現在會停止並顯示錯誤，不再默默當作沒有備份而遺失先前處理程式的紀錄。

<!-- zh-CN -->
后台 Tetra 管道现在只接受同一位 Windows 用户，且 Tetra 会先确认管道确实属于 Tetra，才发送文件夹或 API 请求。若先前保存的文件夹处理程序备份损坏，Tetra 现在会停止并显示错误，不再默默当作没有备份而丢失先前处理程序的记录。
