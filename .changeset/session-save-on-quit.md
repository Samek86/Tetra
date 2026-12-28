---
default: patch
---

Quitting right after opening, closing or moving a tab no longer loses that change: the tabs open at quit are saved as they are then, and the session is written before the process ends instead of racing a 200 ms shutdown limit

<!-- ja -->
タブを開いたり閉じたり移動したりした直後に終了しても、その変更が失われなくなりました。終了時点のタブがそのまま保存され、セッションは200msの終了制限と競合せず、プロセスが終わる前に書き込まれます

<!-- ko -->
탭을 열거나 닫거나 옮긴 직후 종료해도 그 변경이 사라지지 않습니다. 종료 시점의 탭이 그대로 저장되고, 세션은 200ms 종료 제한과 경합하지 않고 프로세스가 끝나기 전에 기록됩니다

<!-- zh-TW -->
在開啟、關閉或移動分頁後立即結束，不再遺失該變更：結束時開啟的分頁會照原樣儲存，工作階段也會在程序結束前寫入，不再與 200 毫秒的關閉限制競逐

<!-- zh-CN -->
在打开、关闭或移动标签页后立即退出，不再丢失该变更：退出时打开的标签页会照原样保存，会话也会在进程结束前写入，不再与 200 毫秒的关闭限制竞逐

<!-- de -->
Beenden direkt nach dem Öffnen, Schließen oder Verschieben eines Tabs verliert diese Änderung nicht mehr: Die beim Beenden offenen Tabs werden so gespeichert, wie sie dann sind, und die Sitzung wird vor dem Prozessende geschrieben statt gegen ein 200-ms-Limit zu laufen

<!-- es -->
Salir justo después de abrir, cerrar o mover una pestaña ya no pierde ese cambio: las pestañas abiertas al salir se guardan tal como están entonces y la sesión se escribe antes de que termine el proceso, sin competir con un límite de cierre de 200 ms

<!-- fr -->
Quitter juste après avoir ouvert, fermé ou déplacé un onglet ne perd plus ce changement : les onglets ouverts à la fermeture sont enregistrés tels quels et la session est écrite avant la fin du processus, sans courir contre une limite d'arrêt de 200 ms

<!-- pt-BR -->
Sair logo após abrir, fechar ou mover uma aba não perde mais essa alteração: as abas abertas ao sair são salvas como estão então e a sessão é gravada antes de o processo terminar, sem competir com um limite de encerramento de 200 ms

<!-- ru -->
Выход сразу после открытия, закрытия или перемещения вкладки больше не теряет это изменение: вкладки, открытые при выходе, сохраняются как есть, а сеанс записывается до завершения процесса, а не в гонке с лимитом завершения в 200 мс

<!-- th -->
การออกทันทีหลังเปิด ปิด หรือย้ายแท็บจะไม่ทำให้การเปลี่ยนแปลงนั้นหายไปอีกต่อไป แท็บที่เปิดอยู่ตอนออกจะถูกบันทึกตามสภาพในขณะนั้น และเซสชันจะถูกเขียนก่อนกระบวนการสิ้นสุด โดยไม่ต้องแข่งกับขีดจำกัดการปิด 200 มิลลิวินาที
