---
default: patch
---

Closing a tab during a copy, move or delete no longer loses Undo: the finished operation is recorded even if its pane is gone, and a job whose result never arrives shows as unknown instead of done. Cancelling or failing an Undo or Redo partway keeps the remaining items undoable instead of discarding them.

<!-- zh-TW -->
在複製、移動或刪除期間關閉分頁不再遺失復原：即使窗格已不存在，完成的操作仍會被記錄；結果未送達的工作會顯示為未知而非完成。中途取消或失敗的復原或重做會保留剩餘項目可繼續復原，不再將其丟棄。

<!-- zh-CN -->
在复制、移动或删除期间关闭标签页不再丢失撤销：即使窗格已不存在，完成的操作仍会被记录；结果未送达的任务会显示为未知而非完成。中途取消或失败的撤销或重做会保留剩余项目可继续撤销，不再将其丢弃。
