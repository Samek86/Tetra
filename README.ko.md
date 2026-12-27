<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">Windows용 빠른 다중 패널 파일 탐색기.</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/Windows용%20다운로드-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="Windows용 다운로드"></a> <a href="https://samek86.github.io/Tetra/help/ko/"><img src="https://img.shields.io/badge/%EB%8F%84%EC%9B%80%EB%A7%90%20%C2%B7%20%EC%82%AC%EC%9A%A9%20%EA%B0%80%EC%9D%B4%EB%93%9C-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="도움말 · 사용 가이드"></a></p>

> **Tetra는 [Koimsurai](https://github.com/Koimsurai)님의 [Arke](https://github.com/Koimsurai/Arke) 포크입니다.** 원본 레포: **https://github.com/Koimsurai/Arke**

빠르고 정성스럽게 만든 파일 탐색기를 AGPL-3.0으로 공개해 주신 Arke 저자와 기여자분들께 감사드립니다. Tetra는 Arke가 있었기에 존재합니다. Arke 저작권 표시와 `LICENSE`, 서드파티 고지 파일은 그대로 유지합니다.

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ja.md">日本語</a> | <strong>한국어</strong> | <a href="README.zh-TW.md">繁體中文</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.de.md">Deutsch</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.ru.md">Русский</a> | <a href="README.fr.md">Français</a> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images-v13/ko/dark.png">
    <img src="docs/images-v13/ko/hero.png" alt="Tetra 메인 창, 4칸 분할" width="860">
  </picture>
</p>

Tetra는 Arke의 속도와 완성도를 유지하면서 다중 패널 파워 도구로 키우고 있습니다. 한 탭에 최대 4개 폴더, 브라우저 북마크처럼 정리하는 즐겨찾기, 그리고 저자의 이전 탐색기(Panegrid/Maguro)에서 편리했던 기능을 다시 담았습니다.

설치 프로그램 없이 실행 파일 하나입니다. 설정은 `%APPDATA%\Tetra`에 두어 설치된 Arke는 건드리지 않습니다. 업데이트는 이 레포의 릴리스에서 가져오고, 확인은 하루 최대 한 번, 내장 키의 minisign 서명이 유효할 때만 설치됩니다.

> **팁: 폴더 안 빈 공간을 더블클릭하면 상위 폴더로 이동합니다.** '위로' 버튼까지 마우스를 옮길 필요 없이, 파일 목록(자세히/아이콘 보기)의 빈 곳을 더블클릭하면 한 단계 위로 올라갑니다. 기본으로 켜져 있으며, 원하지 않으면 설정에서 끌 수 있습니다.

## 기능

### 1. 한 탭에 최대 4칸 분할

탭을 1칸, 좌우 2칸, 상하 2칸, 2×2, 3칸으로 나눌 수 있습니다. 검색창 오른쪽의 **→**와 **↓** 버튼으로 활성 패널을 오른쪽이나 아래로 복제하고, 메인색이라 찾기 쉽습니다. 각 패널이 폴더·보기·선택을 따로 유지합니다.

<p align="center"><img src="docs/images-v13/ko/hero.png" alt="한 탭에 4칸" width="760"></p>

<p align="center"><img src="docs/images-v13/ko/panes.png" alt="3칸 레이아웃" width="760"></p>

### 2. 브라우저 북마크 같은 즐겨찾기 — 목록은 하나, 자리는 세 곳

Work, Media, Design처럼 실제 작업에 맞춰 폴더를 그룹으로 묶을 수 있습니다. 순서 변경, 이름 변경, 중첩도 자유롭습니다. 즐겨찾기는 딱 하나입니다. 탭, 패널, Ctrl+D 팝업, 드래그 어디서 추가해도 같은 곳에 들어갑니다.

즐겨찾기바는 위쪽 칩 줄, 왼쪽 트리, 오른쪽 트리 중에서 고를 수 있습니다. 설정 화면이나 톱니 메뉴에서 바꿉니다. 사이드 트리에는 빠른 실행, 내 PC, 네트워크, 내 그룹이 나란히 있고, 가장자리를 끌어 너비를 바꿀 수 있습니다(더블클릭하면 기본값). 안 쓰는 그룹은 접어둘 수 있고, 마우스를 올리면 전체 경로가 표시됩니다.

<p align="center"><img src="docs/images-v13/ko/favorites-top.png" alt="위쪽 즐겨찾기바" width="760"></p>

<p align="center"><img src="docs/images-v13/ko/favorites-left.png" alt="왼쪽 즐겨찾기 트리" width="760"></p>

<p align="center"><img src="docs/images-v13/ko/favorites-right.png" alt="오른쪽 즐겨찾기 트리" width="760"></p>

내 PC에는 바탕화면, 다운로드, 문서, 사진, 음악, 동영상이 처음부터 들어 있습니다. 안 쓰는 항목은 우클릭으로 숨길 수 있고, 숨긴 항목은 즐겨찾기 관리에 연하게 표시되어 우클릭으로 다시 표시할 수 있습니다.

새 탭 홈에는 같은 즐겨찾기가 그룹 섹션으로 표시됩니다. 그룹 없는 항목이 맨 위, 이어서 그룹 이름 아래에 카드가 나열되고, 접힌 그룹은 제목만 보입니다. 폴더뿐 아니라 파일도 즐겨찾기가 됩니다.

<p align="center"><img src="docs/images-v13/ko/favorites-home.png" alt="즐겨찾기 그룹이 있는 새 탭 홈" width="760"></p>

### 3. Ctrl+D로 즐겨찾기 추가

**Ctrl+D**를 누르면 크롬에서 북마크하듯 작은 팝업에서 이름과 그룹을 고를 수 있습니다. Enter 확정, Esc 취소. 이미 즐겨찾기라면 같은 팝업에서 그룹 이동이나 제거도 됩니다.

<p align="center"><img src="docs/images-v13/ko/favorite-popup.png" alt="즐겨찾기 추가 팝업" width="760"></p>

### 4. 세로 탭 — 가로 탭도 선택 가능

탭은 기본값으로 왼쪽 끝에 세로로 나란히 있어 몇 개를 열어도 폴더명이 읽힙니다. 현재 위치는 메인색 탭 하나만 표시하고 나머지는 조용히 둡니다.

<p align="center"><img src="docs/images-v13/ko/photos.png" alt="세로 탭과 사진 월" width="760"></p>

익숙한 가로 배치가 좋다면 설정에서 상단 가로 탭으로 바꿀 수 있습니다. 색상·잠금·분할은 그대로 동작합니다.

<p align="center"><img src="docs/images-v13/ko/tabs-horizontal.png" alt="상단 가로 탭" width="760"></p>

### 5. 탭 색상과 잠금

탭을 우클릭하면 여덟 가지 색상 중 하나로 색을 입힐 수 있어 자주 쓰는 탭이 한눈에 들어옵니다. 같은 메뉴에서 탭을 잠글 수도 있습니다. 잠근 탭은 Ctrl+W와 다른 탭 닫기·모든 탭 닫기에서도 닫히지 않습니다. 색상과 잠금은 세션에 저장됩니다.

<p align="center"><img src="docs/images-v13/ko/tab-colors.png" alt="색상과 잠금이 적용된 탭" width="760"></p>

### 6. 따라다니는 폴더 트리

**Ctrl+Shift+E**(또는 설정 메뉴)로 탭 옆에 폴더 트리를 표시합니다. 트리는 하나만 있고 활성 패널을 따라갑니다. 패널을 바꾸면 그 폴더까지 다시 펼쳐지고, 트리에서 폴더를 클릭하면 활성 패널이 이동합니다. 기본값은 꺼짐입니다.

<p align="center"><img src="docs/images-v13/ko/tree.png" alt="폴더 트리 패널" width="760"></p>

### 7. 파일 바구니

여기저기 파일을 작은 항상-위 바구니에 모아 한 번에 원하는 패널로 복사·이동할 수 있습니다. 바구니 창으로 드래그앤드롭하거나 메뉴에서 선택 항목을 추가합니다. 작업 중에도 바구니는 다른 창 위에 남아 있습니다.

<p align="center"><img src="docs/images-v13/ko/basket.png" alt="파일 바구니" width="760"></p>

### 8. 폴더 비교

**Ctrl+Shift+D**로 두 폴더를 나란히 비교합니다. 파일마다 Newer/Older/Only here 배지가 붙고, 아래쪽에 차이 개수가 표시되어 한 번에 선택해 동기화할 수 있습니다.

<p align="center"><img src="docs/images-v13/ko/compare.png" alt="폴더 비교" width="760"></p>

### 9. Arke 기반의 속도

Tetra는 Rust로 만들었고, 빠른 GPUI 파일 탐색기 Arke 위에 서 있습니다. 자체 인덱스 서비스의 즉시 검색과 Quick Look 미리보기도 그대로입니다. 속도는 Arke의 것이고, 4칸 분할·즐겨찾기 그룹·트리·바구니가 Tetra가 더한 것입니다.

### 10. 다크 테마와 메인색

라이트/다크 테마에 Tetra 청록(라이트 `#0F766E` / 다크 `#2DD4BF`)을 씁니다. 메인색을 직접 고르면 분할 버튼, 선택, 하이라이트가 함께 따라갑니다.

<p align="center"><img src="docs/images-v13/ko/dark.png" alt="다크 테마" width="760"></p>

### 11. 11개 언어로 바로 시작

첫 실행 때 이전 파일 관리자, 모양, 폴더 열기, 빠른 실행 가져오기를 몇 가지 묻고 Tetra가 더한 기능도 소개합니다. 언어는 그 자리에서 고를 수 있고 UI 전체가 즉시 바뀝니다.

<p align="center"><img src="docs/images-v13/ko/onboarding.png" alt="환영 화면" width="760"></p>

<sub>스크린샷은 데모 라이브러리로 Tetra 자체에서 촬영했습니다.</sub>

## 다운로드

최신 빌드는 [GitHub Releases](https://github.com/Samek86/Tetra/releases)에서 받으세요. Tetra는 실행 파일 하나(`Tetra.exe`)라 설치 프로그램이 필요 없습니다. exe에 아직 Authenticode 서명이 없어 첫 실행 때 Windows SmartScreen 경고가 뜰 수 있습니다.

## 키보드 단축키

| Key | Action |
| --- | --- |
| 빈 공간 더블클릭 | 상위 폴더로 이동 |
| `Ctrl+D` | 즐겨찾기 추가 (이름+그룹 팝업) |
| `Ctrl+Shift+E` | 폴더 트리 표시/숨기기 |
| `Ctrl+Shift+D` | 폴더 비교 |
| `Ctrl+T` | 새 탭 |
| `Ctrl+W` | 탭 닫기 |
| `Ctrl+Shift+T` | 닫은 탭 다시 열기 |
| `Ctrl+Shift+A` | 열린 탭·최근 닫은 탭 검색 |
| `Ctrl+Shift+P` | 명령 팔레트 |
| `Ctrl+L` | 경로 편집 |
| `Ctrl+F` | 현재 폴더 필터·검색 |
| `Ctrl+Shift+F` | 하위 폴더까지 검색 |
| `Ctrl+K` | 이 PC 검색 |
| `Space` | Quick Look 미리보기 |
| `F2` | 이름 바꾸기 |
| `Ctrl+Shift+N` | 새 폴더 |
| `Ctrl+Shift+C` | 경로 복사 |
| `Ctrl+Shift+B` | 즐겨찾기바 표시/숨기기 |
| `Ctrl+Shift+O` | 즐겨찾기 관리 |
| `Alt+C` / `Alt+M` | 다른 패널로 복사/이동 |
| `Ctrl+,` | 설정 |

전체 목록은 [docs/keyboard.md](docs/keyboard.md)에 있습니다. 모든 단축키는 설정에서 바꿀 수 있습니다.

## 소스에서 빌드

Tetra는 Windows 전용입니다. Windows 10/11, MSVC 빌드 도구, rustup이 필요합니다.

```bash
cargo tetra                    # 실행 (cargo run --bin tetra 별칭)
cargo nextest run --workspace  # 테스트
```

다른 OS에서는 `ARKE_UNPORTED=1`을 설정하지 않으면 app 크레이트가 빌드를 거부합니다. 이 스위치는 공유 코드 컴파일 확인용이며 동작하는 Linux/macOS 빌드가 아닙니다.

## 라이선스

[AGPL-3.0](LICENSE), Arke와 같습니다. Tetra는 [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra)에서 유지하는 개인 포크입니다. 업스트림: [https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke).
