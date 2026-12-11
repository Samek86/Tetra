---
default: patch
---

Search index reliability: when too many changes arrive at once or a folder can't be listed completely, Tetra now remembers that a rebuild is needed across restarts instead of letting the checkpoint skip past the missing changes, and a partial folder listing no longer marks the files it didn't see as deleted.

<!-- zh-TW -->
搜尋索引可靠性：當一次湧入太多變更或資料夾無法完整列出時，Tetra 現在會跨重新啟動記住需要重建，不再讓檢查點跳過遺漏的變更；部分資料夾清單也不再把沒看到的檔案標記為已刪除。

<!-- zh-CN -->
搜索索引可靠性：当一次涌入太多更改或文件夹无法完整列出时，Tetra 现在会跨重启记住需要重建，不再让检查点跳过遗漏的更改；部分文件夹列表也不再把没看到的文件标记为已删除。
