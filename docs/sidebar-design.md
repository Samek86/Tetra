# 왼쪽 사이드바 재설계 (즐겨찾기 트리 + 세로 탭 열)

Jun이 Maguro를 쓰는 방식에 맞춰 Tetra의 왼쪽 영역을 바꾸는 설계입니다. **코드와 PR은 없습니다.** 조사만 했고 두 저장소 모두 수정하지 않았습니다.

기준: Tetra는 PR #10 브랜치 `cursor/four-pane-grid-a5eb` 의 `1846e4e` (main은 `1a57969`). Maguro는 `Samek86/grids` main `c4279ab` (제품명 Maguro, 크레이트 `maguro 0.3.7`, 원본 `efww/grids`).
작업 사본: `/workspace/src/tetra`(PR #10 헤드로 체크아웃), `/workspace/src/grids`(읽기 전용).

주의: Jun의 스크린샷은 비공개 첨부라 이 조사에서는 열어 보지 못했습니다. 화면 설명은 요청에 적힌 글을 근거로 했고, 코드로 확인되는 것만 단정했습니다. 확인되지 않는 것은 맨 아래 "Jun에게 물을 것"에 모았습니다.

## 1. 요약

1. Maguro 왼쪽은 **세 줄기**입니다. ① 즐겨찾기 패널(맨 위 "탐색기 핀" 가상 그룹 + 사용자 즐겨찾기 트리), ② 그 아래 폴더 트리, ③ 별도의 **세로 탭 열**(윈도우 탭 전용, 너비 100~600 DIP, 기본 180). 스크린샷의 "왼쪽 열 + 탭 열"은 ①(②)와 ③입니다.
2. Maguro의 탭 열은 `vertical_tabs` 설정 하나로 켜고 끕니다. 켜면 탭이 즐겨찾기 패널과 격자 사이의 열로 가고, 끄면 맨 위 한 줄입니다. 탭 색(8색), 잠금, ×, +, 드래그 순서 바꾸기가 다 있습니다.
3. Maguro의 탐색기 핀은 사용자 트리에 **섞이지 않습니다.** 매번 Quick Access 셸 폴더를 읽어 화면에만 그리는 읽기용 그룹입니다(`RowKind::Pins`/`Files`). 사용자 트리(`favorites_tree`)는 따로 JSON으로 저장합니다.
4. Maguro는 즐겨찾기 항목 종류가 **6가지**입니다: 폴더, 파일, 특수 폴더(PC·휴지통·제어판·네트워크 등), 명령, URL, 원격 데스크톱(RDP). 서버(SMB/WebDAV/SFTP/FTP)도 같은 트리에 들어가는 별도 종류입니다. "그룹"은 경로 없는 노드이고, 중첩이 됩니다.
5. Maguro UI는 **GPUI가 아닙니다.** Win32 + GDI/Direct2D(`windows` 0.62 크레이트)로 직접 그립니다. 그래서 UI 코드는 복사할 수 없고 Tetra(GPUI)에서 다시 만들어야 합니다. 복사 후보는 `session/favtree.rs`, `session/favitem.rs`, `session/favseed.rs` 의 **순수 로직**뿐입니다.
6. Tetra는 지금 한 줄 사이드바입니다. 맨 위 큰 아이콘은 사실 "Quick Access"가 아니라 **즐겨찾기 타일**(`Settings.favorites`, 최대 12개)이고, Windows 핀은 **한 번 가져와 합친 뒤 끊어진** 상태입니다(`quick_access.rs`). 세로 탭은 같은 열 맨 아래에 `places_split` 구분선으로 나뉜 목록입니다.
7. 사이드바 너비는 전역 `theme::sidebar_width()` 하나이고 호출처가 15곳입니다. 탭 열을 이 값에 **더해 넣으면** 패널 계산 코드를 거의 안 건드립니다. 이것이 PR A의 핵심입니다.
8. 제안: **PR A**(2열 + 세로 탭 열) → **PR B**(Quick Access 가상 그룹 + 컴팩트 행) → **PR C**(통합 트리: 그룹·이름 바꾸기·접기·순서) → **PR D**(파일/특수 폴더 종류) → 이후 명령·URL·RDP는 필요할 때. 이유와 순서는 6절.

## 2. Maguro가 실제로 하는 일

### 2-1. 즐겨찾기 트리

| 항목 | 위치와 이름 | 내용 |
| --- | --- | --- |
| 데이터 모델 | `src/session/favtree.rs` `FavNode` | `name`, `path`, `file`, `open`(그룹 펼침), `children: Vec<FavNode>`, `server: Option<ServerLink>`, `item: Option<FavItem>`. 그룹은 `path`가 비어 있고 명령/URL/RDP가 아닌 노드(`is_group`). |
| 항목 종류 | `src/session/favitem.rs` `ItemKind` | `Folder`, `File`, `Special`, `Command`, `Url`, `Rdp`. `navigable()`은 명령·URL·RDP가 아니면 참, `launches()`는 폴더·파일 외 전부. |
| 항목 부가 필드 | 같은 파일 `FavItem` | `color`(0xRRGGBB), `icon{path,index}`, `memo`(≤2000자), 명령용 `args`/`workdir`/`admin`, RDP용 `user`/`screen`/`rdp_extra`/`cred_secs`/`has_password`. 비밀번호는 파일에 없고 Windows 자격 증명 관리자(`Maguro:rdp:<host>`)에 둡니다. |
| 서버 | `favtree.rs` `ServerLink` | kind(smb/webdav/sftp/ftp), host, port, remote, user, tls. 비밀번호 없음. |
| 저장 | `src/settings/store.rs`, 키 `favorites_tree` | `maguro.json`(`%APPDATA%\Maguro`, `portable.txt`가 있으면 exe 옆)에 JSON 배열. `node_value` / `node_from_value`가 읽고 씁니다. 옛 평면 `favs` 목록은 루트에 넣어 읽습니다(`tree_from_flat`). 모르는 키는 유지(`extra`). 일반 폴더/파일은 옛 형식 그대로(`name`,`path`,`file`) 저장해서 `is_plain()`이면 새 키를 쓰지 않습니다. 그룹 `open:false`만 기록합니다. |
| 평면 목록 | `flat_favs`, `fav_folders` | 잎만 깊이 우선으로 뽑은 목록. 별(★) 토글과 옛 `fav=` 줄이 이것을 씁니다. |
| 기본 시드 | `src/session/favseed.rs` `default_favorite_group` | 첫 실행에 그룹 `既定`(영어면 Default) 하나를 만듭니다: PC, 바탕 화면, 드라이브(`GetDriveTypeW`로 종류 표시), 휴지통. 스크린샷의 `既定`이 이것입니다. `restore_default_favorites`로 복원. |
| Quick Access 읽기 | `src/shell/pins.rs` | `shell:::{679f85cb-0220-4080-b29b-5540cc05aab6}`를 `IShellItem`으로 열고 `BHID_EnumItems`로 열거, `System.Home.IsPinned`로 핀만 거릅니다. 백그라운드 스레드 `explorer-pins`, 최소 간격 `PIN_WAIT` 2초, `WM_PINS`로 UI에 알립니다. 폴더(`pinned_folders`)와 파일(`pinned_files`, Windows 11 홈의 즐겨찾기 파일)로 나눕니다(`split_pins`). 트리에 저장하지 않습니다. 핀 해제/핀 고정은 셸 동사(`unpinfromhome`, `removefromfavorites`)로 하고, 해제가 안 먹는 경우를 `removal_persisted`로 검증합니다. |
| 화면 | `src/ui/favpanel.rs` `paint_side`, `side_proc_inner` | 행 = 평면 `Vec<FavRow>`(`id: Vec<usize>` 경로, `depth`, `group`, `open`, `kind: RowKind`). `compose_side` = 핀 헤더+핀 → (파일 헤더+파일) → 트리. 행 높이는 폴더 트리 컨트롤의 항목 높이를 따라갑니다(`fav_row_height`). 들여쓰기 14 DIP/단계, 깊이 최대 8. 그룹 행에는 은은한 강조색 바탕(`group_tint`, `group_wash_brush`)과 굵은 글씨, 셰브런(E70D/E76C). 소프트 선택이 아니라 hover 바탕. |
| 접기 | `toggle_row`, `toggle_open` | 핀 그룹은 `pins_open`, 파일 그룹은 `files_open`(설정 `settings/store.rs`, 기본 열림이라 열림이면 키를 안 씀). 사용자 그룹은 노드의 `open`. |
| 그룹 동작 | `add_group`, `rename_at`, `delete_at`, `set_open`, `expand_all`, `collapse_all`, `nudge_node`, `apply_drop` | 새 그룹은 이름 "그룹"으로 만들고 바로 인라인 이름 바꾸기(`new_group` → `begin_side_rename`). 삭제는 하위 포함. Alt+↑/↓ = 형제 사이 한 칸 이동(`fav_step`), 맨 앞/뒤에서는 그룹 밖으로 나갑니다. |
| 끌어놓기(안) | `drop_zone`, `apply_drop`, `DropLine`, `side_act` | 행의 위 1/4=앞, 아래 1/4=뒤, 가운데=그룹 안(잎에는 가운데가 없고 절반으로 나뉨). 자기 자신/자기 하위로는 불가. 핀 행에서 트리 행으로 끌면 **복사**(`SideAct::Copy`), 트리 폴더를 핀 그룹으로 끌면 탐색기에 **핀 고정**(`SideAct::Pin`/`PinFile`). 4 DIP 넘게 움직여야 끌기 시작(`FAV_DRAG_SLOP`). |
| 끌어놓기(밖) | `SideDrop`(`IDropTarget`), `insert_dropped`, `fresh_drops` | 창 칸의 폴더/파일, 탐색기 파일을 패널에 놓으면 그 위치에 추가. 이미 있는 경로는 건너뜀(`tree_has_path`). `FAV_LINK` 효과. |
| 맥락 메뉴 | `favpanel.rs` `side_menu` | 빈 곳: 새 그룹, 항목 추가, (원격이 켜져 있으면) 서버 연결 추가. 행: 이름 바꾸기, 삭제, 열기, 폴더에서 보기(파일), 항목 편집(서버 외 잎), 서버 편집. 핀 행은 "탐색기에서 핀 해제"(+열기, 파일은 위치 보기). 그룹/핀 헤더 자체는 메뉴가 없습니다. |
| 추가 진입점 | `shell/fav.rs` `add_item`, `toggle_fav`, `ID_CTX_FAV`; `ui/itemdlg.rs`; `ui/favpop.rs` | ① 도구 모음/주소 줄의 별(★) 토글 ② 폴더·파일 우클릭 "즐겨찾기에 추가"(셸 메뉴에 끼움, 지금 있으면 "제거") ③ 패널에 끌어 놓기 ④ 패널 메뉴 "항목 추가"(종류·이름·아이콘을 고르는 대화상자 `itemdlg`) ⑤ 설정 페이지 표 ⑥ 별 옆 팝업/Ctrl+B 목록(`favpop`, 검색 `favlist`, 도구 6개: 추가·그룹·위·아래·이름·삭제). |
| 기타 | `favmiss.rs`, `favlist.rs` | 없어진 경로는 흐리게(`fav_name_ink`)+"폴더를 찾을 수 없음"에서 삭제/위치 변경. 검색은 접힌 그룹의 자식까지 찾고 상위를 유지. |

**"Blank"가 무엇인가:** 코드에 "Blank"라는 항목 종류나 내장 항목은 없습니다(영어 언어 파일에 `blank =` 가 빈 문자열로 있을 뿐이고 즐겨찾기와 무관합니다). 가능성은 ① Jun이 만든 사용자 항목/그룹의 이름이 Blank ② 이름이 `blank`인 폴더·파일 항목입니다. Jun에게 확인이 필요합니다(아래 질문 1).

### 2-2. 세로 탭 열

| 항목 | 위치와 이름 | 내용 |
| --- | --- | --- |
| 켜기 | `Session.vertical_tabs`, 키 `vertical_tabs` | 설정 > 외관, 톱니 메뉴 > 보기 > 세로 탭(`ID_VTABS`, `settings::toggle_vertical_tabs`). 기본 꺼짐. 켜면 탭이 `[즐겨찾기 패널 | 탭 열 | 격자]` 순서로 가고 도구 모음은 맨 위 줄에 남습니다. |
| 위치 계산 | `ui/layout.rs` `vtab_left`, `tab_strip_rect`, `grid_left`, `vtab_and_side`, `vtab_room_px` | 탭 열 왼쪽 = 패널 너비 + 틈(패널이 닫혔으면 0). 격자 왼쪽 = 탭 열 + 틈. 창이 좁으면 패널이 양보합니다. |
| 너비 | `session/model.rs` `VTAB_W=180`, `VTAB_MIN_DIP=100`, `VTAB_MAX_DIP=600`; `ui/tabs.rs` `vtab_pref_px`, `vtab_max_dip` | 저장은 `vertical_tabs_width`(DIP). 상한은 600과 창 너비 절반 중 작은 값. 격자가 못 버티면(`vtab_room_px`) 100 DIP 미만까지 줄 수 있음. |
| 크기 조절 | `app/wnd.rs`(`Hit::VTab`), `pane/view.rs` `place_vtab_live`, `commit_vtab_drag`, `ui/tabs.rs` `VtabLive`, `vtab_drag_dip`, `vtab_grip_span` | 열의 오른쪽 가장자리 6 DIP(`VTAB_EDGE_DIP`)가 손잡이. **끄는 동안 실시간** 이동(다른 분할선은 안내선만). Esc로 취소(`commit_vtab_drag`), 더블클릭하면 180으로 복귀. |
| 행 | `ui/tabs.rs` `vtab_lay` | 행 높이 26 DIP, 행 사이 2 DIP, 위·아래 안쪽 여백 4 DIP, 좌우 `1px 헤어라인 + 4 DIP`. 탭이 다 들어가면 위에서부터 쌓고 **+** 단추가 마지막 탭 바로 아래. 안 들어가면 +와 ▾(전체 목록)가 아래에 고정되고 나머지는 스크롤(`scroll`, `scroll_to_show`). |
| 탭 모델 | `session/model.rs` `Tab` | `name`(비면 활성 칸 폴더 이름, 숫자만 있으면 옛 이름으로 보고 폴더 이름), `locked`, `color: Option<u32>`, 격자(`heights`/`colr`/`rowr`), `paths` 등. |
| 색 | `ui/tabs.rs` `TAB_COLORS`(8색: 빨강 E15A4A, 주황 E8943A, 노랑 C49212, 초록 3EAE6E, 청록 2A9D9A, 파랑 3D7EE0, 보라 8A5CD0, 분홍 D45A8C), `tab_face`, `tab_color_stripe_rect`, `tab_color_label_nudge` | 색 있는 탭은 배경이 테마 바탕에 색을 18% 섞은 값, 선택되면 카드색에 18%. 선택된 탭은 가로 모드에서는 위 막대, 세로 모드에서는 **왼쪽 4 DIP 막대**(색이 없으면 강조색 = 스크린샷의 파란 막대). 색 있는 세로 탭은 제목을 5 DIP 더 안으로. |
| 잠금 | 같은 파일 `ICON_LOCK`(E72E), `close_ink`, `close_glyph`, `middle_closes`, `close_all_indexes`, `close_other_indexes` | 잠긴 탭은 × 대신 자물쇠 글리프, 가운데 클릭으로 안 닫히고 "다른 탭 닫기/모두 닫기"에서 빠집니다. 위치는 그대로(고정 탭처럼 위로 모이지 않음). |
| 닫기/추가 | `close_tab`, `new_tab`, `reopen_closed_at`(최근 닫은 `CLOSED_KEEP=10`) | 행 오른쪽 16 DIP 슬롯에 ×(오른쪽 여백 4 DIP). 가운데 클릭 닫기. |
| 드래그 | `vtab_drag_index`, `Hit`/탭 드래그(`wnd.rs`), `reorder_tab` | 행 사이로 끌어 순서 변경, 목록 밖으로 끌면 새 창(`move_tab_to_new`). |
| 메뉴 | `tab_menu` | 이름 바꾸기, 잠금/해제, 복제, 새 창으로 이동, 탭 목록, 모두 닫기, 다른 탭 닫기, 세션으로 저장, 탭 색(없음+8색 체크). |
| 탭 목록 | `src/tablist.rs` | 모든 탭과 그 안의 칸 폴더를 한눈에 보는 별도 목록(검색 포함). 이번 설계 범위 밖. |
| 툴팁 | `path_tooltip`, `lock_tooltip`, `tab_hover_text` | 제목이 잘리면 첫 줄이 제목, 아래에 칸별 전체 경로. |

### 2-3. 왼쪽 패널 자체

- 설정 `fav_panel`/`tree_panel`(즐겨찾기 절반과 폴더 트리 절반을 각각 표시), `side_split`(폴더 트리가 차지하는 비율), `side_order`(위/아래 순서). 둘 다 끄면 패널이 사라집니다. 구분선은 드래그, 더블클릭이면 0.5.
- 이 패널에서 위쪽 절반이 즐겨찾기(핀 + 트리), 아래쪽 절반이 폴더 트리입니다.

## 3. Tetra의 현재 구조 (PR #10 기준)

| 영역 | 위치 | 내용 |
| --- | --- | --- |
| 사이드바 루트 | `crates/app/src/workspace/sidebar.rs` `Sidebar`, `render_full_sidebar` | 한 열(`w(theme::sidebar_width())`)에 브랜드 행(뒤로/앞으로/새로고침/펜) → Home 행 → `render_places_and_tabs` → 푸터(설정). 접으면 52px 아이콘 열(`rail.rs` `render_rail`, `theme::rail_w`). |
| 구역 순서 | `layout.rs`의 `Item::{Home,Favorites,ThisPc,Network,Tabs}`, 설정 `sidebar_order`, `hidden_sections`, `collapsed_sections`; `workspace/sidebar/layout.rs` `SectionRuns::of`, `place_rows` | 구역 순서를 레이아웃 편집기(`edit_layout.rs`)와 Shift+Alt+방향키로 바꿀 수 있고 **탭도 하나의 구역(`Item::Tabs`)** 입니다. 탭이 중간에 끼면 그 위/아래로 두 개의 스크롤 목록으로 갈라집니다. |
| 즐겨찾기 | `sidebar/favorites.rs` `render_pins`, `pin_list_row`; `sidebar/tiles.rs` `render_tile_grid`, `tile_layout`, `TILE_*` | 맨 위가 **타일 격자**(큰 아이콘, 한 줄 `per_row`개, 최대 `FAVORITES_MAX=12`). 넘치면 그 아래 "고정" 목록(`pinned`), 그 끝에 휴지통 행(`recycle_pinned`). 아래에 Shelf 행. 끌어 순서 바꾸기 `tabdrag.rs` `FavoriteDrag`, 폴더 끌어 넣기 `pindrop.rs`, `pin_drag.rs`. |
| 즐겨찾기 저장 | `crates/app/src/settings.rs` `Settings` | `favorites: Option<Vec<PathBuf>>`(타일; `None`이면 바탕 화면·다운로드·문서·사진·음악·비디오 기본값, `tiles()`), `pinned: Vec<PathBuf>`(목록), `recycle_pinned: bool`, `favorite_names`(`place_names::Names`, 경로→이름), `quick_access_seen`. 파일은 `%APPDATA%\Tetra\settings.json`, `SETTINGS_VERSION = 2`, `MIGRATIONS` 배열로 이전. 그룹·파일·종류 개념 **없음**(폴더 경로만). |
| Windows 핀 | `crates/platform/src/windows/quick_access.rs` `read_pins`, `crates/app/src/quick_access.rs` `sync`, `refresh` | `System.Home.IsPinned`로 폴더 핀만 읽음(파일 핀·Home 즐겨찾기 파일은 안 읽음). 한 방향: 새 핀이면 즐겨찾기에 **한 번 추가**하고 `quick_access_seen`에 기억. 탐색기에서 핀을 풀어도 Tetra는 안 지우고, Tetra에서 지운 것은 다시 안 넣음. 화면에는 "핀 그룹"이 따로 없음. |
| 세로 탭 | `sidebar/layout.rs`(`tabs_heading`, `render_places_split`, `TABS_GIVE_WAY`, `tab_list_min_height`), `sidebar/tabs.rs`(`render_tab`, `tab_layout_button`), `workspace/tabs.rs`, `workspace/tabstrip.rs`(위쪽 띠), `workspace/title_bar.rs`(제목줄 탭) | 즐겨찾기/This PC/Network와 **같은 열 아래쪽**에 `Tabs` 머리글 + 목록. 위 구역과 `sidebar_split`(구분선 드래그로 정하는 위쪽 높이) 로 나눔. 탭 3개만 보장하고 나머지는 스크롤. 한 열이라 폭 넓힘 ≠ 탭만 넓힘. |
| 탭 설정 | `Settings.tab_layout: TabLayout::{Vertical(기본), Horizontal}`, `tab_strip_place: TabStripPlace::{OwnRow, TitleBar}`, `sidebar_collapsed`, `sidebar_peek`, `sidebar_width`(0=기본 248, 180~420), `sidebar_split` | 가로 탭이면 `Item::Tabs`는 사이드바에서 빠지고 위 띠 또는 제목줄에 그려짐(`Workspace::horizontal_tabs`, `tabs_in_title`). |
| 탭 모델 | `workspace.rs` `Tab`(PR #10 이후) | `id`, `panes: Vec<Pane>`, `active_pane`, `grid: grid::Grid`, `pinned`, `name: Option<String>`, `synced`, `compare`. **색 없음, 잠금 없음.** `pinned`는 목록 맨 위 접두에 모이고 좁게 그려지며, 가운데 클릭·"다른 탭 닫기"에서 제외(Maguro 잠금과 비슷하지만 위치가 다름). `TabRow`(`sidebar.rs`)가 `title`, `panes`(②③④는 `full_title`), `pinned`, `tip`, `drop_folder`를 갖습니다. |
| 폭의 전역 사용 | `ui/src/theme.rs` `sidebar_width()` | 호출 15곳: `explorer/view.rs:227`, `explorer/layout.rs:454,719,765`, `workspace/render.rs:275,369,431`, `workspace/panes.rs:257,584,601`, `workspace/whats_new_page.rs:900` 등. 칸 폭, 창 최소 크기, 드래그 계산이 모두 이 값을 뺍니다. |
| 가드 테스트 | `crates/app/src/tests/source_checks.rs` | `ui_code_uses_theme_tokens`(색·치수는 `theme` 토큰만), `ui_text_comes_from_locales`(문자열은 `locales/*.yml`), `controls_come_from_the_components`, `every_file_drop_asks_the_drop_policy`(파일 놓기는 `drop_policy`를 반드시 거침), `shared_state_is_listed`, `window_refreshes_are_listed`. 새 UI와 끌어놓기는 이 규칙에 맞춰야 CI를 통과합니다. |

## 4. 제안 설계

### 4-1. 목표 레이아웃

```
┌ 즐겨찾기 열 ──────────┬ 탭 열 ───────┬ 칸(들) ─────────────
│ 브랜드 행 / ← → ⟳ ✎    │ ▌ 다운로드    │ ① 주소줄 …
│ Home                  │   Work ②      │
│ ▾ 탐색기 고정(핀)       │ 🔒 서버       │
│   바탕 화면 (24)       │   +           │
│   다운로드             │               │
│ ▾ 즐겨찾기(그룹)        │               │
│   ▸ Claude            │               │
│   …                   │               │
│ ▸ 이 PC / 네트워크      │               │
│ 설정                  │               │
└──────────────────────┴───────────────┴──────────────────
```

- 사이드바 영역 = `[즐겨찾기 열][탭 열]`. 탭 열은 `tab_layout == Vertical`일 때만 있습니다. 가로 탭이면 영역은 한 열이고, 지금의 위 띠/제목줄 탭이 그대로 동작합니다.
- 열 사이는 `s_8` 틈(기존 판 사이 틈 `paper_gap` 사용), 안쪽 여백 `s_8`, 행 사이 `s_4`, 그룹 사이 `s_16`. **스페이싱은 4/8/16만** 씁니다. 기존 코드의 `s_2`, `s_12`는 새 코드에서 쓰지 않습니다.
- 행 높이(트리): 24px 고정(`h_ctl_xs`와 같은 24). 새 토큰 `h_row_tree`를 `theme.rs`에 추가해 밀도 설정과 무관하게 컴팩트로 유지. 들여쓰기 한 단계 16, 아이콘 16(`theme::icon()`), 아이콘-글자 간격 8. 그룹 머리글 행도 24, 바탕은 `signal_wash` 계열(스크린샷의 연한 파란색), 셰브런 16.
- 탭 열 행: 28(기존 `h_row_tight`)을 쓰되 위 규칙대로 안쪽 여백 4/8. 색 막대 4px. 닫기·자물쇠 슬롯 16(토큰 `icon`).
- 너비: 즐겨찾기 열은 기존 `sidebar_width`(기본 248, 180~420) 그대로. 탭 열은 새 설정 `tab_column_width`(기본 **160**, 8의 배수, 최소 96, 최대 320). 합계가 창의 절반을 넘지 않게 제한(Maguro `vtab_max_dip`와 같은 규칙).
- 리사이즈: 즐겨찾기 열의 오른쪽 가장자리(`render_sidebar_edge`)는 그대로. 탭 열 오른쪽 가장자리에 같은 `Splitter`를 하나 더(더블클릭 = 기본값). Maguro처럼 **끄는 동안 실시간**.
- 폭 전역: `theme::sidebar_width()`가 `fav_col + tab_col`을 돌려주도록 하고(`theme::set_tab_column(base)` 추가), 15개 호출처는 그대로 둡니다. 접힌 상태(52px 아이콘 열)는 PR A에서는 **탭 열도 같이 접음**(= 지금의 rail 동작 유지: 탭이 rail에도 있음)을 기본으로 하고, 더 나은 안은 질문 7에 둡니다.

### 4-2. 통합 즐겨찾기 데이터 모델

```rust
// crates/app/src/favorites_tree.rs (새 파일, 순수 로직, UI 없음)
pub(crate) struct FavNode {
    pub id: u64,                 // 안정 ID (이름 바꾸기·접기 상태·드래그가 인덱스 경로에 안 흔들리게)
    pub kind: FavKind,           // Group { open: bool, children: Vec<FavNode> } | Folder | File | Special | (후속) Command | Url | Rdp
    pub path: String,            // Group이면 비어 있음. Special은 `::{CLSID}` / `shell:` 이름
    pub name: String,            // 사용자 지정 이름. 비면 기본 이름
    pub color: Option<u32>,      // 후속
}
```

- Maguro는 `id: Vec<usize>`(위치 경로)로 노드를 가리킵니다. 그래서 트리가 바뀌면 `NodeKey`/`locate`로 다시 찾아야 합니다. Tetra는 GPUI 안에서 행 상태(이름 바꾸기, 끌기, 애니메이션 `Reorder<u64>`)를 안정 ID로 이미 다루므로 **u64 ID**를 권합니다. 저장에는 쓰지 않고 읽을 때 부여합니다.
- 저장: `settings.json`에 새 키 `favorites_tree: Option<Vec<FavNodeJson>>`. JSON 모양은 Maguro와 같은 키(`name`,`path`,`file`,`open`,`children`,`kind`)를 쓰면 나중에 Maguro 파일을 가져오기 쉽습니다. 모르는 `kind`는 **지우지 말고 `extra`로 보존**(Tetra 설정은 알 수 없는 키를 유지하는 규칙).
- 평면 표시 이름: 기존 `favorite_names`는 새 모델의 `name`으로 흡수합니다.

**마이그레이션(`MIGRATIONS` 배열에 `migrate_to_3` 추가, `SETTINGS_VERSION = 3`):**

1. `favorites_tree`가 이미 있으면 아무것도 안 합니다.
2. 없으면 루트 목록을 이 순서로 만듭니다: `tiles()`(사용자가 정한 `favorites`, 없으면 기본 6개 폴더) → `pinned`(목록) → `recycle_pinned`이면 특수 항목(휴지통). 그룹 없이 평면. 이름은 `favorite_names`에서 옮김.
3. 옛 키(`favorites`, `pinned`, `recycle_pinned`, `favorite_names`)는 **지우지 않고 한 버전 동안 그대로 둡니다**(다운그레이드/롤백 대비, Tetra의 "키를 바꾸면 이 포크의 이후 버전만 깨진다"는 원칙). 새 코드는 읽지 않고 쓰지도 않습니다. 정리는 다음 버전에서.
4. `quick_access_seen`: 새 모델에서는 Windows 핀을 가져오지 않으므로(아래) 의미를 잃습니다. 마이그레이션 시 이미 가져와 합쳐진 핀은 그대로 사용자 항목으로 남아 **핀 그룹과 중복**될 수 있습니다. 중복 처리는 질문 4.
5. 단위 테스트: ① 옛 파일 → 평면 트리 ② 새 파일 왕복(저장·읽기) ③ 모르는 `kind` 보존 ④ 옛 키 그대로 남음.

**Windows 핀:** 읽기 전용 **가상 그룹**으로 바꿉니다. `platform/src/windows/quick_access.rs`의 `read_pins`를 이름·파일 여부까지 돌려주도록 확장(폴더 + 홈 즐겨찾기 파일 둘 다)하고, `quick_access::refresh`는 "합치기(`sync`)"가 아니라 "스냅샷 갱신"으로 바꿉니다. 화면은 트리 위에 머리글 "탐색기 고정"과 컴팩트 행. 접기는 새 설정 `quick_access_collapsed`(기존 `collapsed_sections`에 `SidebarSection::QuickAccess` 추가가 자연스럽고 알 수 없는 이름을 건너뛰는 `known_sections`가 이미 있어 안전). 핀 행의 우클릭: 열기, 새 탭에서 열기, "내 즐겨찾기에 복사"(사용자 트리로 복사, 핀은 유지). "탐색기에서 핀 해제"는 PR B에서는 넣지 않고(Maguro는 셋 동사 호출과 검증 로직이 길다: `shell_home_verb`, `removal_persisted`) 이후로 미룹니다. **Tetra는 한 방향(읽기만)이라는 원칙을 그대로 유지**합니다.

**항목 종류 단계:**

| 종류 | 열기 동작 | 단계 |
| --- | --- | --- |
| 폴더 | 활성 칸에서 이동(새 탭 열기는 기존 `OpenInNewTab` 동작을 따름) | PR C (지금 있는 기능) |
| 그룹 | 접기/펼치기 | PR C |
| 파일 | 연결 프로그램으로 열기(더블 클릭 규칙은 기존 `OpenFile`), 우클릭 "폴더에서 보기" | PR D |
| 특수 폴더 | `::{CLSID}`/`shell:` (PC, 휴지통 `::{645FF040-5081-101B-9F08-00AA002F954E}`, 제어판, 네트워크, 다운로드, 문서…). Tetra는 휴지통 페이지와 Home 페이지가 따로 있어 **PC·휴지통은 Tetra의 자체 페이지로 연결**(셸 이름을 그대로 열면 안 됨), 제어판은 탐색기로 위임(Maguro `control_panel_path`와 같은 이유: 임베드 뷰가 열거 못 함) | PR D |
| 명령 / URL / RDP | 프로그램 실행 / 기본 브라우저 / mstsc | 후속, Jun이 원할 때 (비밀번호는 자격 증명 관리자, 파일에는 `has_password`만 — Tetra에 이미 SFTP/WebDAV 자격 증명 저장 코드가 있어 재사용 검토) |
| 서버(SMB/WebDAV/SFTP/FTP) | Tetra는 이미 `remote_places`(네트워크 구역) 가 있음 | **이식하지 않음.** 즐겨찾기에서 네트워크 구역 항목으로 연결하는 정도만, 후속 |

**추가 진입점(Tetra에서):** 이미 있는 "즐겨찾기에 추가"(`SidebarAction::TogglePin`)와 폴더 끌어 넣기(`pindrop.rs`)가 새 트리에 넣도록 연결 → 루트 끝(또는 끌어 놓은 위치). 새로 필요한 것: 사이드바 빈 곳 메뉴에 "새 그룹", 그룹 행 메뉴에 "이름 바꾸기·삭제·하위에 추가". 파일 추가는 파일 우클릭 메뉴(`file_menu`)에 "즐겨찾기에 추가"(PR D). 항목 편집 대화상자(종류·이름·아이콘)는 종류가 늘어나는 후속에서.

**그룹 동작(PR C):** 새 그룹(이름 입력 상태로 바로 시작), 이름 바꾸기(기존 `favorite_rename`/`TextInput` 재사용), 접기/펼치기(상태 저장), 삭제(자식 포함 — **되돌리기 토스트**를 붙임; 기존 "사이드바 밖으로 끌면 제거 + 토스트" 흐름 재사용), 순서 바꾸기(끌어서: 앞/뒤/그룹 안 3구역은 Maguro `drop_zone`을 그대로 따름, 키보드는 Shift+Alt+↑/↓ — Tetra의 구역 이동 키와 같아 일관됨, 자기 하위로는 불가).

### 4-3. 탭 열이 4칸 격자·가로 탭과 공존하는 법

- **탭 하나 = 격자 하나**는 그대로입니다. 탭 열 행은 `TabRow`를 씁니다: 활성 칸의 폴더 이름 + ②③④(`full_title`, PR #10에서 이미 구현). 4칸이어도 행 높이는 한 줄. 호버 툴팁은 칸별 전체 경로(`TabRow::tip`).
- 탭에 칸을 끌어 놓는 동작(PR #10의 배지 끌기, `pane_drag.rs`)은 창 안 칸 사이 동작이라 탭 열과 충돌하지 않습니다. 탭 열 행 위에 폴더를 놓으면 지금처럼 그 탭의 `drop_folder`로 갑니다(`TabRow::drop_folder`; 파일 놓기이므로 `drop_policy`를 거침).
- `TabLayout::Horizontal`(위 띠)과 `TabStripPlace::TitleBar`는 **변경 없음.** 이 경우 탭 열은 그려지지 않고, `Item::Tabs`는 이미 사이드바 구역에서 빠집니다. 전환 버튼(`tab_layout_button`)도 유지합니다.
- 레이아웃 편집기의 `Item::Tabs`(구역으로서의 탭): 탭이 별도 열이 되면 "구역 순서" 개념과 맞지 않습니다. 제안: 세로 모드에서 `Item::Tabs`를 구역 목록에서 제외하고, 레이아웃 편집기에서는 "탭 열"을 사이드바 영역의 **왼쪽/오른쪽 열 순서**(탭 열이 즐겨찾기 열의 왼쪽/오른쪽) 한 가지 선택지로만 남기거나 아예 고정합니다. 저장된 `sidebar_order`의 `tabs` 키는 읽고 무시(보존)합니다. 결정은 질문 6.
- `sidebar_split`: 탭이 별도 열이 되면 의미가 없어집니다. 키는 지우지 않고 읽기만 하고 무시.
- 탭 색/잠금: 아래 5절에서 따로.

### 4-4. 설정 변경

| 키 | 변화 |
| --- | --- |
| `tab_layout` | 그대로. 기본값 `Vertical`이 이제 "별도 탭 열"을 뜻함 |
| `tab_column_width` (새, f32, 0=기본 160) | 탭 열 너비, 100% 배율 기준. 96~320 |
| `favorites_tree` (새) | 통합 트리 |
| `collapsed_sections` | `quick_access` 값 추가(구 버전은 모르는 이름을 건너뜀) |
| `favorites`, `pinned`, `recycle_pinned`, `favorite_names`, `quick_access_seen` | 한 버전 보존, 새 코드는 사용 안 함 |
| `sidebar_split` | 읽기만, 무시 |
| `sidebar_order` | `tabs` 키 읽고 무시(보존) |
| 설정 화면 | `workspace/settings_panel/registry.rs`에 "탭 열 너비 초기화" 정도. 새 토글 없음 |

## 5. 복사하는 MIT 코드와 고지

UI는 GPUI가 아니라 복사할 수 없습니다. 복사(이식) 후보는 아래 **순수 로직** 한정입니다. 이식해도 그대로 붙이지 않고 `PathBuf`/`u64 id`/serde 구조체에 맞게 다시 씁니다.

| Maguro 파일 | 가져오는 부분 | Tetra 쪽 |
| --- | --- | --- |
| `src/session/favtree.rs` | `apply_drop`, `drop_zone`, `nudge_node`, `add_group`, `rename_at`, `delete_at`, `toggle_open`, `expand_all`/`collapse_all`, `visible_rows`/`collect_rows`, `tree_to_values`/`tree_from_values` 구조, `tidy_path`, `path_clash` | `crates/app/src/favorites_tree.rs` |
| `src/session/favitem.rs` | `ItemKind`/`parse`/`navigable`/`launches`, `shell_places`(CLSID 목록), `control_panel_path`, `shell_parsing_name`, `fav_shown_name` | PR D 이후 같은 모듈 |
| `src/session/favseed.rs` | 기본 그룹 시드 아이디어(드라이브 종류, 휴지통) | 마이그레이션이 아닌 "빈 트리" 첫 실행 시드가 필요할 때만 |
| `src/session/favtree.rs` 테스트들 | 동작 사양(경계 사례) | 동등한 Tetra 테스트로 다시 씀 |

- **MIT 고지:** MIT는 사본 또는 상당 부분에 저작권 고지와 허가문을 남기도록 요구합니다. 복사하는 파일의 머리 주석에 `Derived from Samek86/grids (Maguro), MIT License, Copyright (c) 2026 efww` + 원본 파일 경로와 커밋(`c4279ab`)을 적고, `THIRD_PARTY_NOTICES.md`에 "Panegrid/Maguro (MIT)" 항목을 추가합니다(전문은 `THIRD_PARTY_LICENSES.md`). Maguro LICENSE의 저작권자는 `efww`이고, 포크 저작권 표기(Samek86)가 필요한지는 plan.md의 기존 표기를 따릅니다. 저장소 전체는 AGPL-3.0 유지, Tetra 저작권 고지·LICENSE·`THIRD_PARTY_*`는 건드리지 않습니다.
- **반대 방향 금지:** Tetra의 AGPL 코드를 Panegrid에 복사하지 않습니다. 이번 설계에서도 Maguro 저장소는 읽기만 했습니다.
- 복사 없이 **아이디어만** 쓰는 것(색 8개 값, 4 DIP 막대, 18% 섞기, 덩어리 구분)은 저작권 대상이 아니지만, 색 상수 8개는 Tetra 쪽 팔레트로 새로 정하는 것을 권합니다(`ui_code_uses_theme_tokens` 가드도 토큰만 허용).

## 6. PR 분할과 순서

| PR | 내용 | 크기 | 의존 |
| --- | --- | --- | --- |
| **A. 2열 사이드바 + 세로 탭 열** | `Sidebar`를 `[즐겨찾기 열][탭 열]`로 나눔. 탭 열 컴포넌트 `workspace/sidebar/tab_column.rs`(기존 `render_tab`, `tabs_heading`의 단추, 스크롤, 끌기 이동 재사용). `theme::sidebar_width()` 합산, 탭 열 가장자리 스플리터, `tab_column_width` 저장, `Item::Tabs` 정리, `sidebar_split` 무시. 가로 탭 모드 변경 없음. 기존 즐겨찾기 UI는 손대지 않음. | 중 (UI 위주, 데이터 변경 없음, 되돌리기 쉬움) | PR #10 병합 후(탭 이름 ②③④와 `TabRow`) |
| **B. Quick Access 컴팩트 가상 그룹** | 타일 격자 제거 → 24px 행. 핀 읽기를 스냅샷으로. 접기. 핀 행 메뉴(열기/새 탭/내 즐겨찾기에 복사). 이전에 합쳐진 핀 중복 처리. | 중 | A 불필요하지만 A 뒤가 화면 확인이 쉬움 |
| **C. 통합 트리: 그룹** | `favorites_tree` 모델·저장·`migrate_to_3`, 그룹 생성/이름/접기/삭제(되돌리기)/순서, 기존 즐겨찾기와 핀 끌기·추가 진입점 연결, 타일 제거 완료 | 큼 (데이터 마이그레이션 포함, 단계 내 테스트 가장 많음) | B |
| **D. 항목 종류: 파일·특수 폴더** | `FavKind::File/Special`, 파일 우클릭 추가, 휴지통·PC·제어판 처리 | 소~중 | C |
| 후속 | 명령/URL/RDP, 항목 편집 대화상자, 탭 색·잠금(아래), 탐색기 핀 해제 | 필요 시 | |

**순서의 이유:** A는 데이터를 안 건드려 위험이 가장 낮고 Jun의 불만(공간·탭 위치)을 바로 풀어 줍니다. B와 C를 나누는 것은 B가 화면(공간 절약)이 목적이고 C가 저장 형식 변경이라 따로 검증해야 하기 때문입니다. 원하면 B+C를 하나로 합칠 수 있지만 마이그레이션이 같은 PR에 들어가면 리뷰와 롤백이 어려워집니다. 각 PR은 "한 번에 한 화면" 규칙에 맞춰 스크린샷을 Jun에게 보여 주고, 표시된 곳만 고칩니다.

### 탭 색·잠금 (Maguro와 다른 점)

Tetra의 `Tab`에는 색도 잠금도 없습니다. 스크린샷의 색 탭과 자물쇠를 맞추려면 `Tab`에 `color: Option<u32>`(+ 세션 저장 `SessionTab`)을 더하고 메뉴 항목을 추가해야 하며, "잠금"은 Tetra의 `pinned`(고정)와 겹칩니다. 두 개념을 합칠지(고정 = 잠금, 위로 모이지 않게 변경) 따로 둘지는 Jun의 결정이 필요합니다(질문 5). **PR A에는 넣지 않고** 열이 자리 잡은 뒤 별도 PR로 합니다.

## 7. Jun에게 물을 것

1. 스크린샷의 **"Blank"** 항목은 무엇인가요? (코드에는 "Blank"라는 종류가 없습니다. 이름이 Blank인 폴더/그룹/항목인지, 빈 이름의 항목인지, 다른 것인지.)
2. 탐색기 핀 그룹은 **읽기 전용**으로 충분한가요? Maguro에는 핀 해제(셸 동사)와 트리 항목을 핀 그룹으로 끌어 탐색기에 핀 고정하는 기능이 있지만 구현이 복잡합니다. Tetra는 지금 "읽기만, 탐색기를 바꾸지 않는다"가 원칙입니다.
3. 즐겨찾기 열의 **폴더 트리(이 PC, 네트워크)** 는 즐겨찾기 아래에 한 스크롤로 이어 두면 되나요, 아니면 Maguro처럼 위/아래 두 칸(분할선 드래그)으로 나눌까요? (이 설계는 지금처럼 한 스크롤을 기본으로 했습니다.)
4. 지금 Tetra의 큰 아이콘(타일) 중 사용자가 직접 추가한 것과, 예전에 탐색기에서 **자동으로 가져온 핀**을 구분할 필요가 있나요? 구분 없이 전부 사용자 즐겨찾기로 옮기면 탐색기 핀 그룹과 중복됩니다. 중복은 핀 그룹 쪽에서 숨길지 둘 다 보일지 정해 주세요.
5. **탭 색과 잠금**을 넣을까요? 넣는다면 잠금 = 지금의 "고정(위로 모임)"과 합칠지, 따로 둘지(Maguro는 위치 그대로 두고 닫기만 막음)?
6. 레이아웃 편집기에서 **탭 열을 즐겨찾기 열의 왼쪽/오른쪽**으로 바꿀 수 있게 할까요, 항상 즐겨찾기 열 오른쪽(스크린샷 그대로)으로 고정할까요?
7. 사이드바를 접었을 때(52px 아이콘 열) 탭 열은 어떻게 할까요? 지금은 탭이 아이콘 열 안에 있습니다. (안1: 아이콘 열 안에 탭 유지, 안2: 접으면 탭 열만 남기고 즐겨찾기 열을 접음)
8. 즐겨찾기에 **어떤 항목 종류까지** 필요한가요? 이 설계는 폴더+그룹(PR C) → 파일·특수 폴더(PR D)까지만 계획했고, 명령·URL·RDP·서버는 필요하다고 하실 때 따로 합니다.
9. 탭 열 기본 너비 160(최소 96, 최대 320)으로 시작해도 되나요? Maguro는 180(100~600)입니다.
