# Arke v0.13.1·v0.13.2 반영 표

upstream 범위: `7db1aaf2..v0.13.2`(병합 커밋 제외, 오래된 순) 251개. 브랜치 `port/arke-v0.13.2`.
방법: 커밋 하나씩 검토 → `git cherry-pick -x`(또는 손으로 옮기고 upstream 해시를 적음) → Tetra 화면(제목줄, 즐겨찾기 바·별 버튼, 4칸 분할, 없앤 왼쪽 패널, 숨긴 펜, 툴바 편집기, 설정·About, 4/8/16 여백)에 맞춰 충돌을 하나하나 풀기.
`.changeset/`·`CHANGELOG*` 변경은 모든 커밋에서 뺐다(Tetra는 자기 changeset을 쓴다).

상태: 완료 184개, 미처리 67개 (2026-12-16 JST, 묶음 A #139-#184 반영).
결정별: 그대로 적용 118, Tetra에 맞게 수정 47, 건너뜀 18, 빈 변경 1.
상태: 완료 205개, 미처리 46개 (2026-12-16, 묶음 B #185-251 완료 — port/arke-0132-b, #139-184는 별도 묶음).
결정별: 그대로 적용 148, Tetra에 맞게 수정 36, 건너뜀 20, 빈 변경 1.

| # | 커밋 | 제목 | 파일 | 상태 | 결정 | 이유·바꾼 점 |
|---|---|---|---|---|---|---|
| 1 | 04ad8431 | fix(release): publish only once every file is up | tools/xtask/src/main.rs | 완료 | 건너뜀 | Arke 릴리스 파이프라인(xtask) — Tetra는 자체 릴리스 절차 |
| 2 | df7f02df | docs(readme): pictures of 0.13 with its new file icons | .github/assets/context-menu-dark.webp, .github/assets/context-menu.webp, .github/assets/hero-dark.webp 외 7 | 완료 | 건너뜀 | Arke README 스크린샷 |
| 3 | 2a61a5d3 | docs(readme): catch up with 0.13 (#1547) | .github/workflows/ci.yml, .github/workflows/perf.yml, README.de.md 외 10 | 완료 | 건너뜀 | Arke README/CI 문서 |
| 4 | 2f9181e3 | docs(readme): add the story of the name, rankings and star history (#1553) | README.de.md, README.es.md, README.fr.md 외 7 | 완료 | 건너뜀 | Arke README |
| 5 | 8a1a3fa0 | chore(github): ask for one problem or request per issue (#1493) | .github/ISSUE_TEMPLATE/bug_report.yml, .github/ISSUE_TEMPLATE/feature_request.yml | 완료 | 건너뜀 | Arke 저장소 이슈 양식 정책 |
| 6 | 53ffb123 | docs(readme): use Trendshift's dark badge in dark mode (#1555) | README.de.md, README.es.md, README.fr.md 외 7 | 완료 | 건너뜀 | Arke README 배지 |
| 7 | 11a42353 | docs(readme): add a Linux beta badge (#1557) | README.de.md, README.es.md, README.fr.md 외 7 | 완료 | 건너뜀 | Arke README 배지 |
| 8 | 42f7b74e | build: give the version only to the app and the index service | Cargo.lock, Cargo.toml, crates/core/Cargo.toml 외 10 | 완료 | Tetra에 맞게 수정 | Tetra의 버전 0.2.0과 크레이트 설명(Tetra)을 유지하고, 버전은 arke-app·arke-indexd만 갖게 함 |
| 9 | 519529e9 | fix(a11y): give screen readers the search scopes' shortcuts | app/explorer/scope.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 10 | 8b4cc823 | fix(menu): hide Sort by with View in the menu settings | app/explorer/menu/build.rs, app/tests/menu_customize.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 11 | dd6a00f8 | fix: keep the preview pane's room while Quick Look is open | app/explorer/preview.rs, app/tests/quick_look.rs | 완료 | Tetra에 맞게 수정 | 끝에 추가된 Tetra 테스트와 Arke 테스트를 둘 다 유지 |
| 12 | 7e44ac87 | fix(settings): make the shortcuts list one Tab stop with full keys | app/tests/a11y_tree.rs, app/tests/tests_commands.rs, app/workspace/settings_panel/shortcuts.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 13 | c2dc0b53 | fix(preview): ask Windows for a picture the size of the preview | app/explorer/preview/quick_look.rs, crates/platform/src/windows/icons.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 14 | d232b72d | fix(clipboard): put a server's files on the clipboard at once | app/explorer.rs, app/explorer/copying.rs, app/explorer/ops.rs 외 3 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 15 | f9e437cf | fix(sidebar): line up the Recycle Bin and Shelf icons with the rows | app/tests/sidebar_sections.rs, app/workspace/shelf_view.rs, app/workspace/sidebar/favorites.rs 외 1 | 완료 | Tetra에 맞게 수정 | 코드(휴지통·선반 아이콘 정렬, 4/8 여백)는 그대로. Tetra 왼쪽 열에는 This PC 머리글이 없어 Arke 테스트는 넣지 않고 Tetra 테스트 유지 |
| 16 | f966be76 | fix(menu): show the rows turned off in settings on Shift+right-click | app/explorer/menu/build.rs, app/tests/expanded_more_options.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 17 | d02e99af | fix(sidebar): line up a split tab's folder icon with a single tab's | app/workspace/sidebar/tabs.rs | 완료 | 건너뜀 | Tetra 세로 탭에는 반반 나뉜 분할 탭 행(tab_halves)이 없음(4분할 탭은 한 행) |
| 18 | 5e6b28bd | test(sidebar): wait for the favorite's folder before pressing F2 | app/tests/favorites.rs | 완료 | 건너뜀 | 이미 Tetra에 같은 수정이 있음(빈 변경) |
| 19 | 94577c1d | fix(installer): name the right installer on an x64 PC | installer/arke.iss | 완료 | Tetra에 맞게 수정 | installer/tetra.iss로 옮기고 문구를 Tetra·tetra-{#AppVersion}-setup.exe로 바꿈 |
| 20 | f391dda9 | fix(preview): draw merged cells in the spreadsheet preview | app/explorer/preview/office.rs, crates/formats/src/office.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 21 | b6aec05f | style: settle what clippy says about the 0.13.1 fixes | app/explorer/copying.rs, app/explorer/ops.rs, app/tests/sidebar_sections.rs 외 1 | 완료 | Tetra에 맞게 수정 | Tetra에 없는 테스트용 import는 넣지 않음 |
| 22 | acf81e90 | fix(search): index the other drives when one can't be listed | app/follow_settings.rs, app/global_search.rs, crates/core/src/fake.rs 외 12 | 완료 | Tetra에 맞게 수정 | Tetra의 색인 공백(gap) 처리와 FakeFs partial/unreadable을 유지한 채 합침 |
| 23 | bdfdf221 | fix(preview): make only small HEIC pictures again, not video frames | app/explorer/preview/quick_look.rs, crates/formats/src/office.rs, crates/platform/src/windows/icons.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 24 | aefd528b | style: settle what clippy says about the preview fixes | app/explorer/preview/office.rs, app/tests/quick_look.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 25 | b9d40a30 | test: list what the clipboard copies share | app/tests/source_checks.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 26 | f8312e9f | fix(preview): line a merged cell's edges up with the cells beside it | app/explorer/preview/office.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 27 | 039d9eab | test(clipboard): a copy asked for during another goes after it | crates/platform/src/windows/fileops/lazy_clipboard.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 28 | 56904146 | fix(menu): keep Delete from deleting while a context menu is open | app/explorer/ops.rs, app/tests/menu_content.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 29 | 4debad21 | fix(photos): leave no holes at the wall's end | app/explorer/photos.rs, app/explorer/photos/layout.rs, app/tests/photo_wall.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 30 | ffcbff18 | fix(a11y): let Enter go on after a choice for all taken names | app/explorer/conflict_dialog.rs, app/tests/conflicts.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 31 | eff31c2e | fix(a11y): read out how far a long file operation is | app/explorer/op_view.rs, app/lib.rs, app/op_center.rs 외 2 | 완료 | Tetra에 맞게 수정 | Tetra의 '결과 모름(Unknown)' 처리를 유지하고 화면 읽기 알림만 더함 |
| 32 | 887a35af | fix(photos): lay the wall out anew when sorted back | app/explorer/photos.rs, app/tests/photo_wall.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 33 | 7a1ebee7 | fix(tabs): let the new side of a split pinned tab go anywhere | app/explorer.rs, app/explorer/bar_layout.rs, app/explorer/menu/build.rs 외 5 | 완료 | Tetra에 맞게 수정 | 4분할에 맞춤: 잠근 탭에서 새로 나눈 칸만 자유롭게(칸이 하나일 때만 hold_all), 끌어서 나눈 칸도 같게, 탭 합치기는 모두 고정. Tetra 탭 이름은 잠금 전환 때 지우지 않음. Tetra에 없는 context_bar 함수는 넣지 않음 |
| 34 | 5bf61b5f | fix(photos): lay pictures out from left to right | app/explorer/photos.rs, app/explorer/photos/layout.rs, app/tests/photo_wall.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 35 | d0ece842 | fix(tabs): keep the tab stack's card under its title | app/tests/sidebar_sections.rs, app/workspace/sidebar/tabs.rs, crates/ui/src/motion.rs | 완료 | 건너뜀 | Tetra에는 세로 탭 스택(tab stack)이 없음(탭 열로 바뀜) |
| 36 | 29369206 | feat(ops): notify when a long operation ends in the background | app/op_center.rs, app/platform/tray.rs, app/platform/unported.rs 외 4 | 완료 | Tetra에 맞게 수정 | docs 문구를 Tetra로 |
| 37 | 8d498668 | test(tabs): stack the tabs while the highlight moves | app/tests/sidebar_sections.rs | 완료 | 건너뜀 | Tetra에는 세로 탭 스택이 없음 |
| 38 | b6fa0a77 | fix(ops): notify too when Arke is only minimized | app/op_center.rs, app/platform/sys.rs, app/platform/unported/sys.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 39 | 52584ae0 | fix(cli): open a drive started from PowerShell | app/cli.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 40 | 69363a7f | fix(menu): give extensions a folder only for its empty space | crates/platform/src/windows/menu.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 41 | e392d346 | fix(ops): count a minimized window as not in front | crates/platform/src/windows/process.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 42 | 49d07a8a | fix(ops): name Arke in a portable copy's notifications | app/platform/tray.rs, crates/platform/src/windows/app_id.rs, crates/platform/src/windows/tray.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 43 | dc73028b | fix(thumbs): ask for a larger thumbnail when the icons grow | crates/platform/src/windows/icons.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 44 | a46964e8 | docs(readme): say how to support Arke (#1620) | .github/FUNDING.yml, README.de.md, README.es.md 외 8 | 완료 | 건너뜀 | Arke 후원 안내(FUNDING/README) |
| 45 | 99f55cbc | fix(photos): don't settle the wall before its headers are in | app/explorer/photos.rs, app/explorer/photos/layout.rs, app/tests/photo_wall.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 46 | 560f332d | fix(menu): Send to never moves the files | crates/platform/src/windows/menu/one.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 47 | bb3b933b | fix(confirm): take Enter while Shift is still down | app/explorer/confirm.rs, app/tests/confirm_keys.rs | 완료 | Tetra에 맞게 수정 | Tetra는 영구 삭제를 취소 단추에서 시작하므로 테스트는 오른쪽으로 옮긴 뒤 Shift+Enter |
| 48 | 98de8674 | fix(home): keep the favorites while the sidebar lists them | app/settings.rs, app/tests/tests_home_favorites.rs, app/workspace/home_page.rs 외 3 | 완료 | 건너뜀 | Tetra 홈은 즐겨찾기 트리에서 카드를 만들어 '목록으로 모두 보기'와 무관(버그 없음) |
| 49 | 1c497d33 | fix(archive): give extracted items the archive's dates | app/explorer/menu/archive.rs, crates/core/src/archive.rs, crates/core/src/archive/bsdtar.rs 외 6 | 완료 | Tetra에 맞게 수정 | Tetra의 압축 해제 안전 검사(dest/rel, make_dir)를 유지한 채 날짜 적용(write_new_file에 modified 추가) |
| 50 | 8c743679 | fix(menu): open the share panel from Arke's own window | Cargo.lock, Cargo.toml, app/explorer/menu/commands.rs 외 9 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 51 | 6fb925f2 | fix(thumbs): ask OneDrive for online-only thumbnails | app/media.rs, app/media/cloud.rs, app/platform/sys.rs 외 9 | 완료 | Tetra에 맞게 수정 | Tetra의 크기 지정 디코드(max_side)를 picture_of에도 전달 |
| 52 | 06f52f40 | fix(report): copy no more than a GitHub issue takes | crates/app/locales/settings.yml, app/tests/settings_page.rs, app/workspace/report_page.rs | 완료 | Tetra에 맞게 수정 | Arke 지원 메일(SUPPORT_EMAIL)과 그 테스트는 Tetra에 없어 제외, 55,000자 복사 상한만 적용 |
| 53 | 835ed805 | fix(thumbs): ask again what each drive is when drives come or go (#1380) | app/follow_settings.rs, app/media.rs, app/tests.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 54 | 0df0fbfe | fix(menu): show More options' items in folder menus of the window (#885) | app/explorer/menu.rs, app/explorer/menu/build.rs, app/explorer/menu/render.rs 외 14 | 완료 | Tetra에 맞게 수정 | Tetra의 파일 즐겨찾기 메뉴를 유지하고 열기만 open_folder_menu로(파일 목록 메뉴처럼 Windows 항목 포함) |
| 55 | 452fc9bd | fix(preview): show a sheet's borders, fills and fonts (#1402) | app/explorer/preview/office.rs, crates/formats/src/office.rs | 완료 | Tetra에 맞게 수정 | Tetra의 언어별 숫자·날짜 표시(LocaleFormat)를 유지한 채 테두리·채우기·글꼴 적용 |
| 56 | 3e45f738 | fix(menu): drop Windows' Terminal row from a folder's whole menu (#885) | app/explorer/menu/lazy.rs, app/explorer/menu/windows_menu.rs, app/tests/place_names.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 57 | 3ea94b99 | test: make two tests hold off Windows and between frames | .typos.toml, app/tests/favorites.rs, app/tests/quick_look.rs | 완료 | Tetra에 맞게 수정 | Tetra가 지운 Arke 테스트 블록은 되살리지 않음(favorites.rs) |
| 58 | 3a1a4805 | ci(perf): raise the exe size budgets for 0.13.1 | .github/perf/exe-size-budget, .github/perf/exe-size-budget-thin | 완료 | 건너뜀 | Tetra의 exe 크기 예산은 Tetra 빌드 측정값으로 따로 정함(릴리스 빌드 측정은 Jun님 지시 때만) — 후속 확인 필요 |
| 59 | fb4fdab7 | fix(menu): keep the window's icons and keys in a folder's whole menu | app/explorer/menu/side.rs, app/tests/favorites.rs, app/workspace/sidebar/menu.rs 외 1 | 완료 | Tetra에 맞게 수정 | Tetra가 지운 Arke 테스트 블록은 되살리지 않음(favorites.rs) |
| 60 | ed81e208 | fix(preview): keep colored sheet text's hue in the dark theme | app/explorer/preview/office.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 61 | 188921fc | test: list the menu's kept shortcut texts among shared state | app/tests/source_checks.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 62 | 96c85c35 | test: name the dark red the sheet colors test draws | app/explorer/preview/office.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 63 | 44811a02 | fix(ops): ask about items too big to recycle, as File Explorer does | crates/platform/src/windows/fileops/engine.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 64 | 2489b337 | docs(changeset): items too big to recycle are asked about (#1132) | - | 완료 | 건너뜀 | Arke changeset 파일 |
| 65 | 208b958f | chore(release): 0.13.1 | CHANGELOG.md, CHANGELOG.zh-CN.md, CHANGELOG.zh-TW.md 외 2 | 완료 | 건너뜀 | Arke 0.13.1 버전·CHANGELOG |
| 66 | 964b09b1 | chore(nav): log what sideways scrolling a swipe is made of (#1635) | app/workspace/nav.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 67 | 8d89c76a | fix(nav): take a precision touchpad's swipe in pixels (#1635) | app/tests/tabs.rs, app/workspace/nav.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 68 | e603ffd4 | chore(nav): log only the first message of a sideways burst | app/workspace/nav.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 69 | ad8e82bf | test(loader): acknowledge before work returns must allow a reload | crates/core/src/loader.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 70 | f40cf986 | fix(loader): remember a result taken before work returns (#1638) | crates/core/src/loader.rs | 완료 | Tetra에 맞게 수정 | Tetra의 패닉 항목 재시도 억제(failed)와 합침: 실패만 failed, 먼저 가져간 성공은 기록 안 함(병합 브랜치는 이를 failed로 잘못 넣었음) |
| 71 | 54ebe60e | test(types): go.mod and .mod files by name and content (#1607) | crates/core/src/filetype.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 72 | c46bda29 | test(search): non-ASCII names ending with the text are exact matches | crates/core/src/index/tests/search.rs, crates/core/src/search.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 73 | e6e3de55 | fix(types): tell go.mod and other .mod files by name and content (#1607) | app/media.rs, crates/core/src/filetype.rs, crates/core/src/format.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 74 | 5a28f1f2 | fix(search): match text at the end of a non-ASCII name as typed (#1648) | Cargo.lock, Cargo.toml, third_party/README.md 외 19 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 75 | 91708c45 | test(preview): a UTF-16 cut must not split a surrogate pair (#1573) | crates/formats/src/text.rs, crates/formats/src/text_lines.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 76 | e06431d6 | test(shelf): applying a check must not remake keys per item | app/folder_views.rs, app/shelf.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 77 | 35e24ec9 | fix(preview): cut UTF-16 text on a character boundary (#1573) | crates/formats/src/text.rs, crates/formats/src/text_lines.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 78 | 302fc2e2 | test(win-e): cover whole Win+E presses through one decision | crates/platform/src/windows/e_hook.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 79 | 8bc1c14b | fix(shelf): make each key once when applying a check (#1648) | app/shelf.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 80 | 12a30cdf | test(ui): Shift+Up/Down select to the ends of a one-line box (#1593) | app/tests/text_input_menu.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 81 | 91203d44 | fix(ui): Shift+Up/Down select to the ends of a one-line box (#1593) | crates/ui/src/text_input.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 82 | 76587b56 | chore(win-e): log what became of a Win+E the hook took | crates/platform/src/windows/e_hook.rs, docs/system-changes.md | 완료 | Tetra에 맞게 수정 | 문서의 Arke 이름을 Tetra로 |
| 83 | 5f4d8c82 | test(remote): empty SFTP password says no agent key was taken (#1628) | crates/remote/src/live_tests.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 84 | b6fdf179 | fix(remote): say why an empty SFTP password found no agent key (#1628) | app/platform/windows/remote_clip.rs, crates/remote/locales/remote.yml, crates/remote/src/error.rs 외 2 | 완료 | Tetra에 맞게 수정 | 번역 파일: Arke가 따옴표로 감싼 것만 다른 줄은 Arke 쪽으로, 새 키 추가 |
| 85 | b13fbaa0 | test(net): credential names for a remembered share login (#1650) | crates/platform/src/windows/net.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 86 | ea041caf | test(sidebar): the tree hides and shows folders like the file list | app/tests/sidebar_home.rs, app/workspace/sidebar/tree.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 87 | a127afa0 | test(list): several deleted items select the one after them (#1587) | app/tests/file_ops.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 88 | 60c4525e | fix(net): remember a share login as server\user, report failure (#1650) | crates/app/locales/network.yml, app/net_dialog.rs, app/platform/windows.rs 외 4 | 완료 | Tetra에 맞게 수정 | Tetra가 지운 Arke 테스트 블록은 되살리지 않음(network.yml) |
| 89 | 728592b5 | fix(list): select the item after several deleted ones (#1587) | app/explorer/ops.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 90 | 7c0286ec | fix(sidebar): list tree folders by the file list's hiding rules (#1570) | app/workspace.rs, app/workspace/sidebar/tree.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 91 | 588613f4 | test(app): place a later window beside the one in use | app/app_windows.rs, app/tests/windows.rs, app/window_place.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 92 | d1139a12 | test(sidebar): a pinned folder without subfolders has no arrow at first | app/tests/sidebar_home.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 93 | 5e9c0173 | test(ops): a folder still being copied into isn't renamed | app/tests/rename.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 94 | 623356fe | test(net): an unremembered share login still connects (#1650) | app/tests.rs, app/tests/network.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 95 | 72daf7d1 | fix(app): open later windows beside the one in use (#1652, #1185) | app/app_windows.rs, app/window_place.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 96 | f481e3ce | fix(net): close the dialog when a login could not be remembered (#1650) | crates/app/locales/network.yml, app/net_dialog.rs, app/workspace/dialogs.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 97 | 232cfdf1 | test(dnd): a drop of dragged files can go on in the background | crates/platform/src/windows/fileops/drag.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 98 | c7bc6cd1 | fix(sidebar): check pinned folders for subfolders up front (#1585) | app/workspace.rs, app/workspace/sidebar/tree.rs | 완료 | Tetra에 맞게 수정 | Tetra는 즐겨찾기를 트리에 두므로 pinned 대신 list_favorites로 확인 |
| 99 | 78c59ac7 | test(sidebar): a cut-off name shows whole on hover | app/tests/favorites.rs | 완료 | 건너뜀(빈 변경) | Tetra에 이미 같은 내용이 있어 바뀐 것이 없음 |
| 100 | a12b718b | fix(dnd): let File Explorer copy dropped files in the background (#1583) | crates/platform/src/windows/fileops/drag.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 101 | 4a22262d | fix(ops): refuse to rename a folder still being copied into | app/explorer/ops.rs, app/op_queue.rs, app/properties/commands.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 102 | 06e8ff11 | fix(sidebar): show the whole name of a cut-off row on hover (#1672) | app/workspace/sidebar/tiles.rs, app/workspace/sidebar/tree.rs | 완료 | Tetra에 맞게 수정 | Tetra 패널 트리(panel_tree_key)를 유지한 채 잘린 이름 툴팁 추가 |
| 103 | 6f09a1ec | test(dnd): a dropped file still being written arrives whole (#1656) | app/tests/drag_drop.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 104 | 284b1db7 | test(tabs): a pinned tab on top shows its whole title when there is room | app/tests/tab_strip.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 105 | 8bf7b931 | test(update): a background update leaves the UI thread free | app/tests/quiet_update.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 106 | ae58d4a0 | fix(tabs): size a pinned tab on top by its title (#1513) | app/workspace/render.rs, app/workspace/tabstrip.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 107 | 90afae3e | test(nav): a folder opened from Home has nothing selected | app/tests/sidebar_home.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 108 | fdc5737b | test(eject): detach a mounted ISO instead of ejecting its media | crates/platform/src/windows/eject.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 109 | 23b0f0cc | fix(nav): don't select the folder under Home when opening one (#1506) | app/explorer/events.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 110 | bb5157fd | fix(eject): detach a mounted ISO with the shell's verb (#1622) | crates/platform/src/windows/eject.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 111 | 2419754c | test(toasts): a press on the notice does not reach the list under it | app/tests/notice_timeout.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 112 | 72fda54f | fix(toasts): the toast stack takes its presses | app/explorer/view/toasts.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 113 | b3cab25b | test(list): a quick second press on Retry does not go up | app/tests/listing.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 114 | c8e4e274 | fix(dnd): move dropped files once they are written whole (#1656) | app/explorer/dnd.rs, app/explorer/dnd/hold.rs, app/explorer/late_files.rs 외 3 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 115 | d696fde3 | fix(list): buttons over the empty page are not empty space (#1675) | app/explorer/marquee.rs, app/explorer/scope.rs, app/explorer/view/list.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 116 | 938d5541 | fix(update): put a background update in off the UI thread | app/lib.rs, app/resident.rs, app/tests/quiet_update.rs 외 3 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 117 | f36f4e34 | test(preview): roll the window up to a few pixels and back (#1625) | app/tests/preview_pane.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 118 | 5da54731 | fix(preview): keep the frame's least height in a tiny window (#1625) | app/explorer/preview/pane.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 119 | f3862fb8 | test(preview): cut the UTF-16 head inside the pair, not before it | crates/formats/src/text.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 120 | ded8c1c2 | chore: format and lint the merged fixes | app/tests/network.rs, app/tests/text_input_menu.rs, app/workspace/sidebar/tree.rs 외 5 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 121 | b8bb53ce | fix(net): keep the user name as typed, and remember .\name too (#1650) | crates/platform/src/windows/net.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 122 | aed1ac9f | test(list): wait for the refused page to come back, and a lint on Linux | app/tests/listing.rs, crates/remote/src/sftp.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 123 | 7fd1f86a | fix(list): a double click needs both presses on empty space (#1675) | app/explorer.rs, app/explorer/view/list.rs, app/tests/listing.rs 외 1 | 완료 | Tetra에 맞게 수정 | Tetra의 Ctrl/Shift·드래그 선택·보기 모드 조건을 유지하고 두 번 모두 빈 곳에서 눌렀는지 확인 추가 |
| 124 | 1c922a69 | test(tabs): measure a pinned tab by its title, not by the font | app/tests/tab_strip.rs, crates/platform/src/windows/fileops/drag.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 125 | 4225011c | test(tabs): the pinned tab test is written with Windows paths | app/tests/tab_strip.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 126 | 907e27e5 | test(path-bar): a web address opens in the browser (#1627) | app/explorer/path_bar.rs, app/tests/path_bar.rs, app/tests/tests_commands.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 127 | 8f59c9ed | fix(path-bar): open a web address in the browser (#1627) | app/explorer/path_bar.rs, app/explorer/path_edit.rs, app/palette.rs 외 3 | 완료 | Tetra에 맞게 수정 | Tetra 팔레트(칸 단위 Tab 대상, 저장 워크스페이스 없음)에 WebPage만 추가, 드라이브 거르기 match에 WebPage 추가 |
| 128 | 0374d8b3 | test(tabs): every rename is followed by tabs and favorites | app/tests/follow_rename.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 129 | fddd1c9d | fix(tabs): favorites and every tab follow a rename made in Arke | app/explorer/navigation.rs, app/explorer/ops.rs, app/properties.rs 외 3 | 완료 | Tetra에 맞게 수정 | settings.follow_renames rewritten for Tetra's bookmarks tree (rebase_links, dedupe, legacy mirror); Tetra's tags note_rename and redraw_explorers kept; undo keeps Tetra's undo_entry and adds renamed_back; Properties notes the tag rename itself. |
| 130 | 031acadd | test(paste): a folder's menu pastes a picture or text into it | app/tests/paste_data.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 131 | e589275e | fix(paste): make the pasted file in the folder it was pasted on | app/explorer/ops.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 132 | 4180b01b | test(properties): renaming there asks what the list asks | app/tests/properties_window.rs | 완료 | Tetra에 맞게 수정 | Tests added after Tetra's the_name_is_edited_in_place (Tetra's in-flight rename tests kept). |
| 133 | a566f540 | test(menu): one table over every folder and file menu (#885, #1535) | app/home.rs, app/tests.rs, app/tests/place_menus.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 134 | c3d8f7b5 | fix(properties): rename by the list's own steps | app/explorer.rs, app/explorer/confirm.rs, app/explorer/ops.rs 외 4 | 완료 | Tetra에 맞게 수정 | properties.rs/commands.rs taken as reviewed on the merge branch (Esc put-back kept); rename.rs keeps Tetra's tag follow (tags::note_rename). |
| 135 | 43798bc5 | test(list): one table of items through every view | app/explorer.rs, app/explorer/columns.rs, app/explorer/view.rs 외 6 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 136 | 0d119e49 | refactor(list): work out an item's look in one place | app/explorer/cloud.rs, app/explorer/columns.rs, app/explorer/groups.rs 외 4 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 137 | 2ed7cb6e | test(list): dot names that count as hidden are dimmed | app/tests/item_decoration.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 138 | 56e0a574 | fix(list): dim every item the hiding rules call hidden | app/explorer/view/decor.rs, crates/core/src/entry.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 139 | f584faeb | fix(menu): open a place's menu as the file list opens its own (#1535) | app/explorer.rs, app/explorer/menu.rs, app/explorer/menu/build.rs 외 16 | 완료 | Tetra에 맞게 수정 | keep favorite_file_menu as a wrapper over file_menu(path, true, settings), toolbar_editor, FavoritesAsList, OpenBookmarkManager and TogglePinTab => Icon::Lock while taking the place-menu opening |
| 140 | 5061c010 | fix(list): show the cloud state in the icon views | app/explorer/view/decor.rs, app/explorer/view/list.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 141 | 6f93c03d | test(photos): a photo's cloud state, and a hidden one faded | app/tests/item_decoration.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 142 | ed5afd5c | test(home): a recent file's menu copies it and adds it to favorites | app/tests/place_menus.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 143 | ab4dba1f | fix(home): copy a recent file, or make it a favorite, from its menu | app/explorer/menu/access.rs, app/workspace/home_page.rs, app/workspace/sidebar.rs 외 2 | 완료 | Tetra에 맞게 수정 | keep favorite_file_menu (now taking settings) and SetRecyclePinned rows; pin_file writes the bookmarks tree and syncs the legacy mirror |
| 144 | 2c524158 | fix(photos): mark items as the other views do | app/explorer/details.rs, app/explorer/view/decor.rs, app/explorer/view/list.rs 외 2 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 145 | d0399472 | test(search): marks, folder sizes and check boxes of the results | app/explorer/checks.rs, app/tests/item_decoration.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 146 | c4040d87 | test(sidebar): cut, paste, rename and delete a folder of the tree | app/tests/place_menus.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 147 | b760836e | test(search): name and tell hits named by their whole path | app/explorer/view/cells.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 148 | c1cf8471 | fix(search): draw the results as the rows of their folders | app/explorer/details.rs, app/explorer/search_select.rs, app/explorer/view/cells.rs 외 2 | 완료 | Tetra에 맞게 수정 | keep the Tags column (search root passed to search_row) with the upstream decoration |
| 149 | 9783292c | fix(search): show the folder sizes that are known | app/explorer/details.rs, app/explorer/sizes.rs, app/explorer/view/list.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 150 | 83706912 | fix(search): check boxes in the results when they are on | app/explorer/checks.rs, app/explorer/details.rs, app/explorer/search_select.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 151 | f52d5d0f | test(home): name recent files as the list does | app/tests/sidebar_home.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 152 | ae90afbd | fix(home): name recent files by the extensions setting | app/explorer.rs, app/explorer/view/cells.rs, app/home.rs | 완료 | Tetra에 맞게 수정 | keep Tetra's kind_icon import beside shown_file_name |
| 153 | e714a30f | test(preview): a previewed folder hides what the list would | app/tests/preview_info.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 154 | cadc9a11 | fix(preview): list a folder by the file list's hiding rules | app/explorer/preview.rs, app/explorer/preview/load.rs, app/explorer/preview/pane.rs 외 1 | 완료 | Tetra에 맞게 수정 | keep first_sorted, filtering by Entry::concealed |
| 155 | 9e31024c | feat(sidebar): cut, paste, rename and delete a folder from the tree | app/explorer.rs, app/explorer/confirm.rs, app/explorer/events.rs 외 14 | 완료 | Tetra에 맞게 수정 | keep Tetra's undo fields (op made pub(super)), ShowShelf, gear-menu access rows and its own favorites tests; upstream tree-folder rows taken |
| 156 | f5320960 | test(menu): a row has the same icon and key in every menu | app/explorer/menu.rs, app/tests/place_menus.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 157 | 0c12327a | docs(design): where an item's look is decided | app/explorer/view/decor.rs, app/explorer/view/list.rs, docs/design.md | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 158 | ca29b7b2 | test(favorites): removing one from the file list can be undone | app/tests/favorites.rs | 완료 | 건너뜀 | Tetra는 즐겨찾기 테스트를 북마크 바 기준으로 교체해 upstream 사이드바 타일/목록 테스트 헬퍼가 없음. #159 수정은 Tetra 트리 기준으로 반영 |
| 159 | 93dc9384 | fix(favorites): undo a removal from the file list too | app/explorer.rs, app/explorer/favorite_ops.rs, app/explorer/menu/commands.rs 외 2 | 완료 | Tetra에 맞게 수정 | take_favorite/put_back_favorite work on the bookmarks tree (slot from list_favorites/favorite_sequence, grouped favorites return at the list's end, name via rename_favorite, legacy mirror synced); keep mod excel |
| 160 | 812b0a46 | test(sidebar): a place says what could not be opened | app/tests.rs, app/tests/place_names.rs | 완료 | Tetra에 맞게 수정 | only the new test; a_drive_menu_has_drive_things stays out (Tetra has no such sidebar drive rows) |
| 161 | b64418aa | fix(sidebar): say why something could not be opened | app/explorer/selection.rs, app/workspace/sidebar/actions.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 162 | 2f7596c3 | test(tabs): Ctrl+Enter opens every selected folder | app/tests/tabs_and_panes.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 163 | c2ef51f5 | fix(tabs): Ctrl+Enter opens every selected folder | app/explorer/selection.rs, app/workspace/tabs.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 164 | 29e293f2 | test(paste): a folder is not pasted into itself | app/tests/file_ops.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 165 | a8d99749 | fix(paste): refuse a folder pasted into itself | app/explorer/ops.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 166 | afcffadc | test(archives): an extraction can be undone, or Ctrl+Z says it can't | app/tests.rs, app/tests/compress.rs, app/tests/extract_undo.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 167 | f97d72a4 | fix(archives): undo exactly what an extraction made, or say no | crates/app/locales/operations.yml, app/explorer.rs, app/explorer/events.rs 외 4 | 완료 | Tetra에 맞게 수정 | UndoEntry keeps Tetra's running flag beside made/blocked; ChangedSince settles as a blocked entry in settle_op instead of restoring it; keep mod excel |
| 168 | d2293b06 | test(undo): shortcuts, Move to new folder and restored items | app/tests.rs, app/tests/made_undo.rs | 완료 | Tetra에 맞게 수정 | keep Tetra's undo_partial/op_partial fake fields beside restores_files |
| 169 | 7687d7dc | fix(undo): shortcuts, Move to new folder and restored items | crates/app/locales/operations.yml, app/explorer.rs, app/explorer/events.rs 외 4 | 완료 | Tetra에 맞게 수정 | RedoEntry keeps Tetra's running flag beside into_new; restore/into_new recorded in settle_op; tags note_bin kept beside restored.record; session/tag modules and ExcelTidyDone kept |
| 170 | a74d49ec | test(workspaces): one Ctrl+Shift+T brings back the replaced tabs | app/tests/workspaces_more.rs | 완료 | 건너뜀 | Tetra에는 저장 워크스페이스와 workspaces_more 테스트 모듈이 없음. #171의 닫힌 탭 묶음 로직은 반영 |
| 171 | 67ad350c | fix(workspaces): bring the replaced tabs back together | app/workspace/saved.rs, app/workspace/tabs.rs | 완료 | Tetra에 맞게 수정 | Tetra has no saved workspaces (saved.rs unchanged); the closed-tab grouping in tabs.rs is taken, close_replaced has no caller yet |
| 172 | 29e0ae09 | test(drag): list every place that takes a drop | app/tests/source_checks.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 173 | d65e7c4d | test(sidebar): Paste is offered wherever files can go | app/tests/place_menus.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 174 | 3ac61de0 | fix(sidebar): offer Paste wherever files can go | app/workspace/sidebar.rs, app/workspace/sidebar/menu.rs, docs/features.md | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 175 | d43de941 | fix: join the batch's renames, undo and phone rules | app/explorer.rs, app/explorer/events.rs, app/explorer/ops.rs 외 3 | 완료 | Tetra에 맞게 수정 | keep ShowShelf and tags::note_rename; Renamed event goes as upstream |
| 176 | cc42264c | test: a lint | app/tests/follow_rename.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 177 | 689c80f7 | chore: format and lint the second batch | app/explorer/favorite_ops.rs, app/explorer/menu/archive.rs, app/settings.rs 외 8 | 완료 | Tetra에 맞게 수정 | take_favorite keeps Tetra's slot computation |
| 178 | 70d70cdf | test: menus with the row of buttons, and the Properties question | app/tests/favorites.rs, app/tests/keyboard_reach.rs, app/tests/place_names.rs | 완료 | Tetra에 맞게 수정 | keep Tetra's favorites tests; only without_buttons taken into place_names |
| 179 | b32dceb6 | ci(perf): room for the shared marks and menus, and a lint on Linux | .github/perf/exe-size-budget, .github/perf/exe-size-budget-thin, app/shell.rs | 완료 | Tetra에 맞게 수정 | exe-size budgets keep Tetra's values; only the shell.rs lint attribute is taken |
| 180 | ecfd3585 | fix(sidebar): keep the tree in step with undo, moves and renames | app/explorer/ops.rs, app/tests/place_menus.rs, app/workspace/sidebar/tree.rs | 완료 | Tetra에 맞게 수정 | undone_in taken; undoing stays out (Tetra's undo_entry carries the entry) |
| 181 | 98377148 | fix(ops): never let Windows delete a batch for good unasked | app/explorer/ops.rs, crates/platform/src/types.rs, crates/platform/src/windows/fast_recycle.rs 외 5 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 182 | 85462c11 | fix(ops): say what was deleted for good once Windows had asked | app/op_center.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 |
| 183 | 33e6f8a9 | fix(undo): Ctrl+Z on Home, the Recycle Bin page and in the sidebar | app/commands.rs, app/explorer/ops.rs, app/tests/recycle_bin.rs 외 1 | 완료 | Tetra에 맞게 수정 | keep Tetra's ctrl-alt-n NewFile binding; undo keys move to UNDO_CONTEXTS as upstream |
| 184 | d91d0478 | fix(pages): show the covered pane's notices on every page | app/recycle_bin.rs, app/tests/recycle_bin.rs, app/workspace/pages.rs 외 2 | 완료 | Tetra에 맞게 수정 | the bookmark manager page also gets over_covered_pane |
| 185 | f8b1511e | test(linux): the installer refreshes an icon cache that is there | crates/platform/src/linux/desktop_entry.rs | 미처리 | - | 아직 검토하지 않음 |
| 186 | 37c7413b | test(places): one unreadable sync root must not drop the list | app/cloud_places.rs, app/platform/windows.rs | 미처리 | - | 아직 검토하지 않음 |
| 187 | 27092e33 | test(hotkey): Alt+Shift with punctuation as a global key (#1688) | app/commands.rs, crates/platform/src/hotkey.rs | 미처리 | - | 아직 검토하지 않음 |
| 188 | 36c53de4 | fix(linux): refresh the icon cache after install.sh (#1704) | packaging/linux/install.sh | 미처리 | - | 아직 검토하지 않음 |
| 189 | 21455481 | fix(hotkey): record Alt+Shift with punctuation as a global key (#1688) | crates/platform/src/hotkey.rs | 미처리 | - | 아직 검토하지 않음 |
| 190 | b7f01d1b | fix(places): skip only the sync root that can't be read | app/cloud_places.rs | 미처리 | - | 아직 검토하지 않음 |
| 191 | 2162da92 | test(source): wrappers must call through, RoutingFs included | app/tests/source_checks.rs | 미처리 | - | 아직 검토하지 않음 |
| 192 | c88b5136 | test(remote): a local size walk goes through RoutingFs unchanged | crates/remote/src/routing.rs | 미처리 | - | 아직 검토하지 않음 |
| 193 | 938e2e40 | test(core): a symlink to a folder is a folder on Linux | crates/core/src/entry.rs | 미처리 | - | 아직 검토하지 않음 |
| 194 | 86cda067 | fix(remote): RoutingFs forwards the local folder size walk | crates/core/src/fs.rs, crates/remote/src/routing.rs | 미처리 | - | 아직 검토하지 않음 |
| 195 | 11cfe1fa | fix(core): treat a symlink to a folder as a folder on Linux (#1703) | crates/core/src/entry.rs, crates/core/src/fs.rs, crates/core/src/link.rs | 미처리 | - | 아직 검토하지 않음 |
| 196 | d65e21e8 | test(report): the issue address keeps errors and what surrounds them | app/workspace/report_page.rs | 미처리 | - | 아직 검토하지 않음 |
| 197 | f2c7f3f6 | fix(report): put errors and their surroundings first in the address | app/workspace/report_page.rs | 미처리 | - | 아직 검토하지 않음 |
| 198 | 57a8055a | test(list): a key no name matches plays the system's sound | app/remote_shell.rs, app/shell.rs, app/tests.rs 외 1 | 미처리 | - | 아직 검토하지 않음 |
| 199 | 2ac7d530 | test(report): the page and the form say how to bring in the whole report | app/workspace/report_page.rs | 미처리 | - | 아직 검토하지 않음 |
| 200 | a9da23bb | feat(list): a sound when no name matches what is typed (#1693) | app/explorer/list_ime.rs, app/explorer/selection.rs, app/platform/windows.rs 외 1 | 미처리 | - | 아직 검토하지 않음 |
| 201 | 8c1f89a8 | fix(report): say how to bring the whole report into the GitHub form | .github/ISSUE_TEMPLATE/bug_report.yml, crates/app/locales/settings.yml, app/workspace/report_page.rs | 미처리 | - | 아직 검토하지 않음 |
| 202 | ad9e996a | test(list): a name cut after its leading dash keeps the dash (#1345) | app/tests/listing.rs | 미처리 | - | 아직 검토하지 않음 |
| 203 | cd7d4fa5 | test(release): the release notice should ask for a new problem report | app/workspace/report_page.rs | 미처리 | - | 아직 검토하지 않음 |
| 204 | c4541462 | fix(release): ask for a new problem report if the issue still happens | .github/release-notice.sh | 미처리 | - | 아직 검토하지 않음 |
| 205 | 49f7b872 | fix(list): keep the dash of a cut name that starts with one (#1345) | third_party/README.md, third_party/gpui-pre/src/text_system/line_wrapper.rs, third_party/patches/gpui-pre/0014-src-text-system-line-wrapper-rs.patch | 미처리 | - | 아직 검토하지 않음 |
| 206 | 454506bd | test(photos): a picture on a server must not wait for a thumbnail | app/tests/remote.rs | 미처리 | - | 아직 검토하지 않음 |
| 207 | 9e8de3c9 | fix(photos): pictures on a server show their icon, not a blank tile | app/explorer.rs | 미처리 | - | 아직 검토하지 않음 |
| 208 | 3c4be9f3 | test(remote): Alt+Enter must open no Properties window on a server | app/tests/remote.rs | 미처리 | - | 아직 검토하지 않음 |
| 209 | 4e9b8b4c | test(a11y): an item is read as its view shows it | app/tests/tests_columns.rs | 미처리 | - | 아직 검토하지 않음 |
| 210 | b060c963 | fix(remote): Alt+Enter opens no Properties window on a server | app/explorer/selection.rs | 미처리 | - | 아직 검토하지 않음 |
| 211 | af322ebf | test(remote): Ctrl+N must not open a window on a server folder | app/tests/remote.rs | 미처리 | - | 아직 검토하지 않음 |
| 212 | f84944a5 | fix(remote): Ctrl+N on a server folder opens a plain new window | app/workspace/tabs.rs | 미처리 | - | 아직 검토하지 않음 |
| 213 | 1bc6bd95 | test(remote): a change reaches the other pane on the same server folder | app/tests/remote.rs | 미처리 | - | 아직 검토하지 않음 |
| 214 | 04736dd4 | test(ops): a failed operation should leave one line without names | app/explorer/ops.rs | 미처리 | - | 아직 검토하지 않음 |
| 215 | ae11ce53 | fix(remote): a change in one pane reaches the other on the same folder | app/explorer/ops.rs, app/workspace/events.rs, app/workspace/sidebar.rs | 미처리 | - | 아직 검토하지 않음 |
| 216 | bc836121 | fix(a11y): read what the view shows of an item (#1687) | app/explorer/details.rs, app/explorer/dimensions.rs, app/explorer/view/list.rs 외 2 | 미처리 | - | 아직 검토하지 않음 |
| 217 | a3517892 | test(env): variables changed while Arke runs reach its children (#1568) | crates/platform/src/env_sync.rs, crates/platform/src/lib.rs | 미처리 | - | 아직 검토하지 않음 |
| 218 | 2a2cc72f | test(sort): no created or dimensions sort on a server | app/explorer/menu/build.rs, app/explorer/sortopts.rs, app/explorer/toolbar.rs 외 1 | 미처리 | - | 아직 검토하지 않음 |
| 219 | 6e799c70 | fix(sort): offer no created or dimensions sort on a server | app/explorer/details.rs, app/explorer/sortopts.rs | 미처리 | - | 아직 검토하지 않음 |
| 220 | 42fc5046 | fix(ops): one log line per failed operation, with no names | app/explorer/ops.rs, app/op_center.rs, app/platform/sys.rs 외 3 | 미처리 | - | 아직 검토하지 않음 |
| 221 | 2db9369b | fix(env): follow the system's environment variables live (#1568) | crates/platform/src/env_sync.rs, crates/platform/src/windows.rs, crates/platform/src/windows/devnotify.rs 외 1 | 미처리 | - | 아직 검토하지 않음 |
| 222 | ac848999 | test(net): every is-it-on-the-network check must agree | crates/platform/src/windows/fast_copy.rs | 미처리 | - | 아직 검토하지 않음 |
| 223 | 9b75b620 | refactor(net): core's network check reads paths through network_hint | crates/core/src/path.rs, crates/core/src/winfs.rs | 미처리 | - | 아직 검토하지 않음 |
| 224 | df23f709 | refactor(net): the platform layer's network check uses network_hint | crates/platform/src/windows.rs | 미처리 | - | 아직 검토하지 않음 |
| 225 | 573142d7 | refactor(net): fast copy's network check uses network_hint | crates/platform/src/windows/fast_copy.rs | 미처리 | - | 아직 검토하지 않음 |
| 226 | b3c4796d | refactor(media): use core's is_unc instead of a copy | app/media.rs | 미처리 | - | 아직 검토하지 않음 |
| 227 | 834a3c27 | test(sizes): a change deep inside a folder updates its row (#1349) | app/explorer.rs, app/explorer/sizes.rs, app/tests/folder_sizes.rs | 미처리 | - | 아직 검토하지 않음 |
| 228 | 89064305 | feat(platform): read Windows version, libraries and scaling for reports | crates/platform/Cargo.toml, crates/platform/src/types.rs, crates/platform/src/windows.rs 외 1 | 미처리 | - | 아직 검토하지 않음 |
| 229 | 1e5f6e09 | test(layout): the keyboard is always on something in the editor | app/tests/edit_layout.rs | 미처리 | - | 아직 검토하지 않음 |
| 230 | 47f7c9a1 | fix(sizes): update a row's folder size when its contents change (#1349) | app/explorer/sizes.rs | 미처리 | - | 아직 검토하지 않음 |
| 231 | 2097488a | test(report): the environment names the version, libraries and display | app/workspace/report_page/diagnostics.rs | 미처리 | - | 아직 검토하지 않음 |
| 232 | 02f0e657 | fix(layout): keep the keyboard on an item of the editor (#1690) | crates/app/locales/workspace.yml, app/explorer/toolbar.rs, app/workspace/edit_layout.rs 외 4 | 미처리 | - | 아직 검토하지 않음 |
| 233 | 61f044e4 | test(menu): a packaged command lists nested submenus (#1691) | crates/platform/src/windows/menu/one.rs | 미처리 | - | 아직 검토하지 않음 |
| 234 | e15a1536 | docs: typing in the list makes a sound when no name matches | docs/keyboard.md | 미처리 | - | 아직 검토하지 않음 |
| 235 | 0b3a22d6 | fix(report): add version, libraries, crash, menus and scaling | app/platform/sys.rs, app/platform/unported/sys.rs, app/shell_host.rs 외 3 | 미처리 | - | 아직 검토하지 않음 |
| 236 | a2467004 | fix(menu): list nested submenus of a packaged command (#1691) | crates/platform/src/windows/menu/one.rs | 미처리 | - | 아직 검토하지 않음 |
| 237 | f9ed2e9d | test(report): use neutral library names | app/workspace/report_page/diagnostics.rs | 미처리 | - | 아직 검토하지 않음 |
| 238 | bd3d7f57 | fix(ops): keep no cell guard open while asking for a drive type | app/explorer/ops.rs | 미처리 | - | 아직 검토하지 않음 |
| 239 | 5fb87d9d | fix(menu): stay open when an extension's window flashes by (#1707) | app/explorer/menu/keys.rs, app/explorer/menu/render.rs, app/tests/popup_menus.rs 외 4 | 미처리 | - | 아직 검토하지 않음 |
| 240 | bd988ede | fix(cloud): show the cloud on folders holding online-only files | app/explorer.rs, app/explorer/cloud.rs, app/explorer/events.rs 외 7 | 미처리 | - | 아직 검토하지 않음 |
| 241 | cb3b0f9e | test(remote): delete in the left pane itself | app/commands.rs, app/explorer/ops.rs, app/explorer/sortopts.rs 외 16 | 미처리 | - | 아직 검토하지 않음 |
| 242 | d96d1ab4 | fix(sizes): tell the lists that show a size, not every window | app/explorer.rs, app/explorer/sizes.rs, app/redraw.rs 외 2 | 미처리 | - | 아직 검토하지 않음 |
| 243 | dd1e8d57 | fix(menu): ask a packaged command for its state before its flags (#1691) | crates/platform/src/windows/menu/one.rs | 미처리 | - | 아직 검토하지 않음 |
| 244 | ae928743 | chore(media): an import only Windows uses | app/media.rs | 미처리 | - | 아직 검토하지 않음 |
| 245 | 7e78cb6b | fix(report): leave out Windows' own libraries that name no company | crates/platform/src/windows/system_report.rs | 미처리 | - | 아직 검토하지 않음 |
| 246 | 9c37a713 | fix(eject): let Windows finish a writable disc first (#1678) | crates/platform/src/windows/eject.rs, crates/platform/src/windows/system_report.rs | 미처리 | - | 아직 검토하지 않음 |
| 247 | 8e7a4a33 | feat(menu): open several selected folders in tabs or windows | app/explorer/menu/build.rs, app/explorer/menu/commands.rs, app/explorer/selection.rs 외 3 | 미처리 | - | 아직 검토하지 않음 |
| 248 | f5b1bf39 | ci: keep the most requested features issue up to date (#1717) | .github/close-stale.mjs, .github/top-requests.mjs, .github/top-requests.test.mjs 외 3 | 미처리 | - | 아직 검토하지 않음 |
| 249 | 98cfb14d | fix(installer): bring the old version back when an update fails (#1723) | app/tests/quiet_update.rs, app/tests/source_checks.rs, app/update.rs 외 3 | 미처리 | - | 아직 검토하지 않음 |
| 250 | 7515bf9d | fix(installer): update around programs still running from Arke (#1739) | app/update.rs, installer/arke.iss | 미처리 | - | 아직 검토하지 않음 |
| 251 | a92bcf74 | chore(release): 0.13.2 | CHANGELOG.md, CHANGELOG.zh-CN.md, CHANGELOG.zh-TW.md 외 2 | 미처리 | - | 아직 검토하지 않음 |
| 139 | f584faeb | fix(menu): open a place's menu as the file list opens its own (#1535) | app/explorer.rs, app/explorer/menu.rs, app/explorer/menu/build.rs 외 16 | 미처리 | - | 시도했으나 7개 파일(explorer.rs, menu/build.rs, home.rs, workspace.rs, home_page.rs, render.rs, sidebar/menu.rs) 충돌, 되돌림. Tetra 즐겨찾기 메뉴·툴바 편집기와 맞춰야 함 |
| 140 | 5061c010 | fix(list): show the cloud state in the icon views | app/explorer/view/decor.rs, app/explorer/view/list.rs | 미처리 | - | 아직 검토하지 않음 |
| 141 | 6f93c03d | test(photos): a photo's cloud state, and a hidden one faded | app/tests/item_decoration.rs | 미처리 | - | 아직 검토하지 않음 |
| 142 | ed5afd5c | test(home): a recent file's menu copies it and adds it to favorites | app/tests/place_menus.rs | 미처리 | - | 아직 검토하지 않음 |
| 143 | ab4dba1f | fix(home): copy a recent file, or make it a favorite, from its menu | app/explorer/menu/access.rs, app/workspace/home_page.rs, app/workspace/sidebar.rs 외 2 | 미처리 | - | 아직 검토하지 않음 |
| 144 | 2c524158 | fix(photos): mark items as the other views do | app/explorer/details.rs, app/explorer/view/decor.rs, app/explorer/view/list.rs 외 2 | 미처리 | - | 아직 검토하지 않음 |
| 145 | d0399472 | test(search): marks, folder sizes and check boxes of the results | app/explorer/checks.rs, app/tests/item_decoration.rs | 미처리 | - | 아직 검토하지 않음 |
| 146 | c4040d87 | test(sidebar): cut, paste, rename and delete a folder of the tree | app/tests/place_menus.rs | 미처리 | - | 아직 검토하지 않음 |
| 147 | b760836e | test(search): name and tell hits named by their whole path | app/explorer/view/cells.rs | 미처리 | - | 아직 검토하지 않음 |
| 148 | c1cf8471 | fix(search): draw the results as the rows of their folders | app/explorer/details.rs, app/explorer/search_select.rs, app/explorer/view/cells.rs 외 2 | 미처리 | - | 아직 검토하지 않음 |
| 149 | 9783292c | fix(search): show the folder sizes that are known | app/explorer/details.rs, app/explorer/sizes.rs, app/explorer/view/list.rs | 미처리 | - | 아직 검토하지 않음 |
| 150 | 83706912 | fix(search): check boxes in the results when they are on | app/explorer/checks.rs, app/explorer/details.rs, app/explorer/search_select.rs 외 1 | 미처리 | - | 아직 검토하지 않음 |
| 151 | f52d5d0f | test(home): name recent files as the list does | app/tests/sidebar_home.rs | 미처리 | - | 아직 검토하지 않음 |
| 152 | ae90afbd | fix(home): name recent files by the extensions setting | app/explorer.rs, app/explorer/view/cells.rs, app/home.rs | 미처리 | - | 아직 검토하지 않음 |
| 153 | e714a30f | test(preview): a previewed folder hides what the list would | app/tests/preview_info.rs | 미처리 | - | 아직 검토하지 않음 |
| 154 | cadc9a11 | fix(preview): list a folder by the file list's hiding rules | app/explorer/preview.rs, app/explorer/preview/load.rs, app/explorer/preview/pane.rs 외 1 | 미처리 | - | 아직 검토하지 않음 |
| 155 | 9e31024c | feat(sidebar): cut, paste, rename and delete a folder from the tree | app/explorer.rs, app/explorer/confirm.rs, app/explorer/events.rs 외 14 | 미처리 | - | 아직 검토하지 않음 |
| 156 | f5320960 | test(menu): a row has the same icon and key in every menu | app/explorer/menu.rs, app/tests/place_menus.rs | 미처리 | - | 아직 검토하지 않음 |
| 157 | 0c12327a | docs(design): where an item's look is decided | app/explorer/view/decor.rs, app/explorer/view/list.rs, docs/design.md | 미처리 | - | 아직 검토하지 않음 |
| 158 | ca29b7b2 | test(favorites): removing one from the file list can be undone | app/tests/favorites.rs | 미처리 | - | 아직 검토하지 않음 |
| 159 | 93dc9384 | fix(favorites): undo a removal from the file list too | app/explorer.rs, app/explorer/favorite_ops.rs, app/explorer/menu/commands.rs 외 2 | 미처리 | - | 아직 검토하지 않음 |
| 160 | 812b0a46 | test(sidebar): a place says what could not be opened | app/tests.rs, app/tests/place_names.rs | 미처리 | - | 아직 검토하지 않음 |
| 161 | b64418aa | fix(sidebar): say why something could not be opened | app/explorer/selection.rs, app/workspace/sidebar/actions.rs | 미처리 | - | 아직 검토하지 않음 |
| 162 | 2f7596c3 | test(tabs): Ctrl+Enter opens every selected folder | app/tests/tabs_and_panes.rs | 미처리 | - | 아직 검토하지 않음 |
| 163 | c2ef51f5 | fix(tabs): Ctrl+Enter opens every selected folder | app/explorer/selection.rs, app/workspace/tabs.rs | 미처리 | - | 아직 검토하지 않음 |
| 164 | 29e293f2 | test(paste): a folder is not pasted into itself | app/tests/file_ops.rs | 미처리 | - | 아직 검토하지 않음 |
| 165 | a8d99749 | fix(paste): refuse a folder pasted into itself | app/explorer/ops.rs | 미처리 | - | 아직 검토하지 않음 |
| 166 | afcffadc | test(archives): an extraction can be undone, or Ctrl+Z says it can't | app/tests.rs, app/tests/compress.rs, app/tests/extract_undo.rs | 미처리 | - | 아직 검토하지 않음 |
| 167 | f97d72a4 | fix(archives): undo exactly what an extraction made, or say no | crates/app/locales/operations.yml, app/explorer.rs, app/explorer/events.rs 외 4 | 미처리 | - | 아직 검토하지 않음 |
| 168 | d2293b06 | test(undo): shortcuts, Move to new folder and restored items | app/tests.rs, app/tests/made_undo.rs | 미처리 | - | 아직 검토하지 않음 |
| 169 | 7687d7dc | fix(undo): shortcuts, Move to new folder and restored items | crates/app/locales/operations.yml, app/explorer.rs, app/explorer/events.rs 외 4 | 미처리 | - | 아직 검토하지 않음 |
| 170 | a74d49ec | test(workspaces): one Ctrl+Shift+T brings back the replaced tabs | app/tests/workspaces_more.rs | 미처리 | - | 아직 검토하지 않음 |
| 171 | 67ad350c | fix(workspaces): bring the replaced tabs back together | app/workspace/saved.rs, app/workspace/tabs.rs | 미처리 | - | 아직 검토하지 않음 |
| 172 | 29e0ae09 | test(drag): list every place that takes a drop | app/tests/source_checks.rs | 미처리 | - | 아직 검토하지 않음 |
| 173 | d65e7c4d | test(sidebar): Paste is offered wherever files can go | app/tests/place_menus.rs | 미처리 | - | 아직 검토하지 않음 |
| 174 | 3ac61de0 | fix(sidebar): offer Paste wherever files can go | app/workspace/sidebar.rs, app/workspace/sidebar/menu.rs, docs/features.md | 미처리 | - | 아직 검토하지 않음 |
| 175 | d43de941 | fix: join the batch's renames, undo and phone rules | app/explorer.rs, app/explorer/events.rs, app/explorer/ops.rs 외 3 | 미처리 | - | 아직 검토하지 않음 |
| 176 | cc42264c | test: a lint | app/tests/follow_rename.rs | 미처리 | - | 아직 검토하지 않음 |
| 177 | 689c80f7 | chore: format and lint the second batch | app/explorer/favorite_ops.rs, app/explorer/menu/archive.rs, app/settings.rs 외 8 | 미처리 | - | 아직 검토하지 않음 |
| 178 | 70d70cdf | test: menus with the row of buttons, and the Properties question | app/tests/favorites.rs, app/tests/keyboard_reach.rs, app/tests/place_names.rs | 미처리 | - | 아직 검토하지 않음 |
| 179 | b32dceb6 | ci(perf): room for the shared marks and menus, and a lint on Linux | .github/perf/exe-size-budget, .github/perf/exe-size-budget-thin, app/shell.rs | 미처리 | - | 아직 검토하지 않음 |
| 180 | ecfd3585 | fix(sidebar): keep the tree in step with undo, moves and renames | app/explorer/ops.rs, app/tests/place_menus.rs, app/workspace/sidebar/tree.rs | 미처리 | - | 아직 검토하지 않음 |
| 181 | 98377148 | fix(ops): never let Windows delete a batch for good unasked | app/explorer/ops.rs, crates/platform/src/types.rs, crates/platform/src/windows/fast_recycle.rs 외 5 | 미처리 | - | 아직 검토하지 않음 |
| 182 | 85462c11 | fix(ops): say what was deleted for good once Windows had asked | app/op_center.rs | 미처리 | - | 아직 검토하지 않음 |
| 183 | 33e6f8a9 | fix(undo): Ctrl+Z on Home, the Recycle Bin page and in the sidebar | app/commands.rs, app/explorer/ops.rs, app/tests/recycle_bin.rs 외 1 | 미처리 | - | 아직 검토하지 않음 |
| 184 | d91d0478 | fix(pages): show the covered pane's notices on every page | app/recycle_bin.rs, app/tests/recycle_bin.rs, app/workspace/pages.rs 외 2 | 미처리 | - | 아직 검토하지 않음 |
| 185 | f8b1511e | test(linux): the installer refreshes an icon cache that is there | crates/platform/src/linux/desktop_entry.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 186 | 37c7413b | test(places): one unreadable sync root must not drop the list | app/cloud_places.rs, app/platform/windows.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 187 | 27092e33 | test(hotkey): Alt+Shift with punctuation as a global key (#1688) | app/commands.rs, crates/platform/src/hotkey.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 188 | 36c53de4 | fix(linux): refresh the icon cache after install.sh (#1704) | packaging/linux/install.sh | 완료 | Tetra에 맞게 수정 | install.sh 충돌 해결, Tetra 표기 유지하고 refresh_icon_cache 적용 (묶음 B, #139-184 미반영 브랜치) |
| 189 | 21455481 | fix(hotkey): record Alt+Shift with punctuation as a global key (#1688) | crates/platform/src/hotkey.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 190 | b7f01d1b | fix(places): skip only the sync root that can't be read | app/cloud_places.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 191 | 2162da92 | test(source): wrappers must call through, RoutingFs included | app/tests/source_checks.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 192 | c88b5136 | test(remote): a local size walk goes through RoutingFs unchanged | crates/remote/src/routing.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 193 | 938e2e40 | test(core): a symlink to a folder is a folder on Linux | crates/core/src/entry.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 194 | 86cda067 | fix(remote): RoutingFs forwards the local folder size walk | crates/core/src/fs.rs, crates/remote/src/routing.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 195 | 11cfe1fa | fix(core): treat a symlink to a folder as a folder on Linux (#1703) | crates/core/src/entry.rs, crates/core/src/fs.rs, crates/core/src/link.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 196 | d65e21e8 | test(report): the issue address keeps errors and what surrounds them | app/workspace/report_page.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 197 | f2c7f3f6 | fix(report): put errors and their surroundings first in the address | app/workspace/report_page.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 198 | 57a8055a | test(list): a key no name matches plays the system's sound | app/remote_shell.rs, app/shell.rs, app/tests.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 199 | 2ac7d530 | test(report): the page and the form say how to bring in the whole report | app/workspace/report_page.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 200 | a9da23bb | feat(list): a sound when no name matches what is typed (#1693) | app/explorer/list_ime.rs, app/explorer/selection.rs, app/platform/windows.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 201 | 8c1f89a8 | fix(report): say how to bring the whole report into the GitHub form | .github/ISSUE_TEMPLATE/bug_report.yml, crates/app/locales/settings.yml, app/workspace/report_page.rs | 완료 | Tetra에 맞게 수정 | bug_report.yml 충돌 해결, Tetra 표기 유지 (묶음 B, #139-184 미반영 브랜치) |
| 202 | ad9e996a | test(list): a name cut after its leading dash keeps the dash (#1345) | app/tests/listing.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 203 | cd7d4fa5 | test(release): the release notice should ask for a new problem report | app/workspace/report_page.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 204 | c4541462 | fix(release): ask for a new problem report if the issue still happens | .github/release-notice.sh | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 205 | 49f7b872 | fix(list): keep the dash of a cut name that starts with one (#1345) | third_party/README.md, third_party/gpui-pre/src/text_system/line_wrapper.rs, third_party/patches/gpui-pre/0014-src-text-system-line-wrapper-rs.patch | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 206 | 454506bd | test(photos): a picture on a server must not wait for a thumbnail | app/tests/remote.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 207 | 9e8de3c9 | fix(photos): pictures on a server show their icon, not a blank tile | app/explorer.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 208 | 3c4be9f3 | test(remote): Alt+Enter must open no Properties window on a server | app/tests/remote.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 209 | 4e9b8b4c | test(a11y): an item is read as its view shows it | app/tests/tests_columns.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 210 | b060c963 | fix(remote): Alt+Enter opens no Properties window on a server | app/explorer/selection.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 211 | af322ebf | test(remote): Ctrl+N must not open a window on a server folder | app/tests/remote.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 212 | f84944a5 | fix(remote): Ctrl+N on a server folder opens a plain new window | app/workspace/tabs.rs | 완료 | Tetra에 맞게 수정 | single_window(새 탭) 유지, 다중 창 경로에만 서버 폴더 규칙 적용 (묶음 B, #139-184 미반영 브랜치) |
| 213 | 1bc6bd95 | test(remote): a change reaches the other pane on the same server folder | app/tests/remote.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 214 | 04736dd4 | test(ops): a failed operation should leave one line without names | app/explorer/ops.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 215 | ae11ce53 | fix(remote): a change in one pane reaches the other on the same folder | app/explorer/ops.rs, app/workspace/events.rs, app/workspace/sidebar.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 216 | bc836121 | fix(a11y): read what the view shows of an item (#1687) | app/explorer/details.rs, app/explorer/dimensions.rs, app/explorer/view/list.rs 외 2 | 완료 | Tetra에 맞게 수정 | Tetra Tags 열 유지, hit_size 없는 검색 행은 폴더 크기 빈칸, search_row shell 인자 제거 (묶음 B, #139-184 미반영 브랜치) |
| 217 | a3517892 | test(env): variables changed while Arke runs reach its children (#1568) | crates/platform/src/env_sync.rs, crates/platform/src/lib.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 218 | 2a2cc72f | test(sort): no created or dimensions sort on a server | app/explorer/menu/build.rs, app/explorer/sortopts.rs, app/explorer/toolbar.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 219 | 6e799c70 | fix(sort): offer no created or dimensions sort on a server | app/explorer/details.rs, app/explorer/sortopts.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 220 | 42fc5046 | fix(ops): one log line per failed operation, with no names | app/explorer/ops.rs, app/op_center.rs, app/platform/sys.rs 외 3 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 221 | 2db9369b | fix(env): follow the system's environment variables live (#1568) | crates/platform/src/env_sync.rs, crates/platform/src/windows.rs, crates/platform/src/windows/devnotify.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 222 | ac848999 | test(net): every is-it-on-the-network check must agree | crates/platform/src/windows/fast_copy.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 223 | 9b75b620 | refactor(net): core's network check reads paths through network_hint | crates/core/src/path.rs, crates/core/src/winfs.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 224 | df23f709 | refactor(net): the platform layer's network check uses network_hint | crates/platform/src/windows.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 225 | 573142d7 | refactor(net): fast copy's network check uses network_hint | crates/platform/src/windows/fast_copy.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 226 | b3c4796d | refactor(media): use core's is_unc instead of a copy | app/media.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 227 | 834a3c27 | test(sizes): a change deep inside a folder updates its row (#1349) | app/explorer.rs, app/explorer/sizes.rs, app/tests/folder_sizes.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 228 | 89064305 | feat(platform): read Windows version, libraries and scaling for reports | crates/platform/Cargo.toml, crates/platform/src/types.rs, crates/platform/src/windows.rs 외 1 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 229 | 1e5f6e09 | test(layout): the keyboard is always on something in the editor | app/tests/edit_layout.rs | 완료 | 건너뜀 | 레이아웃 편집기 테스트 — Tetra에 없음(edit_layout.rs 삭제) |
| 230 | 47f7c9a1 | fix(sizes): update a row's folder size when its contents change (#1349) | app/explorer/sizes.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 231 | 2097488a | test(report): the environment names the version, libraries and display | app/workspace/report_page/diagnostics.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 232 | 02f0e657 | fix(layout): keep the keyboard on an item of the editor (#1690) | crates/app/locales/workspace.yml, app/explorer/toolbar.rs, app/workspace/edit_layout.rs 외 4 | 완료 | 건너뜀 | 레이아웃 편집기 수정 — Tetra에 없음 |
| 233 | 61f044e4 | test(menu): a packaged command lists nested submenus (#1691) | crates/platform/src/windows/menu/one.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 234 | e15a1536 | docs: typing in the list makes a sound when no name matches | docs/keyboard.md | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 235 | 0b3a22d6 | fix(report): add version, libraries, crash, menus and scaling | app/platform/sys.rs, app/platform/unported/sys.rs, app/shell_host.rs 외 3 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 236 | a2467004 | fix(menu): list nested submenus of a packaged command (#1691) | crates/platform/src/windows/menu/one.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 237 | f9ed2e9d | test(report): use neutral library names | app/workspace/report_page/diagnostics.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 238 | bd3d7f57 | fix(ops): keep no cell guard open while asking for a drive type | app/explorer/ops.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 239 | 5fb87d9d | fix(menu): stay open when an extension's window flashes by (#1707) | app/explorer/menu/keys.rs, app/explorer/menu/render.rs, app/tests/popup_menus.rs 외 4 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 240 | bd988ede | fix(cloud): show the cloud on folders holding online-only files | app/explorer.rs, app/explorer/cloud.rs, app/explorer/events.rs 외 7 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 241 | cb3b0f9e | test(remote): delete in the left pane itself | app/commands.rs, app/explorer/ops.rs, app/explorer/sortopts.rs 외 16 | 완료 | Tetra에 맞게 수정 | Tetra에 없는 edit_layout.rs 서식 변경은 버리고 나머지는 적용 (묶음 B, #139-184 미반영 브랜치) |
| 242 | d96d1ab4 | fix(sizes): tell the lists that show a size, not every window | app/explorer.rs, app/explorer/sizes.rs, app/redraw.rs 외 2 | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 243 | dd1e8d57 | fix(menu): ask a packaged command for its state before its flags (#1691) | crates/platform/src/windows/menu/one.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 244 | ae928743 | chore(media): an import only Windows uses | app/media.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 245 | 7e78cb6b | fix(report): leave out Windows' own libraries that name no company | crates/platform/src/windows/system_report.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 246 | 9c37a713 | fix(eject): let Windows finish a writable disc first (#1678) | crates/platform/src/windows/eject.rs, crates/platform/src/windows/system_report.rs | 완료 | 그대로 적용 | 충돌 없이 적용, 검토함 (묶음 B) |
| 247 | 8e7a4a33 | feat(menu): open several selected folders in tabs or windows | app/explorer/menu/build.rs, app/explorer/menu/commands.rs, app/explorer/selection.rs 외 3 | 완료 | Tetra에 맞게 수정 | Excel 행과 single_window 탭 동작 유지하며 여러 폴더 열기 적용 (묶음 B, #139-184 미반영 브랜치) |
| 248 | f5b1bf39 | ci: keep the most requested features issue up to date (#1717) | .github/close-stale.mjs, .github/top-requests.mjs, .github/top-requests.test.mjs 외 3 | 완료 | 건너뜀 | Arke 이슈 자동화(top-requests) — Tetra에 적용 안 함 |
| 249 | 98cfb14d | fix(installer): bring the old version back when an update fails (#1723) | app/tests/quiet_update.rs, app/tests/source_checks.rs, app/update.rs 외 3 | 완료 | Tetra에 맞게 수정 | installer/tetra.iss로 옮김(Tetra 표기·AppId·ExecAsOriginalUser·ExistingExeMayRun 유지), update.rs 이름 tetra-로 맞춤 (묶음 B, #139-184 미반영 브랜치) |
| 250 | 7515bf9d | fix(installer): update around programs still running from Arke (#1739) | app/update.rs, installer/arke.iss | 완료 | Tetra에 맞게 수정 | installer/tetra.iss로 옮김(Tetra 표기, ExecAsOriginalUser 유지), CloseApplications=no (묶음 B, #139-184 미반영 브랜치) |
| 251 | a92bcf74 | chore(release): 0.13.2 | CHANGELOG.md, CHANGELOG.zh-CN.md, CHANGELOG.zh-TW.md 외 2 | 완료 | 건너뜀 | Arke 0.13.2 릴리스(changelog) — Tetra 버전 체계와 다름 |
