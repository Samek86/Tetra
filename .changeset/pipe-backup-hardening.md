---
default: patch
---

The background Tetra pipe now only accepts the same Windows user, and Tetra verifies the pipe really belongs to Tetra before sending it a folder or API request. If the saved previous folder-handler backup is damaged, Tetra now stops and shows an error instead of silently treating it as no backup and losing the record of the previous handler.

<!-- ja -->
バックグラウンドの Tetra パイプは、同じ Windows ユーザーからの接続だけを受け付けるようになりました。また、フォルダーや API リクエストを送信する前に、そのパイプが本当に Tetra のものであることを確認します。保存されている以前のフォルダーハンドラーのバックアップが破損している場合は、バックアップがないものとして黙って扱い、以前のハンドラーの記録を失うのではなく、処理を停止してエラーを表示します。

<!-- ko -->
백그라운드 Tetra 파이프가 이제 같은 Windows 사용자만 허용하며, Tetra는 폴더나 API 요청을 보내기 전에 파이프가 실제로 Tetra의 것인지 확인합니다. 저장된 이전 폴더 처리기의 백업이 손상된 경우 백업이 없는 것으로 조용히 간주하여 이전 처리기 기록을 잃는 대신 중지하고 오류를 표시합니다.

<!-- zh-TW -->
背景 Tetra 管道現在只接受同一位 Windows 使用者，且 Tetra 會先確認管道確實屬於 Tetra，才傳送資料夾或 API 請求。若先前儲存的資料夾處理程式備份損壞，Tetra 現在會停止並顯示錯誤，不再默默當作沒有備份而遺失先前處理程式的紀錄。

<!-- zh-CN -->
后台 Tetra 管道现在只接受同一位 Windows 用户，且 Tetra 会先确认管道确实属于 Tetra，才发送文件夹或 API 请求。若先前保存的文件夹处理程序备份损坏，Tetra 现在会停止并显示错误，不再默默当作没有备份而丢失先前处理程序的记录。

<!-- de -->
Die Hintergrund-Pipe von Tetra akzeptiert jetzt nur noch denselben Windows-Benutzer, und Tetra prüft vor dem Senden eines Ordners oder einer API-Anforderung, ob die Pipe tatsächlich zu Tetra gehört. Ist die gespeicherte Sicherung des vorherigen Ordner-Handlers beschädigt, hält Tetra jetzt an und zeigt einen Fehler an, statt sie stillschweigend als nicht vorhanden zu behandeln und den Datensatz des vorherigen Handlers zu verlieren.

<!-- es -->
La canalización de Tetra en segundo plano ahora solo acepta al mismo usuario de Windows, y Tetra comprueba que la canalización pertenece realmente a Tetra antes de enviarle una carpeta o una solicitud de API. Si la copia de seguridad guardada del controlador de carpetas anterior está dañada, Tetra ahora se detiene y muestra un error, en lugar de considerarla silenciosamente como inexistente y perder el registro del controlador anterior.

<!-- fr -->
Le canal nommé Tetra en arrière-plan n’accepte désormais que le même utilisateur Windows, et Tetra vérifie que le canal appartient bien à Tetra avant de lui envoyer un dossier ou une requête d’API. Si la sauvegarde enregistrée du gestionnaire de dossiers précédent est endommagée, Tetra s’arrête désormais et affiche une erreur au lieu de considérer silencieusement qu’il n’existe aucune sauvegarde et de perdre la trace du gestionnaire précédent.

<!-- pt-BR -->
O pipe do Tetra em segundo plano agora só aceita o mesmo usuário do Windows, e o Tetra verifica se o pipe realmente pertence ao Tetra antes de enviar a ele uma pasta ou solicitação de API. Se o backup salvo do manipulador de pastas anterior estiver danificado, o Tetra agora para e mostra um erro, em vez de tratá-lo silenciosamente como se não houvesse backup e perder o registro do manipulador anterior.

<!-- ru -->
Фоновый канал Tetra теперь разрешает подключение только тому же пользователю Windows, а перед отправкой папки или запроса API Tetra проверяет, что канал действительно принадлежит Tetra. Если сохраненная резервная копия предыдущего обработчика папок повреждена, Tetra теперь останавливается и показывает ошибку, вместо того чтобы молча считать, что копии нет, и терять сведения о предыдущем обработчике.
