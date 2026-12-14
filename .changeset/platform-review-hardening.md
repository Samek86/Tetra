---
default: patch
---

Hardening from a platform review: a crafted or corrupt NTFS volume can no longer exhaust the index service's memory, and a crashed connection no longer wedges it. Registering or restoring the folder handler is serialised across Tetra processes, and only Tetra's own release file names count as Tetra's registration. A folder whose opening Tetra does not answer in time goes back to File Explorer instead of being lost. Installing or removing the background service is refused while a DLL sits beside Tetra, which ships none.

<!-- ja -->
プラットフォームレビューに基づく堅牢化です。細工された、または破損した NTFS ボリュームでインデックスサービスのメモリを使い果たすことはできなくなり、接続がクラッシュしてもサービスが固まらなくなりました。フォルダーハンドラーの登録と復元は Tetra のプロセス間で直列化され、Tetra 自身のリリースファイル名だけが Tetra の登録として扱われます。Tetra が時間内に応答しなかったフォルダーは、失われるのではなくエクスプローラーに戻されます。Tetra は DLL を同梱しないため、Tetra の隣に DLL がある間はバックグラウンドサービスのインストールと削除が拒否されます。

<!-- ko -->
플랫폼 리뷰에 따른 강화입니다. 조작되거나 손상된 NTFS 볼륨이 더 이상 인덱스 서비스의 메모리를 고갈시킬 수 없고, 연결이 충돌해도 서비스가 멈추지 않습니다. 폴더 핸들러 등록과 복원은 Tetra 프로세스 간에 직렬화되며, Tetra 자체의 릴리스 파일 이름만 Tetra의 등록으로 취급됩니다. Tetra가 시간 안에 응답하지 않은 폴더는 사라지는 대신 파일 탐색기로 돌아갑니다. Tetra는 DLL을 함께 제공하지 않으므로, Tetra 옆에 DLL이 있는 동안에는 백그라운드 서비스 설치와 제거가 거부됩니다.

<!-- zh-TW -->
平台審查後的強化：特製或損壞的 NTFS 磁碟區再也無法耗盡索引服務的記憶體，連線當機也不會讓服務卡住。資料夾處理常式的註冊與還原會在 Tetra 程序之間序列化，且只有 Tetra 自己的發行檔案名稱才算 Tetra 的註冊。Tetra 未及時回應的資料夾會回到檔案總管，而不是消失。Tetra 不附帶任何 DLL，因此 Tetra 旁邊有 DLL 時，會拒絕安裝或移除背景服務。

<!-- zh-CN -->
平台审查后的强化：特制或损坏的 NTFS 卷再也无法耗尽索引服务的内存，连接崩溃也不会让服务卡住。文件夹处理程序的注册与还原会在 Tetra 进程之间序列化，且只有 Tetra 自己的发布文件名称才算 Tetra 的注册。Tetra 未及时响应的文件夹会回到文件资源管理器，而不是消失。Tetra 不附带任何 DLL，因此 Tetra 旁边有 DLL 时，会拒绝安装或移除后台服务。

<!-- de -->
Härtung aus einer Plattformprüfung: Ein präpariertes oder beschädigtes NTFS-Volume kann den Speicher des Indexdiensts nicht mehr erschöpfen, und eine abgestürzte Verbindung blockiert ihn nicht mehr. Das Registrieren oder Wiederherstellen des Ordner-Handlers wird zwischen Tetra-Prozessen serialisiert, und nur Tetras eigene Release-Dateinamen zählen als Tetras Registrierung. Ein Ordner, dessen Öffnen Tetra nicht rechtzeitig beantwortet, geht an den Datei-Explorer zurück, statt verloren zu gehen. Das Installieren oder Entfernen des Hintergrunddiensts wird verweigert, solange eine DLL neben Tetra liegt, das keine mitliefert.

<!-- es -->
Endurecimiento tras una revisión de la plataforma: un volumen NTFS manipulado o dañado ya no puede agotar la memoria del servicio de índice, y una conexión que falla ya no lo bloquea. El registro o la restauración del controlador de carpetas se serializa entre los procesos de Tetra, y solo los nombres de archivo de las versiones de Tetra cuentan como registro de Tetra. Una carpeta cuya apertura Tetra no responde a tiempo vuelve al Explorador de archivos en lugar de perderse. La instalación o eliminación del servicio en segundo plano se rechaza mientras haya una DLL junto a Tetra, que no incluye ninguna.

<!-- fr -->
Durcissement issu d’une revue de la plateforme : un volume NTFS piégé ou corrompu ne peut plus épuiser la mémoire du service d’index, et une connexion qui plante ne le bloque plus. L’enregistrement ou la restauration du gestionnaire de dossiers est sérialisé entre les processus Tetra, et seuls les noms de fichiers des versions de Tetra comptent comme enregistrement de Tetra. Un dossier dont Tetra ne répond pas à temps à l’ouverture retourne à l’Explorateur de fichiers au lieu d’être perdu. L’installation ou la suppression du service d’arrière-plan est refusée tant qu’une DLL se trouve à côté de Tetra, qui n’en fournit aucune.

<!-- pt-BR -->
Reforço a partir de uma revisão da plataforma: um volume NTFS adulterado ou corrompido não pode mais esgotar a memória do serviço de índice, e uma conexão que falha não o trava mais. O registro ou a restauração do manipulador de pastas é serializado entre os processos do Tetra, e apenas os nomes de arquivo das versões do Tetra contam como registro do Tetra. Uma pasta cuja abertura o Tetra não responde a tempo volta para o Explorador de Arquivos em vez de se perder. A instalação ou remoção do serviço em segundo plano é recusada enquanto houver uma DLL ao lado do Tetra, que não inclui nenhuma.

<!-- ru -->
Усиление по итогам проверки платформы: специально подготовленный или повреждённый том NTFS больше не может исчерпать память службы индексации, а аварийное соединение больше её не блокирует. Регистрация и восстановление обработчика папок сериализуются между процессами Tetra, и только имена файлов собственных выпусков Tetra считаются регистрацией Tetra. Папка, на открытие которой Tetra не ответила вовремя, возвращается в проводник, а не теряется. Установка или удаление фоновой службы отклоняется, пока рядом с Tetra лежит DLL, которых Tetra не поставляет.
