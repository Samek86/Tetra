---
default: patch
---

Remote and preview hardening: a WebDAV listing that drips in too slowly now times out instead of holding its thread, renaming a file over SFTP can no longer replace a file created in the meantime (where the server supports it), a phone that stops answering no longer queues up stale requests behind it, and Office documents and EPUB books with an oversized internal directory are refused before they are read.

<!-- ja -->
リモートとプレビューの堅牢化: 少しずつしか届かない WebDAV の一覧取得はスレッドを占有せずタイムアウトするようになり、SFTP でのファイル名変更は（サーバーが対応していれば）その間に作られたファイルを置き換えなくなり、応答しなくなったスマートフォンの後ろに古いリクエストが溜まらなくなり、内部ディレクトリが大きすぎる Office ドキュメントや EPUB は読み込む前に拒否されます。

<!-- ko -->
원격·미리보기 강화: 조금씩 흘러 들어오는 WebDAV 목록 조회는 스레드를 붙잡지 않고 시간 초과로 끝나고, SFTP 파일 이름 바꾸기는 (서버가 지원하면) 그사이 만들어진 파일을 덮어쓰지 않으며, 응답을 멈춘 휴대폰 뒤에 낡은 요청이 쌓이지 않고, 내부 디렉터리가 비정상적으로 큰 Office 문서와 EPUB은 읽기 전에 거부됩니다.

<!-- zh-TW -->
遠端與預覽強化：緩慢滴入的 WebDAV 清單現在會逾時結束，不再佔住執行緒；透過 SFTP 重新命名檔案時（伺服器支援的情況下）不會再覆蓋期間建立的檔案；停止回應的手機後方不再堆積過時的請求；內部目錄異常龐大的 Office 文件與 EPUB 會在讀取前被拒絕。

<!-- zh-CN -->
远程与预览强化：缓慢滴入的 WebDAV 列表现在会超时结束，不再占用线程；通过 SFTP 重命名文件时（在服务器支持的情况下）不会再覆盖期间创建的文件；停止响应的手机后方不再堆积过时的请求；内部目录异常庞大的 Office 文档和 EPUB 会在读取前被拒绝。

<!-- de -->
Härtung für Remote und Vorschau: Eine WebDAV-Liste, die nur tröpfchenweise eintrifft, läuft jetzt in einen Timeout, statt ihren Thread zu blockieren; das Umbenennen einer Datei über SFTP ersetzt keine inzwischen erstellte Datei mehr (wo der Server es unterstützt); hinter einem Telefon, das nicht mehr antwortet, stauen sich keine veralteten Anfragen mehr; und Office-Dokumente und EPUB-Bücher mit einem übergroßen internen Verzeichnis werden abgelehnt, bevor sie gelesen werden.

<!-- es -->
Refuerzo de remoto y vista previa: un listado WebDAV que llega gota a gota ahora agota el tiempo de espera en lugar de retener su hilo; renombrar un archivo por SFTP ya no puede reemplazar un archivo creado entretanto (donde el servidor lo admite); un teléfono que deja de responder ya no acumula solicitudes obsoletas detrás de él; y los documentos de Office y libros EPUB con un directorio interno desmesurado se rechazan antes de leerse.

<!-- fr -->
Renforcement du distant et de l’aperçu : une liste WebDAV qui arrive au compte-gouttes expire désormais au lieu de retenir son thread ; renommer un fichier via SFTP ne peut plus remplacer un fichier créé entre-temps (là où le serveur le permet) ; un téléphone qui ne répond plus n’accumule plus de requêtes périmées derrière lui ; et les documents Office et livres EPUB dont le répertoire interne est démesuré sont refusés avant d’être lus.

<!-- pt-BR -->
Reforço de remoto e pré-visualização: uma listagem WebDAV que chega gota a gota agora expira em vez de segurar sua thread; renomear um arquivo por SFTP não pode mais substituir um arquivo criado nesse meio-tempo (onde o servidor oferece suporte); um telefone que para de responder não acumula mais solicitações obsoletas atrás dele; e documentos do Office e livros EPUB com um diretório interno exagerado são recusados antes de serem lidos.

<!-- ru -->
Усиление удалённого доступа и предпросмотра: список WebDAV, поступающий по капле, теперь завершается по тайм-ауту, а не удерживает поток; переименование файла по SFTP больше не может заменить файл, созданный тем временем (где сервер это поддерживает); переставший отвечать телефон больше не накапливает за собой устаревшие запросы; а документы Office и книги EPUB с непомерно большим внутренним каталогом отклоняются до чтения.
