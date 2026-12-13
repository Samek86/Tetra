# Changesets

One file per user-visible change (the changesets and knope format), in English with a
Japanese, Korean, Traditional Chinese and Simplified Chinese translation, since Tetra shows
the notes in the user's language (Settings › About › What's new). The other UI languages
(German, Spanish, French, Brazilian Portuguese, Russian) may be added the same way; without
a block they read in English under their own section headings:

```md
---
default: minor
---

Tabs can be reordered by dragging

<!-- ja -->
タブはドラッグで並べ替えられます

<!-- ko -->
탭을 드래그하여 순서를 바꿀 수 있습니다

<!-- zh-TW -->
分頁可以拖曳排序

<!-- zh-CN -->
标签页可以拖动排序

<!-- de -->
Registerkarten lassen sich durch Ziehen neu anordnen
```

`default` is `patch` (fix), `minor` (feature) or `major` (breaking). Create one with
`cargo xtask change minor "..." --ja "..." --ko "..." --zh-TW "..." --zh-CN "..."` (any of
`--de`, `--es`, `--fr`, `--pt-BR`, `--ru` may be added); `cargo xtask status` lists the ones
still missing a required translation (ja, ko, zh-TW, zh-CN) and how many would read in English
in each optional language, and `cargo xtask version` (which needs the required ones) writes
them into `CHANGELOG.md` and one `CHANGELOG.<lang>.md` per UI language and deletes them.

## Highlights

Up to four changes of a feature release are its highlights: cards at the top of What's new, the
first one large and the others under it. `highlight` is the card's place (1 to 4), `media` the
name of its picture, and each language starts with the card's title as a `# Title` line (the
changelog lists the text alone, as usual). Keep the text to a sentence or two, as it is drawn on
the picture; details go in a changeset of their own:

```md
---
default: minor
highlight: 1
media: top-layout
---

# Top layouts
Choose how the top of the window looks: Tetra's own, like File Explorer, or compact (#388)

<!-- ja -->
# トップレイアウト
ウィンドウ上部の見た目を選べます：Tetra 標準、エクスプローラー風、コンパクト (#388)

<!-- ko -->
# 상단 레이아웃
창 상단의 모양을 선택할 수 있습니다: Tetra 기본, 파일 탐색기 스타일, 컴팩트 (#388)

<!-- zh-TW -->
# 三種頂部版面
視窗頂部可以選三種排法：Tetra 預設、像檔案總管、精簡 (#388)

<!-- zh-CN -->
# 三种顶部布局
窗口顶部可以选三种排法：Tetra 默认、像文件资源管理器、精简 (#388)
```

The picture is two files in `.changeset/media/`, `top-layout.webp` for the light theme and
`top-layout-dark.webp` for the dark, each at most 500 KB. It is the whole card's background, drawn
at 1.5x: 1426 x 630 for the first card, 702 x 668 for the second, 700 x 322 for the third and
fourth. The card's text goes on the left 34% of the first and 41% of the third and fourth, so leave
that calm, and on a plate along the bottom of the second. In a small window the left side is cut
off and the text goes under the picture. `media` is optional. `cargo xtask change minor "..." --highlight 1 --media top-layout` writes the front
matter; `cargo xtask status` checks the titles, the pictures and that there are at most four,
and `cargo xtask version` adds a highlights section (### Highlights and its translations) to the version in the changelogs and
moves the pictures into `crates/app/assets/whats_new/` in place of the last ones. A version
without highlights keeps them: someone who updates past the feature release to a fix release
still gets its cards.
