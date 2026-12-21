# 도움말 캡처 관리

도움말은 GitHub Pages로 공개된다: https://samek86.github.io/Tetra/help/<언어>/
(Maguro 도움말과 같은 방식. `.github/workflows/pages.yml`이 `docs/help/`를 배포한다.)
캡처는 언어 폴더(`en/`, `ja/`, `ko/`, `zh-tw/`, `zh-cn/`, `de/`, `es/`, `pt-br/`,
`ru/`, `fr/`, `th/`)에 언어별로 따로 찍어 둔다. 한국어판이 기준 장면이고,
다른 언어는 UI 언어를 바꾸고 화면에 보이는 파일명·그룹명도 그 언어로 맞춰 같은 장면을 찍는다.
HTML의 `<img src>`와 실제 파일이 일치해야 한다
(테스트 `every_published_page_has_a_contents_and_its_screenshots`가 검사한다).

## 촬영 방법

- 집 PC `C:\WORK\Tetra`에서 디버그 빌드(`demo-devices` 포함)를 쓴다.
- 데모 데이터는 `C:\TetraDemo`만 쓴다. 개인 폴더·이름이 보이면 안 된다.
- 설정은 데모 프로필로 교체하고, 촬영 후 사용자 설정을 복원한다.
  한국어 UI, 위쪽 즐겨찾기바, 세로 탭, 창 약 980×880이 기준이다.
- UI 상태는 마우스 대신 `ARKE_DEBUG_OPEN` 디버그 훅으로 연다
  (디버그 빌드 전용, 릴리스에는 없음). 값 목록은
  `crates/app/src/workspace/debug_open.rs`의 `Target`을 본다.
  예: `gear-menu`, `context-menu`, `context-menu-more`, `tag-menu`,
  `tab-menu`, `favorites-manager`, `favorite-popup`, `settings`,
  `settings-menu-order`, `search`, `tag-search`, `command-palette`,
  `batch-rename`, `properties`, `quick-look`, `home`, `basket`, `watch`,
  `onboarding`, 기존 `toolbar-editor`, `tab-search`, `help`.
  검색어는 `ARKE_DEBUG_QUERY`로 준다.
- 전체 화면을 찍은 뒤 Tetra 창 영역으로 자르고, 단계 캡처는
  해당 메뉴·패널 중심으로 다시 크롭한다. 검은 테두리 없이,
  일반 캡처 탭 색상은 바꾸지 않는다.
- 파일은 JPG(품질 92), 크롭한 원본 해상도 그대로 저장한다.
  너비를 1000px로 축소하거나 기존 캡처를 다시 인코딩하지 않는다
  (2026-12-22, 축소·재인코딩으로 품질이 떨어져 원본으로 복원함).

## 캡처 목록 (언어 폴더마다 같은 파일명)

| 파일 | 장 | 상태 |
|---|---|---|
| hero.jpg | 1 | 메인 화면 |
| onboarding.jpg | 1 | 처음 실행 (`onboarding`) |
| gear-menu.jpg | 1 | 톱니 메뉴 (`gear-menu`) |
| split-buttons.jpg | 2 | 검색창 오른쪽 분할 버튼 크롭 |
| panes.jpg | 2 | 최대 4칸 분할 |
| compare.jpg | 2 | 폴더 비교 |
| tab-search.jpg | 3 | 탭 검색 (`tab-search`) |
| tab-menu.jpg | 3 | 탭 우클릭 메뉴 (`tab-menu`) |
| tab-colors.jpg | 3 | 탭 색상과 잠금 |
| favorites-top.jpg | 4 | 위쪽 즐겨찾기바 |
| favorite-popup.jpg | 4 | Ctrl+D 팝업 (`favorite-popup`) |
| favorites-left.jpg | 4 | 왼쪽 트리 배치 |
| favorites-right.jpg | 4 | 오른쪽 트리 배치 |
| favorites-manager.jpg | 4 | 즐겨찾기 관리 (`favorites-manager`) |
| context-menu.jpg | 5 | 파일 우클릭 메뉴 (`context-menu`) |
| context-menu-more.jpg | 5 | 추가 옵션 펼침 (`context-menu-more`) |
| context-menu-pin.jpg | 5 | 고정 핀 버튼 확대 크롭 (같은 촬영, 행 오른쪽 끝) |
| settings-menu-order.jpg | 5 | 설정 바로 가기 메뉴 (`settings-menu-order`) |
| toolbar-editor.jpg | 6 | 툴바 편집 (`toolbar-editor`) |
| search.jpg | 7 | 현재 폴더 검색 (`search`) |
| command-palette.jpg | 7 | 명령 팔레트 (`command-palette`) |
| tag-menu.jpg | 8 | 태그 서브메뉴 (`tag-menu`) |
| tag-search.jpg | 8 | 태그 칩 검색 (`tag-search`) |
| quick-look.jpg | 9 | Quick Look (`quick-look`) |
| photos.jpg | 9 | 사진 미리보기 |
| batch-rename.jpg | 10 | 일괄 이름 바꾸기 (`batch-rename`) |
| properties.jpg | 10 | 속성 (`properties`) |
| basket.jpg | 10 | 파일 바구니 |
| watch.jpg | 10 | 폴더 감시 창 (`watch`) |
| archive.jpg | 11 | 압축파일 폴더 열기 |
| tree.jpg | 12 | 폴더 트리 |
| settings.jpg | 13 | 설정 (`settings`) |
| tabs-horizontal.jpg | 13 | 가로 탭 |
| dark.jpg | README | 다크 테마 메인 화면 (hero와 같은 장면, zh-tw/zh-cn/de/es/pt-br/ru/fr/th) |
| favorites-home.jpg | README | 새 탭 홈 즐겨찾기 그룹 (같은 8개 언어) |

아직 없는 것: 도움말용 홈 화면(빠른 액세스에 개인 항목과 실제 드라이브 용량이 보여 보류),
FTP·휴대폰(데모 화면 재촬영 필요). 홈 화면은 README용으로
8개 언어(zh-tw/zh-cn/de/es/pt-br/ru/fr/th)만 촬영했다.

참고: `batch-rename` 캡처는 디버그 훅이 `{name} ({n:3})` 규칙을 미리 넣어
미리보기에 실제 변경이 보이게 한다(제품 기본값은 그대로 `{name}`).
`context-menu-more`의 추가 옵션 항목은 Windows 셸 확장이므로 촬영 PC의
OS 언어(일본어)로 표시된다. `properties`의 긴 날짜도 Windows 지역 형식을
따르므로 촬영 PC 로케일 표기로 나온다.
