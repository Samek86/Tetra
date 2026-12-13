---
default: patch
---

Excel tidy no longer overwrites a workbook that changed on disk while it was being tidied, never overwrites an existing backup (numbered backups instead), and does not recreate a deleted folder. Dialog jump now checks that the file dialog is still in front with its filename box focused before typing the path and before pressing Enter, so a path can't land in another program.

<!-- ja -->
Excel の整理では、整理中にディスク上で変更されたワークブックを上書きしなくなりました。既存のバックアップも上書きせず（代わりに番号付きバックアップを作成）、削除されたフォルダーを再作成しません。ダイアログジャンプは、パスを入力する前と Enter を押す前に、ファイルダイアログがまだ前面にあり、ファイル名の入力欄にフォーカスがあることを確認するようになりました。パスが別のプログラムに入力されることはありません。

<!-- ko -->
Excel 정리가 진행되는 동안 디스크에서 변경된 통합 문서를 덮어쓰지 않으며, 기존 백업도 절대 덮어쓰지 않고(대신 번호가 매겨진 백업 생성) 삭제된 폴더를 다시 만들지 않습니다. 대화 상자 점프는 이제 경로를 입력하기 전과 Enter를 누르기 전에 파일 대화 상자가 여전히 앞에 있고 파일 이름 상자에 포커스가 있는지 확인하여 경로가 다른 프로그램에 입력되지 않도록 합니다.

<!-- zh-TW -->
Excel 整理不再覆寫整理期間已在磁碟上變更的活頁簿，永不覆寫既有備份（改用編號備份），也不會重建已刪除的資料夾。對話框跳轉現在會在輸入路徑與按下 Enter 前，確認檔案對話框仍在前景且檔名欄位具有焦點，避免路徑落入其他程式。

<!-- zh-CN -->
Excel 整理不再覆盖整理期间已在磁盘上更改的工作簿，永不覆盖已有备份（改用编号备份），也不会重建已删除的文件夹。对话框跳转现在会在输入路径与按下 Enter 前，确认文件对话框仍在前台且文件名框具有焦点，避免路径落入其他程序。
