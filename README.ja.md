<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="112" alt="Tetra ロゴ"></p>

<h1 align="center">Tetra</h1>

<p align="center"><b>最大4ペインの Windows ファイルエクスプローラー。</b><br>
Rust、GPUI、実行ファイルひとつ。</p>

<p align="center">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="最新リリース"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-14343A" alt="Windows 10 / 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="AGPL-3.0"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a>
</p>

> **Tetra は [Koimsurai](https://github.com/Koimsurai) さんの
> [Arke](https://github.com/Koimsurai/Arke) のフォークです。**
> オリジナルリポジトリ: **https://github.com/Koimsurai/Arke**
>
> 高速で丁寧に作られたファイルエクスプローラーを AGPL-3.0 で公開して
> くださった Arke の作者と貢献者の皆さまに感謝します。Tetra は Arke が
> あったからこそ生まれました。Arke の著作権表示、`LICENSE`、サードパーティ
> 通知ファイルはそのまま維持しています。

<p align="center"><img src=".github/assets/tetra-hero.webp" alt="Tetra メインウィンドウ" width="860"></p>

<p align="center"><a href=".github/assets/tetra-promo-ja.mp4"><img src=".github/assets/tetra-promo-ja.jpg" alt="60秒の紹介動画を見る" width="300"></a><br>
<b>▶ 60秒の紹介動画を見る</b>（<a href=".github/assets/tetra-promo-en.mp4">英語版</a>もあります）</p>

## Tetra が加えるもの

Arke の速さと完成度を保ちながら、マルチペインのパワーツールとして育てています。

- **最大4ペイン** — 1、横2、縦2、2×2、3ペインを1タブに
- **自由なお気に入り** — 実際の作業に合わせて組めるグループ
- **Panegrid/Maguro からの移植** — 作者の以前のエクスプローラーの機能をひとつに
- **ティールのアイデンティティ** — Tetra ティール（ライト `#0F766E` / ダーク
  `#2DD4BF`）と Pretendard JP
- **署名付き自動アップデート** — このリポジトリのリリースから取得し、内蔵
  キーの minisign 署名が有効な場合のみインストール

専用インデックスサービスによる即時検索、Quick Look プレビュー、分割比較、
テーマ、ポータブルな単一実行ファイルなど、Arke の良さはそのままです。

<table>
  <tr>
    <td><img src=".github/assets/tetra-hero.webp" alt="4ペインを1タブに"></td>
    <td><img src=".github/assets/tetra-photos.webp" alt="フォトウォール"></td>
  </tr>
  <tr>
    <td align="center"><sub>4ペインを1タブに</sub></td>
    <td align="center"><sub>フォトウォール</sub></td>
  </tr>
  <tr>
    <td><img src=".github/assets/tetra-dark.webp" alt="ダークテーマの分割表示"></td>
    <td><img src=".github/assets/tetra-design.webp" alt="アイコングリッド"></td>
  </tr>
  <tr>
    <td align="center"><sub>ダークテーマの分割表示</sub></td>
    <td align="center"><sub>アイコングリッド</sub></td>
  </tr>
</table>

<sub>スクリーンショットはデモライブラリを使って Tetra 自身で撮影しました。</sub>

## ダウンロード

最新ビルドは [GitHub Releases](https://github.com/Samek86/Tetra/releases)
からどうぞ。Tetra は単一の実行ファイルで、インストーラーは不要です。

Tetra は約1時間ごとにこのリポジトリのリリースを確認します。自動確認は
既定で有効で、**設定 › Tetra について・アップデート › 自動アップデート**
で無効化できます。アップデートは、内蔵リリースキーの minisign 署名が
有効な場合にのみインストールされます。exe はまだ Authenticode 署名されて
いないため、初回実行時に Windows SmartScreen の警告が出る場合があります。

設定とログは `%APPDATA%\Tetra` と `%LOCALAPPDATA%\Tetra` に保存され、
インストール済みの Arke には影響しません。

## ソースからビルド

Tetra は Windows 専用です。Windows 10 / 11、MSVC ビルドツール、rustup が
必要です。

```bash
cargo tetra                    # 実行（cargo run --bin tetra のエイリアス）
cargo nextest run --workspace  # テスト
```

他の OS では `ARKE_UNPORTED=1` を設定しない限り app クレートはビルドを
拒否します。これは共有コードのコンパイル確認用で、Linux / macOS で動く
ビルドではありません。`tetra-indexd` は NTFS マスターファイルテーブルを
読むため Windows 専用です。

## 方向性

4ペイン、自由なお気に入り、Panegrid/Maguro 移植など、このフォークの
方向性は [docs/plan.md](docs/plan.md) に書かれています。

## ライセンス

Arke と同じ [AGPL-3.0](LICENSE) です。Tetra は
[https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra)
で維持される個人フォークです。上流:
[https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke)。
