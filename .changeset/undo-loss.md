---
default: patch
---

Closing a tab during a copy, move or delete no longer loses Undo: the finished operation is recorded even if its pane is gone, and a job whose result never arrives shows as unknown instead of done. Cancelling or failing an Undo or Redo partway keeps the remaining items undoable instead of discarding them.

<!-- ja -->
コピー、移動、削除の実行中にタブを閉じても、元に戻す操作が失われなくなりました。ペインがなくなっていても完了した操作は記録され、結果が届かないジョブは「完了」ではなく「不明」と表示されます。元に戻す操作ややり直しを途中でキャンセルしたり失敗したりしても、残りの項目は破棄されず、引き続き元に戻せます。

<!-- ko -->
복사, 이동, 삭제 중에 탭을 닫아도 실행 취소가 사라지지 않습니다. 창이 없어져도 완료된 작업이 기록되며 결과가 도착하지 않는 작업은 완료 대신 알 수 없음으로 표시됩니다. 실행 취소 또는 다시 실행을 중간에 취소하거나 실패해도 나머지 항목을 버리지 않고 계속 실행 취소할 수 있게 유지합니다.

<!-- zh-TW -->
在複製、移動或刪除期間關閉分頁不再遺失復原：即使窗格已不存在，完成的操作仍會被記錄；結果未送達的工作會顯示為未知而非完成。中途取消或失敗的復原或重做會保留剩餘項目可繼續復原，不再將其丟棄。

<!-- zh-CN -->
在复制、移动或删除期间关闭标签页不再丢失撤销：即使窗格已不存在，完成的操作仍会被记录；结果未送达的任务会显示为未知而非完成。中途取消或失败的撤销或重做会保留剩余项目可继续撤销，不再将其丢弃。
