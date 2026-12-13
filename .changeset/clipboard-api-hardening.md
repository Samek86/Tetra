---
default: patch
---

Alt+Z no longer runs programs from the clipboard: a copied program, script or shortcut opens its folder with the file selected instead of executing it. The integration API now runs only an allowlist of navigation and view commands; terminals (including the administrator terminal), opening the selection, clipboard commands, rename and closing tabs or panes are refused.

<!-- ja -->
Alt+Z でクリップボード内のプログラムを実行しなくなりました。コピーしたプログラム、スクリプト、ショートカットは、実行する代わりにそのフォルダーを開いてファイルを選択します。統合 API は、ナビゲーションと表示コマンドの許可リストにあるものだけを実行するようになりました。ターミナル（管理者ターミナルを含む）、選択項目を開く操作、クリップボードコマンド、名前の変更、タブやペインを閉じる操作は拒否されます。

<!-- ko -->
Alt+Z가 더 이상 클립보드의 프로그램을 실행하지 않습니다. 복사한 프로그램, 스크립트, 바로 가기는 실행하는 대신 해당 폴더를 열고 파일을 선택합니다. 통합 API는 이제 탐색 및 보기 명령의 허용 목록만 실행합니다. 터미널(관리자 터미널 포함), 선택 항목 열기, 클립보드 명령, 이름 바꾸기, 탭이나 창 닫기는 거부됩니다.

<!-- zh-TW -->
Alt+Z 不再執行剪貼簿中的程式：複製的程式、指令碼或捷徑會改為開啟其資料夾並選取該檔案，不會直接執行。整合 API 現在只允許導覽與檢視類指令；終端機（含系統管理員終端機）、開啟選取項目、剪貼簿指令、重新命名與關閉分頁或窗格都會被拒絕。

<!-- zh-CN -->
Alt+Z 不再运行剪贴板中的程序：复制的程序、脚本或快捷方式会改为打开其文件夹并选中该文件，不会直接执行。集成 API 现在只允许导航与视图类命令；终端（包括管理员终端）、打开所选项目、剪贴板命令、重命名与关闭标签页或窗格都会被拒绝。
