---
default: patch
---

"Open folders in Tetra" no longer registers Tetra machine-wide from a per-user install, and never asks for administrator approval for it: that registration would have pointed every account at an exe one user can replace. Programs run as administrator keep opening File Explorer for a per-user install (Settings says so, and an all-users install changes it); the all-users registration now also says who may start and call Tetra's COM class instead of leaving it to the machine defaults

<!-- ja -->
「Tetra でフォルダーを開く」は、ユーザー単位のインストールでは Tetra をコンピューター全体に登録しなくなり、そのための管理者承認も求めません。この登録を行うと、すべてのアカウントが、1 人のユーザーでも置き換えられる exe を参照してしまうためです。ユーザー単位のインストールでは、管理者として実行されたプログラムは引き続きエクスプローラーでフォルダーを開きます（設定にその旨が表示され、全ユーザー向けインストールでは動作が変わります）。全ユーザー向けの登録では、Tetra の COM クラスを開始・呼び出しできるユーザーも、コンピューターの既定値に任せず明示するようになりました。

<!-- ko -->
'Tetra에서 폴더 열기'가 사용자별 설치에서 더 이상 Tetra를 컴퓨터 전체에 등록하지 않으며 이를 위해 관리자 승인을 요청하지도 않습니다. 그런 등록을 하면 모든 계정이 한 사용자가 바꿀 수 있는 exe를 가리키게 되기 때문입니다. 사용자별 설치에서는 관리자 권한으로 실행한 프로그램이 계속 파일 탐색기로 폴더를 엽니다(설정에 이 내용이 표시되며 모든 사용자용 설치로 바꾸면 동작이 달라집니다). 모든 사용자용 등록은 이제 컴퓨터 기본값에 맡기지 않고 Tetra의 COM 클래스를 시작하고 호출할 수 있는 사용자도 명시합니다.

<!-- zh-TW -->
「用 Tetra 開啟資料夾」不再從單一使用者安裝把 Tetra 註冊到整台電腦，也不再為此要求系統管理員核准：那樣的註冊會讓所有帳戶指向一個單一使用者就能替換的 exe。單一使用者安裝時，以系統管理員執行的程式仍會用檔案總管開（設定裡會說明，改為所有使用者安裝即可改變）；所有使用者安裝的註冊現在也會明定誰可以啟動和呼叫 Tetra 的 COM 類別，不再交給電腦的預設值

<!-- zh-CN -->
“用 Tetra 打开文件夹”不再从单用户安装把 Tetra 注册到整台电脑，也不再为此要求管理员批准：那样的注册会让所有账户指向一个单用户就能替换的 exe。单用户安装时，以管理员身份运行的程序仍会用文件资源管理器打开（设置里会说明，改为所有用户安装即可改变）；所有用户安装的注册现在也会明定谁可以启动和调用 Tetra 的 COM 类，不再交给电脑的默认值
