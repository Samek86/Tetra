# Tetra 이식 계획

이 문서는 구현 순서를 정하기 위한 조사다. 이 변경에서는 제품을 Tetra로 바꾸고, 아래 기능은 아직 넣지 않는다.

Tetra는 [Arke](https://github.com/Koimsurai/Arke) (AGPL-3.0) `7676050` (v0.12.1)에서 갈라졌다.
저장소는 [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra) 다.
크레이트 이름(`arke-app`, `arke-core` 등)은 그대로 두고, 실행 파일만 `tetra.exe` / `tetra-indexd.exe` 다.

비교 대상 Panegrid는 [https://github.com/Samek86/grids](https://github.com/Samek86/grids) 이고, 그 주소는 [https://github.com/Samek86/maguro](https://github.com/Samek86/maguro) 로 이어진다. 라이선스는 MIT, 저작권은 © 2026 efww, Samek86 이다. 실행 파일은 `maguro.exe`, 설정은 `%APPDATA%\Maguro\maguro.json`, 휴대 표시는 `portable.txt`, 전역 단축키는 Win+Shift+E 다. 이 저장소는 읽기만 했고 수정하지 않았다.

아래 1절은 이식 전의 Arke 구조다. 4칸 분할의 현재 결정은 3절 표 아래를 본다.

## 1. Arke 구조

### 분할과 탭

한 창은 워크스페이스이고, 그 안에 탭이 있다. 탭의 데이터는 `crates/app/src/workspace.rs` 의 `Tab` 이다.

- `panes: Vec<Pane>` — 칸 목록. 길이로 “나뉘었는지”를 본다 (`is_split` 는 `panes.len() > 1`).
- `active_pane` — 키보드와 명령이 가는 칸.
- `ratio: f32` — 왼쪽 칸이 차지하는 너비 비율. 값이 하나뿐이다.
- `synced`, `compare` — 두 칸이 같은 폴더를 따라가거나, 두 폴더를 비교한다.

그리기는 가로 스플리터 하나다. `crates/app/src/workspace/panes.rs` 의 `split()` 은 이미 나뉜 탭이면 바로 돌아간다. `unsplit` 은 남기는 쪽의 비율을 `1 - keep` 으로 계산한다. 탭을 합칠 때(`merge_tabs`)는 어느 쪽이든 이미 나뉘어 있으면 거절한다. 동기화의 맞은편 경로는 `paths[1 - i]` 다. 사이드바의 `TabRow::is_split` (`crates/app/src/workspace/sidebar.rs`) 도 제목이 두 개 이상인지만 본다.

세션 저장은 `crates/app/src/settings.rs` 의 `SessionTab` 이다. `panes: Vec<PathBuf>` 로 경로 목록은 이미 여러 개 넣을 수 있지만, 비율은 `ratio` 하나다. 알 수 없는 키는 `other` (serde flatten) 로 남겨 두므로, 나중에 필드를 더해도 옛 설정 파일을 깨지 않는다.

### 칸을 2개로 묶는 곳

| 위치 | 제한 |
| --- | --- |
| `panes.rs` `split` | 이미 분할이면 추가 분할 없음 |
| `Tab.ratio` | 가중치가 하나 (왼쪽 너비) |
| `unsplit` | 양쪽뿐 (`1 - keep`) |
| `merge_tabs` | 분할된 탭은 합치지 않음 |
| 동기화·비교 | 인덱스가 `0` 과 `1` |
| 접근성 문자열 | “Split into two panes” |
| 미리보기 | 공유 미리보기가 활성 칸 하나를 전제 |

레이아웃 종류(1칸, 가로 2, 세로 2, 2×2, 3칸)를 나타내는 값이 없다. 방향도 가로뿐이다.

### 4칸까지 가려면

1. 레이아웃 열거형을 둔다. 예: `1`, `2h`, `2v`, `2x2`, `3`. 칸 수는 4를 넘기지 않는다. Maguro의 4×4(16칸)는 범위 밖이다.
2. `ratio` 하나를 칸 경계마다의 가중치로 바꾼다. 2×2 는 가로·세로 가중치가 각각 필요하다.
3. `split` 이 “이미 둘이면 중단” 대신 “레이아웃이 허용하는 다음 칸”을 열게 한다. `unsplit` / 탭 병합 / 동기화 / 비교는 2칸 전제를 걷어 낸다. 비교와 동기화는 처음에는 2칸 레이아웃에서만 켜 두는 편이 안전하다.
4. 세션에 레이아웃과 가중치를 저장한다. 옛 파일의 `panes` + `ratio` 는 1칸 또는 가로 2칸으로 읽는다.
5. 그리기, 키보드(칸 이동), 접근성 이름, 사이드바의 분할 표시를 칸 수에 맞춘다.

데이터 경로는 이미 `Vec` 이라 저장 형식의 절반은 갖춰져 있다. 어려운 쪽은 그리기와, 2칸을 가정하는 명령이다.

### 즐겨찾기

설정(`crates/app/src/settings.rs`)에는 세 갈래가 있다.

- `pinned: Vec<PathBuf>` — 타일 아래 목록.
- `favorites: Option<Vec<PathBuf>>` — 홈 타일. `FAVORITES_MAX` 는 12.
- `quick_access_seen`, `recycle_pinned` — 탐색기 빠른 실행에서 가져온 항목을 다시 넣지 않기 위한 기록.

표시 이름은 `crates/app/src/place_names.rs` 의 `favorite_names`, `place_names` 다. 화면은 `crates/app/src/quick_access.rs`, `crates/app/src/workspace/sidebar/favorites.rs`, `tiles.rs`, `menu.rs` 다. 중첩 그룹은 없다. 순서는 벡터 순서뿐이다.

설정 파일은 `%APPDATA%\Tetra\settings.json` (이전에는 `%APPDATA%\Arke`). JSON 필드 이름(`open_folders_in_arke` 등)은 바꾸지 않았다. 데이터 디렉터리가 달라서 Arke 설정과 섞이지 않고, 키를 바꾸면 이 포크의 이후 버전만 깨진다.

### 그 밖의 저장

`crates/platform/src/paths.rs` 의 `APP_DIR` 이 폴더 이름이다. 로그는 `%LOCALAPPDATA%\Tetra\tetra.log` (넘치면 `tetra.old.log`). 실행 파일 옆의 `portable` 파일 또는 `data` 폴더가 있으면 그쪽으로 모은다. 검색 인덱스 서비스는 `TetraIndex`, 파이프 `\\.\pipe\tetra-indexd`, 설치 위치 `%ProgramFiles%\Tetra\tetra-indexd.exe`.

## 2. Panegrid / Maguro 에서 보이는 기능

README, `README.ko.md`, `docs/`, `src/` 기준이다. 구현 세부가 아니라 쓰는 사람이 만나는 기능이다.

1. 레이아웃 갤러리. 프리셋은 최대 4×4. 경계를 드래그하고, 이름을 붙인 세션을 `.maguro` 로 저장한다. (`src/session`, `src/pane`)
2. 창 탭, 그리고 칸 안의 또 다른 탭.
3. 세로 창 탭.
4. 아이콘만 있는 도구막대. 아이콘이 약 99개, 넘치면 More.
5. 도구막대 편집기. (`src/toolbar.rs`)
6. 탭 고정, 잠금, 색.
7. 칸 드래그로 이동. Ctrl+드래그는 복사, 가운데에 놓으면 맞바꾸기, 가장자리에서 분할.
8. 칸마다 강조 색.
9. 속도. robocopy 로 빠르게 붙여넣기. Everything 검색은 Ctrl+F. (`src/everything`)
10. 즐겨찾기 그룹. 폴더와 파일을 묶고, 빠른 실행 고정, Ctrl+B, 떨어뜨려 고정.
11. 빠른 미리보기 F3/Space. 압축을 폴더처럼, ISO/VHD 마운트, HWP 를 포함한 미리보기, 확대, 재생.
12. 바꿀 수 있는 상황에 맞는 메뉴.
13. 일괄 이름 바꾸기 Ctrl+Shift+R, 미리보기가 바로 갱신. (`src/rename`)
14. 서버. SMB/WebDAV 는 직접, SFTP/FTP 는 rclone + WinFsp. 암호는 자격 증명 관리자. (`src/remote`)
15. Excel 을 읽기 전용으로 열고 A1, 100% 로 정리. (`src/excel`)
16. 파일 바구니 Ctrl+Shift+B. (`src/basket.rs`)
17. 폴더 감시 Ctrl+Shift+W. 파일 하나도 감시. (`src/watch`)
18. 클립보드 경로 Alt+Z, 전역. (`src/clippath.rs`)
19. 탭 목록 Ctrl+Shift+L. (`src/tablist.rs`)
20. 작업 공간 9칸. Ctrl+Alt+1..9.
21. 대화상자 점프 Ctrl+Alt+G. 다른 프로그램의 열기/저장 창으로 현재 폴더를 넣는다. (`src/dialogjump.rs`)
22. 중요 표시 Ctrl+Alt+S. `marks.json` 은 설정과 따로 두고, 이름 바꾸기·이동·휴지통을 따라간다. (`src/marks`)
23. 디스크 사용량 트리맵. (`src/diskusage`)
24. 테마(밝게/어둡게), 기본 강조색 `#0A9BD6`, 언어 en/ja/ko.

Arke 에 이미 있는 것: 2칸 분할, 탭(세로 사이드바 포함), 이름 있는 작업 공간, 퀵 룩, 미리보기, 일괄 이름 바꾸기, 선반(바구니와 비슷함), 자체 검색 인덱스(Everything 아님), 자체 SFTP/WebDAV(rclone 아님), 테마, 자체 상황에 맞는 메뉴, 레이아웃 편집기, 비교, “폴더를 Tetra에서 열기”, 속성 안의 폴더 크기(트리맵은 아님).

## 3. 이식 후보

열: 기능, Panegrid 위치, Arke/Tetra 에 대응이 있는지, 난이도(상/중/하), 의존성·위험, 추천.

라이선스: Maguro/Panegrid 는 MIT 다. 코드를 가져오면 그 저작권 표시(© 2026 efww, Samek86)를 남긴다. Tetra 의 AGPL 코드를 Panegrid/Maguro 로 복사하지 않는다.

| 기능 | Panegrid 위치 | 대응 | 난이도 | 의존성·위험 | 추천 |
| --- | --- | --- | --- | --- | --- |
| 최대 4칸 분할 (1 / 가로 2 / 세로 2 / 2×2 / 3) | `src/pane`, `src/session` 의 레이아웃. Maguro 는 4×4 까지 | 진행 중. 열 우선 격자, 칸 4개, 열·행 각 4 | 상 | 복사·이동·동기화·비교는 칸이 정확히 2개일 때만. 탭 합치기는 가장자리만 | 진행 중 |
| 즐겨찾기 그룹 (폴더·파일, 중첩, 순서) | 즐겨찾기, 빠른 실행, Ctrl+B | 평면 목록, 타일 12개, 빠른 실행 동기화 | 중 | 설정 스키마와 사이드바. 탐색기에서 지운 항목이 다시 생기면 안 됨 | 높음. Tetra 목표 |
| 중요 표시 | `src/marks`, `marks.json` | 없음 | 중 | 이름 바꾸기·이동·휴지통과 같이 가야 함. 설정 파일과 분리하는 편이 맞음 | 높음 |
| 파일 바구니 | `src/basket.rs` | 선반이 비슷함 | 하–중 | 선반과 역할이 겹침. 있는 선반을 넓힐지, 따로 둘지 먼저 정함 | 중간 |
| 폴더 감시 | `src/watch` | 폴더 변화 감시는 검색·새로고침에 있음. 지정한 파일만 보는 감시는 없음 | 중 | 감시 수, 알림이 작업을 막지 않을 것 | 중간 |
| 클립보드 경로 (전역) | `src/clippath.rs`, Alt+Z | 경로 복사와 전역 단축키 틀은 있음 | 중 | 전역 단축키가 다른 프로그램과 겹침 | 중간 |
| 칸마다 강조 색 | 칸 설정 | 테마 강조색은 창 전체 | 하 | 테마 토큰만 칸으로 내리면 됨 | 중간 |
| 대화상자 점프 | `src/dialogjump.rs` | 없음 | 상 | 다른 프로세스의 열기/저장 대화상자. UI 자동화, 깨지기 쉬움 | 낮음 (나중에) |
| 칸 드래그로 재배치 | 칸 드래그 | 파일 드래그는 있음. 칸 자체를 옮기지는 않음 | 상 | 4칸 레이아웃이 먼저 | 낮음 (4칸 다음) |
| 디스크 사용량 트리맵 | `src/diskusage` | 속성 창의 폴더 크기 | 중 | 큰 트리를 UI 스레드 밖에서 걷는 일 | 중간 |
| 4×4, 16칸 | 레이아웃 갤러리 | 없음. Tetra 목표는 4칸 | 상 | 창이 좁아지고 세션·접근성이 커짐 | 낮음. 하지 않음 |
| 칸 안의 탭 | 중첩 탭 | 창 탭은 있음 | 상 | 탭 모델이 두 겹이 됨 | 낮음 |
| Everything 검색 | `src/everything` | 자체 인덱스 (`tetra-indexd`) | 중 | 외부 프로그램에 묶임. 이미 인덱스가 있음 | 낮음 |
| rclone SFTP/FTP | `src/remote` | 자체 SFTP/WebDAV | 중 | 두 번째 전송 경로. 자격 증명 대상은 이미 `Tetra:<host>` | 낮음 |
| Excel 정리 (A1, 100%) | `src/excel` | 미리보기는 있음 | 중 | Excel 설치본에 의존, 용도가 좁음 | 낮음 |
| 번호 작업 공간 9개 | 작업 공간 슬롯 | 이름 있는 작업 공간 | 하 | 있는 모델과 겹침 | 낮음 |
| 일괄 이름 바꾸기, 퀵 룩, 도구막대 편집, 세로 탭, 기본 폴더 프로그램 | `src/rename`, 미리보기, `src/toolbar.rs`, `src/folderapp` | 이미 있음 | — | 다시 만들 이유 없음 | 하지 않음 |

### 4칸 분할 — 진행 중

열 우선 격자(`workspace/grid.rs`)다. 칸은 최대 4개이고, 가로는 최대 4열, 세로는 최대 4행이다. 비율은 건드린 경계만 나눈다. 세션은 옛 `ratio` 를 읽고, 가로 2열일 때는 `ratio` 를 그대로 쓴다. 복사·이동·동기화·비교는 칸이 정확히 2개일 때만 나온다. 탭을 내용 위에 놓아 합치는 것은 가장자리뿐이고, 가운데에 놓거나 칸이 여러 개인 탭은 합치지 않는다. 탭 이름은 활성 칸의 폴더(고정 이름이나 페이지 이름이 있으면 그것)이고, 칸이 2·3·4개면 그 옆에 강조색 사각형에 숫자를 그린다. 작업 표시줄 제목에는 개수를 붙이지 않는다.

## 4. 구현 순서

한 풀 리퀘스트에 기능 하나.

1. 4칸 레이아웃. 진행 중. 결정은 3절의 “4칸 분할 — 진행 중”. 세션은 옛 `ratio` 를 읽는다.
2. 즐겨찾기 그룹. 폴더와 파일, 중첩, 순서. 타일 상한은 그 PR에서 다시 정한다.
3. 중요 표시. `marks.json` 을 설정과 분리.
4. 파일 바구니. 선반을 넓힐지 결정한 뒤 차이만 구현.
5. 폴더 감시. 고른 폴더와 파일.
6. 클립보드 경로. 있는 전역 단축키 경로에 올린다.
7. 칸 강조 색.
8. 대화상자 점프.
9. 칸 드래그로 재배치. 4칸 레이아웃 위.
10. 디스크 사용량 트리맵.

각 PR 은 그 기능의 설정 키와 테스트만 건드린다. 비교·동기화는 2칸 레이아웃에 남겨 두고, 2×2 에서 켜는 일은 별도 PR 로 미룬다.

## 5. 후속 목록

Jun 의 피드백을 여기에 적는다.

- 활성 칸 강조는 테두리 색만 바꾼다. 배경 틴트는 없다. 이 PR 에서 반영.
- 칸 번호는 도구 버튼과 같은 크기의 둥근 사각형이고, 그 안에 숫자 1·2·3·4 를 가운데 둔다. 이 PR 에서 반영.
- 탭 이름은 폴더 이름만 두고, 칸이 2·3·4개면 그 옆에 강조색 사각형에 숫자를 그린다. 세로 목록과 가로 탭 막대 모두. 이 PR 에서 반영.
- → 옆에 ↓ 를 두어 현재 폴더를 아래 칸으로 연다. 칸이 4개면 둘 다 꺼진다. 이 PR 에서 반영.
- 사이드바 2열 + 세로 탭 열 + 탭 색·잠금 (PR A)
- Jun: Maguro의 "Blank"는 사용자가 만든 그룹이다. 탭 색과 잠금은 지금 넣는다.
- 빈 곳 더블클릭으로 상위 폴더. Maguro는 이 설정을 기본으로 켜 두고 (`src/pane/native/win.rs`의 `blank_double`), 자세히·아이콘 목록의 빈 곳에서 상위 폴더로 간다. 드라이브 루트는 Tetra의 위로(홈)와 같고, 홈(This PC)에서는 위로가 아무 일도 하지 않는다.
- 제목줄 커스텀 메뉴 T1 (이 PR). 검색은 제목줄 오른쪽, 창 버튼 앞. 왼쪽에는 고정 버튼 줄: 새 폴더 · 붙여넣기 | 잘라내기 · 복사 · 이름 바꾸기 · 삭제 | 정렬 · 보기 옵션 · 동기 탐색 · 비교 · 미리보기 | → · ↓. 쓸 수 없으면 숨기지 않고 흐리게. 좁으면 » 더 보기. F6 로 메뉴에 간다. 칸 줄에는 배지, 위로, 주소줄만 남긴다. "탭을 제목줄에"이면 메뉴는 탭 아래 한 줄. 비교 칩은 상태줄. `pane_bar_order` / `pane_bar_hidden` 은 그대로 읽고, 이 메뉴는 아직 따르지 않는다. 설계는 `docs/toolbar-design.md`.
- T2 (다음). 레이아웃 편집기에 제목줄 메뉴 구역을 넣어 추가·제거·순서·구분선. 저장된 `pane_bar_order` / `pane_bar_hidden` 을 처음 배치로 옮긴다. 옛 키는 남긴다.
- T3 (필요할 때). 새 텍스트 파일, 속성, 경로 복사, 터미널, 칸 닫기, 숨김 파일 토글, 폴더·파일 열기 대상.
