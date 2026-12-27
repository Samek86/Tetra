<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">Windows 向けの高速マルチペインファイルエクスプローラー。</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/Windows%20版をダウンロード-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 版をダウンロード"></a> <a href="https://samek86.github.io/Tetra/help/ja/"><img src="https://img.shields.io/badge/%E3%83%98%E3%83%AB%E3%83%97%E3%83%BB%E4%BD%BF%E3%81%84%E6%96%B9%E3%82%AC%E3%82%A4%E3%83%89-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="ヘルプ・使い方ガイド"></a></p>

> **Tetra は [Koimsurai](https://github.com/Koimsurai) さんの [Arke](https://github.com/Koimsurai/Arke) のフォークです。** オリジナルリポジトリ: **https://github.com/Koimsurai/Arke**

高速で丁寧に作られたファイルエクスプローラーを AGPL-3.0 で公開してくださった Arke の作者と貢献者の皆さまに感謝します。Tetra は Arke があったからこそ生まれました。Arke の著作権表示、`LICENSE`、サードパーティ通知ファイルはそのまま維持しています。

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><a href="README.md">English</a> | <strong>日本語</strong> | <a href="README.ko.md">한국어</a> | <a href="README.zh-TW.md">繁體中文</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.de.md">Deutsch</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.ru.md">Русский</a> | <a href="README.fr.md">Français</a> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images-v13/ja/dark.png">
    <img src="docs/images-v13/ja/hero.png" alt="Tetra メインウィンドウ、4ペイン" width="860">
  </picture>
</p>

Tetra は Arke の速さと完成度を保ちながら、マルチペインのパワーツールとして育てています。1タブに最大4フォルダ、ブラウザのブックマークのように整理できるお気に入り、そして作者の以前のエクスプローラー（Panegrid / Maguro）で便利だった機能を取り戻しました。

インストーラー不要、実行ファイルひとつ。設定は `%APPDATA%\Tetra` に置くので、インストール済みの Arke には触れません。更新はこのリポジトリのリリースから取得し、確認は1日最大1回、内蔵キーによる minisign 署名が有効な場合のみインストールされます。

> **ヒント：フォルダ内の何もない場所をダブルクリックすると、親フォルダへ移動します。**「上へ」ボタンまで手を伸ばす必要はありません。ファイル一覧（詳細／アイコン表示）の空白部分をダブルクリックするだけで、1つ上の階層へ移動します。初期設定で有効です。不要な場合は設定でオフにできます。

## 機能

### 1. 1タブに最大4ペイン

タブを1、横2、縦2、2×2、3ペインに分割できます。検索ボックスの右にある **→** と **↓** ボタンでアクティブなペインを右や下に複製でき、アクセントカラーで見つけやすくしています。各ペインがフォルダ・表示・選択を個別に保持します。

<p align="center"><img src="docs/images-v13/ja/hero.png" alt="1タブに4ペイン" width="760"></p>

<p align="center"><img src="docs/images-v13/ja/panes.png" alt="3ペインレイアウト" width="760"></p>

### 2. ブラウザのブックマークのようなお気に入り — 1つのリスト、3つの置き場所

Work、Media、Design のように、実際の作業に合わせてフォルダをグループ化できます。並べ替え・名前変更・入れ子も自由です。お気に入りは1つだけです。タブ、ペイン、Ctrl+D ポップアップ、ドラッグのどこから追加しても、同じ場所に入ります。

お気に入りバーは、上のチップ列、左側のツリー、右側のツリーから選べます。設定画面か歯車メニューで切り替えられます。サイドのツリーにはクイックアクセス、PC、ネットワーク、自分のグループが並び、端をドラッグして幅を変えられます（ダブルクリックで初期値）。使わないグループは折りたためます。ホバーするとフルパスが表示されます。

<p align="center"><img src="docs/images-v13/ja/favorites-top.png" alt="上のお気に入りバー" width="760"></p>

<p align="center"><img src="docs/images-v13/ja/favorites-left.png" alt="左のお気に入りツリー" width="760"></p>

<p align="center"><img src="docs/images-v13/ja/favorites-right.png" alt="右のお気に入りツリー" width="760"></p>

PC にはデスクトップ、ダウンロード、ドキュメント、ピクチャ、ミュージック、ビデオが最初から入っています。使わないものは右クリックで隠せます。隠した項目はお気に入り管理に薄く表示され、右クリックで戻せます。

新しいタブのホームには、同じお気に入りがグループごとのセクションで表示されます。グループなしが先頭、次にグループ名の下にカードが並び、折りたたんだグループはタイトルだけになります。フォルダだけでなくファイルもお気に入りにできます。

<p align="center"><img src="docs/images-v13/ja/favorites-home.png" alt="お気に入りグループのある新しいタブのホーム" width="760"></p>

### 3. Ctrl+D でお気に入りに追加

**Ctrl+D** を押すと、Chrome でブックマークするような小さなポップアップで名前とグループを選べます。Enter で確定、Esc でキャンセル。すでにお気に入りなら、同じポップアップでグループ移動や削除もできます。

<p align="center"><img src="docs/images-v13/ja/favorite-popup.png" alt="お気に入り追加ポップアップ" width="760"></p>

### 4. 縦タブ — 横タブも選べます

タブは初期設定では左端に縦に並ぶので、何枚開いてもフォルダ名が読めます。現在地はアクセントカラーのタブひとつだけが示し、他は静かにしています。

<p align="center"><img src="docs/images-v13/ja/photos.png" alt="縦タブと写真ウォール" width="760"></p>

慣れた横並びがよければ、設定で上部の横タブに切り替えられます。色・ロック・分割はそのまま使えます。

<p align="center"><img src="docs/images-v13/ja/tabs-horizontal.png" alt="上部の横タブ" width="760"></p>

### 5. タブの色とロック

タブを右クリックすると、8色から選んで色を付けられます。よく使うタブがひと目で分かります。同じメニューでタブをロックもできます。ロックしたタブは Ctrl+W や「他のタブを閉じる」「すべてのタブを閉じる」でも閉じられません。色とロックはセッションに保存されます。

<p align="center"><img src="docs/images-v13/ja/tab-colors.png" alt="色付き・ロック済みタブ" width="760"></p>

### 6. ついてくるフォルダツリー

**Ctrl+Shift+E**（または歯車メニュー）で、タブの横にフォルダツリーを表示します。ツリーはひとつだけで、アクティブなペインについてきます。ペインを切り替えるとそのフォルダまで展開し直します。ツリーでフォルダをクリックするとアクティブなペインが移動します。既定はオフです。

<p align="center"><img src="docs/images-v13/ja/tree.png" alt="フォルダツリーパネル" width="760"></p>

### 7. ファイルバスケット

あちこちのファイルを小さな最前面バスケットに集めて、まとめて任意のペインへコピー・移動できます。バスケットウィンドウへドラッグ＆ドロップするか、メニューから選択中のファイルを追加します。作業中もバスケットは他のウィンドウの上に残ります。

<p align="center"><img src="docs/images-v13/ja/basket.png" alt="ファイルバスケット" width="760"></p>

### 8. フォルダ比較

**Ctrl+Shift+D** で2つのフォルダを並べて比較できます。ファイルには Newer / Older / Only here のバッジが付き、フッターに差分の数が表示されるので、まとめて選択して同期できます。

<p align="center"><img src="docs/images-v13/ja/compare.png" alt="フォルダ比較" width="760"></p>

### 9. Arke ベースの速さ

Tetra は Rust 製で、高速な GPUI ファイルエクスプローラー Arke の上に作られています。独自のインデックスサービスによる即時検索や Quick Look プレビューもそのまま。速さは Arke のもの、4ペイン・お気に入りグループ・ツリー・バスケットが Tetra の追加です。

### 10. ダークテーマとアクセントカラー

ライト／ダークテーマに Tetra ティール（ライト `#0F766E` / ダーク `#2DD4BF`）。アクセントカラーを自分で選べば、分割ボタン・選択・ハイライトもそれに従います。

<p align="center"><img src="docs/images-v13/ja/dark.png" alt="ダークテーマ" width="760"></p>

### 11. 11言語で、すぐ使える

初回起動時に、以前のファイルマネージャー、外観、フォルダの開き方、クイックアクセスの取り込みをいくつか尋ね、Tetra の追加機能も紹介します。言語はその場で選べて、UI 全体が即座に切り替わります。

<p align="center"><img src="docs/images-v13/ja/onboarding.png" alt="ウェルカム画面" width="760"></p>

<sub>スクリーンショットはデモライブラリを使い、Tetra 自身から撮影しました。</sub>

## ダウンロード

最新ビルドは [GitHub Releases](https://github.com/Samek86/Tetra/releases) からどうぞ。Tetra は実行ファイルひとつ（`Tetra.exe`）で、インストーラーは不要です。exe はまだ Authenticode 署名されていないため、初回起動時に Windows SmartScreen の警告が出る場合があります。

## キーボードショートカット

| Key | Action |
| --- | --- |
| 空白部分をダブルクリック | 親フォルダへ移動 |
| `Ctrl+D` | お気に入りに追加（名前＋グループのポップアップ） |
| `Ctrl+Shift+E` | フォルダツリーの表示／非表示 |
| `Ctrl+Shift+D` | フォルダ比較 |
| `Ctrl+T` | 新しいタブ |
| `Ctrl+W` | タブを閉じる |
| `Ctrl+Shift+T` | 閉じたタブを再度開く |
| `Ctrl+Shift+A` | 開いているタブと最近閉じたタブを検索 |
| `Ctrl+Shift+P` | コマンドパレット |
| `Ctrl+L` | パスの編集 |
| `Ctrl+F` | このフォルダの絞り込み／検索 |
| `Ctrl+Shift+F` | サブフォルダまで検索 |
| `Ctrl+K` | このPCを検索 |
| `Space` | Quick Look プレビュー |
| `F2` | 名前の変更 |
| `Ctrl+Shift+N` | 新しいフォルダ |
| `Ctrl+Shift+C` | パスをコピー |
| `Ctrl+Shift+B` | お気に入りバーの表示／非表示 |
| `Ctrl+Shift+O` | お気に入りの管理 |
| `Alt+C` / `Alt+M` | 他のペインへコピー／移動 |
| `Ctrl+,` | 設定 |

全リストは [docs/keyboard.md](docs/keyboard.md) にあります。ショートカットはすべて設定で変更できます。

## ソースからビルド

Tetra は Windows 専用です。Windows 10 / 11、MSVC ビルドツール、rustup が必要です。

```bash
cargo tetra                    # 実行（cargo run --bin tetra のエイリアス）
cargo nextest run --workspace  # テスト
```

他の OS では `ARKE_UNPORTED=1` を設定しない限り app クレートはビルドを拒否します。このスイッチは共有コードのコンパイル確認用で、動作する Linux / macOS ビルドではありません。

## ライセンス

[AGPL-3.0](LICENSE)、Arke と同じです。Tetra は [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra) で維持している個人フォークです。アップストリーム: [https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke)。
