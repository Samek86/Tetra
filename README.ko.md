<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="112" alt="Tetra 로고"></p>

<h1 align="center">Tetra</h1>

<p align="center"><b>최대 4칸 분할 Windows 파일 탐색기.</b><br>
Rust, GPUI, 실행 파일 하나.</p>

<p align="center">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="최신 릴리스"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-14343A" alt="Windows 10 / 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="AGPL-3.0"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b>
</p>

> **Tetra는 [Koimsurai](https://github.com/Koimsurai) 님의
> [Arke](https://github.com/Koimsurai/Arke)를 포크한 프로젝트입니다.**
> 원본 저장소: **https://github.com/Koimsurai/Arke**
>
> 빠르고 완성도 높은 파일 탐색기를 AGPL-3.0으로 공개해 주신 Arke
> 원작자와 기여자분들께 감사드립니다. Tetra는 Arke가 있었기에 나올 수
> 있었습니다. Arke의 저작권 고지, `LICENSE`, 서드파티 고지 파일은
> 그대로 유지합니다.

<p align="center"><img src=".github/assets/tetra-hero.webp" alt="Tetra 메인 창" width="860"></p>

<p align="center"><a href=".github/assets/tetra-promo-ja.mp4"><img src=".github/assets/tetra-promo-ja.jpg" alt="60초 소개 영상 보기" width="300"></a><br>
<b>▶ 60초 소개 영상 보기</b> (일본어판, <a href=".github/assets/tetra-promo-en.mp4">영어판</a>도 있습니다)</p>

## Tetra가 더하는 것

Arke의 속도와 완성도를 유지하면서, 다중 칸 파워 툴 방향으로 키우고 있습니다.

- **최대 4칸 분할** — 1칸, 가로 2칸, 세로 2칸, 2×2, 3칸을 한 탭에
- **자유로운 즐겨찾기** — 실제 작업 방식대로 꾸릴 수 있는 그룹
- **Panegrid/Maguro 기능 이식** — 만든 사람의 이전 탐색기 기능을 하나로
- **청록 아이덴티티** — Tetra 청록(라이트 `#0F766E` / 다크 `#2DD4BF`)과
  Pretendard JP
- **서명된 자동 업데이트** — 이 저장소의 릴리스에서 받아, 내장 키의
  minisign 서명이 유효할 때만 설치

전용 인덱스 서비스 기반 즉시 검색, Quick Look 미리보기, 분할 비교, 테마,
단일 포터블 실행 파일 등 Arke의 장점은 그대로입니다.

<table>
  <tr>
    <td><img src=".github/assets/tetra-hero.webp" alt="4칸을 한 탭에"></td>
    <td><img src=".github/assets/tetra-photos.webp" alt="사진 월"></td>
  </tr>
  <tr>
    <td align="center"><sub>4칸을 한 탭에</sub></td>
    <td align="center"><sub>사진 월</sub></td>
  </tr>
  <tr>
    <td><img src=".github/assets/tetra-dark.webp" alt="다크 테마 분할 보기"></td>
    <td><img src=".github/assets/tetra-design.webp" alt="아이콘 그리드"></td>
  </tr>
  <tr>
    <td align="center"><sub>다크 테마 분할 보기</sub></td>
    <td align="center"><sub>아이콘 그리드</sub></td>
  </tr>
</table>

<sub>스크린샷은 데모 라이브러리로 Tetra에서 직접 촬영했습니다.</sub>

## 다운로드

최신 빌드는 [GitHub Releases](https://github.com/Samek86/Tetra/releases)에서
받으실 수 있습니다. Tetra는 단일 실행 파일이라 설치 프로그램이 필요 없습니다.

Tetra는 하루에 최대 한 번 이 저장소의 릴리스를 확인합니다. 자동 확인은 기본으로
켜져 있으며 **설정 › Tetra 정보·업데이트 › 자동 업데이트**에서 끌 수
있습니다. 업데이트는 내장 릴리스 키의 minisign 서명이 유효할 때만
설치됩니다. exe는 아직 Authenticode 서명이 없어 첫 실행 때 Windows
SmartScreen 경고가 나올 수 있습니다.

설정과 로그는 `%APPDATA%\Tetra`와 `%LOCALAPPDATA%\Tetra`에 저장되므로
설치된 Arke에는 영향을 주지 않습니다.

## 소스에서 빌드

Tetra는 Windows 전용입니다. Windows 10 / 11, MSVC 빌드 도구, rustup이
필요합니다.

```bash
cargo tetra                    # 실행 (cargo run --bin tetra 별칭)
cargo nextest run --workspace  # 테스트
```

다른 OS에서는 `ARKE_UNPORTED=1`을 설정하지 않으면 app 크레이트가 빌드를
거부합니다. 공유 코드 컴파일 확인용일 뿐 Linux / macOS에서 동작하는
빌드가 아닙니다. `tetra-indexd`는 NTFS 마스터 파일 테이블을 읽으므로
Windows 전용입니다.

## 방향

4칸 분할, 자유로운 즐겨찾기, Panegrid/Maguro 이식 등 이 포크의 방향은
[docs/plan.md](docs/plan.md)에 적혀 있습니다.

## 라이선스

Arke와 같은 [AGPL-3.0](LICENSE)입니다. Tetra는
[https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra)에서
유지되는 개인 포크입니다. 업스트림:
[https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke).
