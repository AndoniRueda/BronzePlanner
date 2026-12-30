<div align="center">

[Español](README.md) · [English](README.en.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md) · **한국어**

<img src="assets/logo_256.png" width="112" alt="Bronze Planner 로고">

# Bronze Planner

**OP.GG 빌드를 자동으로 불러오고 게임 중 오버레이를 제공하는 리그 오브 레전드 도구입니다. 5 MB짜리 실행 파일 하나로, 메모리는 2 MB만 사용합니다.**

[![Release](https://img.shields.io/github/v/release/AndoniRueda/BronzePlanner?color=d68c42&label=release)](https://github.com/AndoniRueda/BronzePlanner/releases/latest)
[![CI](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml/badge.svg)](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml)
[![라이선스: MIT](https://img.shields.io/badge/%EB%9D%BC%EC%9D%B4%EC%84%A0%EC%8A%A4-MIT-d68c42.svg)](LICENSE)
![플랫폼](https://img.shields.io/badge/%ED%94%8C%EB%9E%AB%ED%8F%BC-Windows%2010%2F11-0c0f14.svg)
![Rust](https://img.shields.io/badge/Rust%EB%A1%9C%20%EC%A0%9C%EC%9E%91-Rust-b7410e.svg)

<img src="docs/img/ingame.jpg" width="860" alt="Bronze Planner 오버레이가 표시된 게임 화면: 각 KDA 아래의 골드 차이, 오른쪽 위의 분당 CS, 그리고 지금 올려야 할 스킬의 강조된 화살표">

</div>

---

## 기능

챔피언을 확정하면 Bronze Planner가 OP.GG에서 가장 많이 쓰이는 빌드를 클라이언트로 불러옵니다. 직접 만질 필요가 없습니다. 게임 중에는 눈에 거슬리지 않는 오버레이 세 가지가 추가됩니다.

| | |
|---|---|
| **룬** | `BP <챔피언> <포지션>` 페이지를 만들고 자신이 만든 페이지만 교체합니다. 빈 슬롯이 남아 있지 않으면 선택해 둔 페이지를 교체합니다(U.GG, Porofessor와 같은 방식). |
| **아이템** | 상점에 시작 아이템, 핵심 아이템, 4·5·6번째 아이템 선택지가 담긴 세트를 추가합니다. |
| **소환사 주문** | OP.GG의 주문을 적용하며, 점멸은 원하는 키(D 또는 F)에 배치합니다. |
| **스킬** | 빌드 기준으로 지금 올려야 할 스킬의 레벨 업 화살표 위에 청동색으로 깜박이는 빛을 표시합니다. HUD 크기에 맞게 자동으로 조정됩니다. |
| **골드 차이** | TAB을 누르면 각 플레이어의 KDA 아래에, 점수판에서 같은 줄에 있는 상대와 비교해 표시합니다(앞서면 파란색 +, 뒤처지면 빨간색 −). 점수판을 드래그하거나 줄 순서를 바꿔도 따라갑니다. **랭크 게임에서는 기본적으로 꺼져 있습니다**([이유](#riot-규정)). |
| **분당 CS** | 항상 표시됩니다. 내 분당 CS를 특정 티어의 평균과 비교합니다(기본값은 내 티어보다 두 단계 위). |
| **프로필** | 게임에 참가한 10명의 플레이어, 내 프로필, 그리고 티어, 가장 많이 플레이한 챔피언, 전적을 볼 수 있는 검색창. |
| **챔피언 선택** | 빌드 옆에 신뢰도(승률, 게임 수, OP.GG 티어), 유리한 상대와 불리한 상대(상대가 이미 고른 챔피언 강조), 해당 챔피언의 숙련도와 승률을 표시합니다. 상대 챔피언별 맞춤 빌드를 한 번의 클릭으로 팁과 함께 보여 줍니다. 데이터를 가져올 티어 구간도 고를 수 있습니다(기본값은 에메랄드+). 고르기 전에는 내 포지션의 티어 리스트와 밴 추천을 보여 줍니다. |
| **게임** | 로딩 화면에 "주챔"과 "연승" 태그, 함께 하는 플레이어(프리메이드)에 색 점을 표시합니다. 끝나면 KDA, 내 티어 대비 분당 CS, 피해량, 시야, 획득하거나 잃은 LP를 담은 게임 요약을 보여 줍니다. |
| **LP 기록** | 랭크 게임마다의 LP와 그날의 손익을 프로필 탭에 기록합니다. |
| **추가 오버레이** | 다음에 필요한 핵심 아이템 아이콘, 다음 기준 시점(10분, 15분, 20분…)의 목표 CS, TAB으로 보는 팀 전체 골드 차이(각 플레이어와 같은 규칙), 그리고 모두 숨기는 **Ctrl+Shift+O**. |
| **트레이** | 아이콘 메뉴에서 빌드를 다시 가져오거나 업데이트를 확인합니다. 가져오기에 실패하면 이유를 알려 줍니다. 선택적으로 찾은 게임만 수락합니다(기본값은 꺼짐). |
| **키보드** | **Ctrl+1…5**로 탭을 바꾸고, **Ctrl+F**로 소환사를 검색하며, **Ctrl + / Ctrl − / Ctrl+0**으로 창 확대/축소를 조절합니다. |
| **언어** | 창, 트레이 아이콘, 아이템 세트가 스페인어, 영어, 포르투갈어, 프랑스어, 독일어, 이탈리아어, 러시아어, 중국어 간체, 한국어로 제공됩니다. 기본적으로 Windows 언어를 사용하며, **설정 → 언어**에서 바꿀 수 있습니다. |

큐(랭크, 일반, 칼바람 나락, URF, 넥서스 블리츠)와 배정된 포지션을 감지합니다. 블라인드 픽 게임에서는 해당 챔피언을 가장 많이 플레이한 포지션을 사용합니다.

## 스크린샷

<table>
<tr>
<td align="center"><img src="docs/img/ui_build.png" width="270" alt="빌드 탭"><br><sub>불러온 빌드</sub></td>
<td align="center"><img src="docs/img/ui_search.png" width="270" alt="프로필 검색"><br><sub>프로필 검색</sub></td>
<td align="center"><img src="docs/img/ui_settings.png" width="270" alt="설정"><br><sub>설정</sub></td>
</tr>
</table>

<p align="center">
<img src="docs/img/scoreboard.jpg" width="860" alt="각 KDA 아래에 골드 차이가 표시된 점수판"><br>
<sub>같은 줄에 있는 상대와의 골드 차이입니다. 0이면 숨겨지고, 적을 처음 본 시점부터 표시됩니다.</sub>
</p>

<p align="center">
<img src="docs/img/skills.png" height="150" alt="강조된 레벨 업 화살표">
&nbsp;&nbsp;
<img src="docs/img/cs.png" height="44" alt="분당 CS 오버레이">
</p>

## 성능

<p align="center"><img src="docs/img/benchmark.svg" width="860" alt="Bronze Planner와 U.GG의 메모리, 프로세스, CPU, 디스크 비교"></p>

| | Bronze Planner | U.GG | 차이 |
|---|---:|---:|---:|
| 백그라운드 전용 메모리 | **1.9 MB** | 1,876 MB | 약 990배 적음 |
| 창을 열었을 때 전용 메모리 | **12.7 MB** | 1,876 MB | 약 148배 적음 |
| 프로세스 | **1**개 (창을 열면 2개) | 32–42 | |
| 유휴 시 평균 CPU | **0 %** | 0.83 % (최대 12.5 %) | |
| 디스크 | **5.1 MB** | 프로그램 446 MB + 데이터 2.3 GB | 약 555배 적음 |
| 창이 나타날 때까지 | **0.04 s** | 약 1.0 s | |

<details>
<summary>측정 방법</summary>

- **장비:** AMD Ryzen 7 9800X3D, AMD Radeon RX 9070 XT, Windows 11, 2026년 12월.
- **조건:** 롤 클라이언트는 종료한 상태였고, 두 앱 모두 실행 후 유휴 상태였습니다.
- **샘플링:** `Get-Process`로 60초 동안 매초 각 앱의 모든 프로세스를 측정했습니다. 메모리는 **전용** 메모리(`PrivateMemorySize64`)로, 공유 DLL을 이중으로 계산하지 않습니다. CPU는 전체 논리 코어 대비 비율입니다.
- **실행:** 프로세스에 창이 생길 때까지의 시간입니다. U.GG는 콘텐츠를 불러오기 전의 첫 번째 창 기준입니다.
- **디스크:** U.GG는 `%LOCALAPPDATA%\Programs\U.GG`와 `%APPDATA%\U.GG`입니다. Bronze Planner는 실행 파일과 데이터 폴더입니다.

한 대의 장비에서 측정한 참고용 수치입니다. U.GG는 더 많은 기능(게임 내 오버레이, 티어 리스트 등)을 제공합니다.
</details>

**이렇게 가벼운 이유:**
- Rust로 만들어 런타임이나 내장 브라우저가 없습니다.
- 창은 [egui](https://github.com/emilk/egui) + `egui_software_backend`로 CPU에서 그려지며, 그래픽 드라이버를 불러오지 않습니다(AMD에서 OpenGL을 쓰면 약 250 MB). 또한 별도 프로세스라서 창이 열려 있는 동안에만 존재합니다.
- 오버레이는 GDI로 그리는 Win32 레이어드 윈도우입니다.

## 설치

**요구 사항:** 64비트 Windows 10 또는 11과 리그 오브 레전드. 그 외에는 아무것도 설치할 필요가 없습니다. 의존성이 없는 단일 `.exe`입니다. C 런타임이 포함되어 있고 나머지는 Windows 기본 DLL이므로 .NET, Electron, 브라우저, Visual C++ Redistributable을 사용하지 않습니다.

1. [최신 릴리스](https://github.com/AndoniRueda/BronzePlanner/releases/latest)에서 `bronzeplanner.exe`를 내려받습니다.
2. **더블 클릭합니다.** 처음 실행하면 스스로 설치되고 창이 열립니다.
   - `%LOCALAPPDATA%\bronzePlanner`로 복사됩니다.
   - 시작 메뉴에 추가되므로 Windows 검색에서 "Bronze Planner"로 찾을 수 있습니다.
   - 관리자 권한 없이 현재 사용자에 한해 Windows 시작 프로그램에 추가됩니다.
   - 트레이 아이콘과 함께 계속 실행됩니다.

   이후에는 내려받은 파일을 삭제해도 됩니다.

> 실행 파일에는 서명이 없어서 처음에 Windows SmartScreen 경고가 뜰 수 있습니다. "추가 정보" → "실행"을 누르세요. 릴리스에 적힌 SHA-256을 확인할 수도 있습니다. 정확히 무엇을 하는지 알고 싶다면 코드가 여기에 있습니다. 각 릴리스의 `.exe`는 이 저장소를 기반으로 GitHub Actions가 컴파일하며, 직접 컴파일할 수도 있습니다([빌드](#빌드) 참고).

- **업데이트:** v0.1.3부터 자동입니다([작동 방식](#자동-업데이트)). 이전 버전을 쓰고 있다면 새 `.exe`를 마지막으로 한 번 더블 클릭하세요. 이전 버전을 대체하고 설정은 유지됩니다.
- **창 열기:** 트레이 아이콘을 클릭합니다.
- **제거:** **Windows 설정 → 앱 → 설치된 앱**에서 하거나 **설정**의 **제거** 버튼을 사용합니다. 설정과 기록도 함께 삭제됩니다.

터미널에서 쓸 수 있는 명령도 있습니다.

| 명령 | 동작 |
|---|---|
| `bronzeplanner.exe` | 더블 클릭과 같습니다. |
| `bronzeplanner.exe install` | 설치(또는 업데이트)하고, Windows 시작 시 실행을 켠 뒤, 창을 열지 않고 시작합니다. |
| `bronzeplanner.exe uninstall` | 완전히 제거합니다. 실행을 중지하고, Windows 시작 프로그램, 시작 메뉴, "설치된 앱"에서 없애고 폴더를 삭제합니다. |
| `bronzeplanner.exe stop` | 실행 중인 인스턴스를 중지합니다. |
| `bronzeplanner.exe ui` | 창을 엽니다. |
| `bronzeplanner.exe console` | 현재 폴더에서 로그를 표시하며 실행합니다(디버깅용, 설치하지 않음). |

설정은 `%LOCALAPPDATA%\bronzePlanner\config.json`에 있으며 **설정** 탭에서 편집합니다. 로그는 같은 폴더에 있습니다.

### 빌드

MSVC 툴체인을 사용하는 stable Rust가 필요합니다.

```powershell
cargo build --release      # target\release\bronzeplanner.exe
cargo test                 # tests unitarios
cargo test -- --ignored    # tests reales contra OP.GG y amitilted
```

릴리스는 `cargo run --example release_sign -- sign <versión> bronzeplanner.exe`로 서명합니다. 이 명령은 저장소 밖에 있는 작성자의 개인 키를 사용하며, `.exe`와 함께 업로드되는 `.sig`를 만듭니다. 유효한 서명이 없는 릴리스는 자동으로 설치되지 않습니다.

## 작동 방식

```
 cliente de LoL ──LCU (127.0.0.1, WebSocket)──► Bronze Planner ──HTTPS──► OP.GG MCP (builds, perfiles)
                                                     │
 partida ──Live Client Data API (127.0.0.1:2999)─────┤──► overlays Win32 (habilidad, oro, CS)
                                                     │
                                                     ├──HTTPS──► amitilted.com (tabla de CS, cada X días)
                                                     │
                                                     └──HTTPS──► GitHub (versiones nuevas, firmadas)
```

- **클라이언트.** 클라이언트의 `lockfile`을 읽고 로컬 API(LCU)로 이벤트를 수신합니다. 클라이언트가 꺼져 있을 때는 5초마다 `lockfile`만 확인합니다.
- **빌드.** 챔피언 위에 마우스를 올리는 즉시 OP.GG의 공개 MCP 서버에 요청하고, 챔피언을 확정하면 적용합니다.
- **오버레이.** Riot의 공식 [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api_live-client-data-api)를 사용합니다. 레벨, 아이템, CS, 아이템 골드를 가져옵니다.
  - 골드 차이를 계산하기 위해 스크린샷에서 점수판(챔피언 초상화)을 찾습니다. 이렇게 점수판의 위치와 줄 순서를 알아냅니다.
  - 모든 오버레이는 클릭이 통과되는 투명한 창이며 포커스를 가져가지 않습니다.
- **부정 행위 없음.** 게임 메모리를 읽거나 쓰지 않고, 코드를 주입하지 않으며, DirectX나 키보드 후킹도 사용하지 않습니다. 공식 로컬 API와 화면에 이미 보이는 정보만 사용합니다.

## 자동 업데이트

Bronze Planner는 아무것도 하지 않아도 스스로 업데이트됩니다.

1. 실행할 때, 그리고 이후 하루에 한 번 GitHub에 이 저장소의 최신 릴리스를 문의합니다.
2. 더 새로운 버전이 있으면 `.exe`와 서명(`bronzeplanner.exe.sig`)을 내려받습니다.
3. **서명이 작성자의 것일 때만 설치합니다.** 모든 버전은 GitHub에 없는 Ed25519 키로 서명되며, 프로그램에는 검증용 공개 키가 내장되어 있습니다. 서명은 `.exe`의 내용과 버전 번호를 모두 포함합니다. 그래서 누군가 GitHub 계정에 침입하더라도 변조된 실행 파일을 끼워 넣거나 옛 버전을 새 버전으로 속일 수 없습니다.
4. 롤이 꺼져 있거나 메인 메뉴에 있고 Bronze Planner 창이 닫혀 있을 때 설치하며, **챔피언 선택 중이나 게임 중에는 절대 설치하지 않습니다.** 1초도 걸리지 않으며 설정은 유지됩니다.
5. 창을 열면 "v…로 업데이트됨"이라는 메시지와 함께 해당 버전의 새로운 기능이 보입니다.

**설정 → 업데이트**에서 끌 수 있으며, 그곳에 **지금 확인** 버튼도 있습니다(트레이 아이콘 메뉴에도 있습니다). 직접 확인한 업데이트는 자동 업데이트를 꺼 두었더라도 설치됩니다.

## Riot 규정

Riot은 플레이어가 스스로는 알 수 없는 게임 정보를 제공하는 도구를 허용하지 않으며, 특히 랭크 게임에서 그렇습니다. Bronze Planner는 공식 로컬 API와 화면에 이미 보이는 정보만 사용합니다.
- **빌드, 스킬, 분당 CS**는 어느 빌드 사이트와 마찬가지로 공개 데이터이거나 내 데이터입니다.
- **골드 차이**는 각 상대를 볼 때 게임이 보여 주는 아이템만으로 계산하며, 점수판처럼 마지막으로 본 아이템을 기억합니다.
- Riot이 금지하는 것은 **하지 않습니다**. 스펠, 궁극기, 정글 타이머, MMR 추정, Riot이 숨기는 플레이어 정보 표시가 그것입니다. 랭크 게임의 챔피언 선택에서는 이름이 숨겨져 있으므로, 태그와 프리메이드는 게임이 이미 보여 주는 로딩 화면에서만 표시됩니다.
- **게임 수락**은 클라이언트의 알림에 응답할 뿐이며 기본값은 꺼짐입니다.

그래도 Riot이 골드 차이(팀 골드 차이 포함)를 명시적으로 승인한 것은 아니므로 **랭크 게임에서는 표시하지 않습니다.** 클라이언트가 알려 주는 큐로 판단하며, 큐를 알 수 없으면 마찬가지로 표시하지 않습니다. 랭크 게임에서도 보고 싶다면 **설정 → 게임 중 → 랭크 게임에서도**에서 켜세요. 책임은 본인에게 있습니다. 일반, 칼바람 나락 등 다른 큐에서는 항상 작동합니다.

## 개인정보 보호와 보안

다음 서비스에만 연결하며, 항상 HTTPS를 사용합니다.

| 대상 | 용도 | 시점 |
|---|---|---|
| `127.0.0.1` (LCU 및 2999번 포트) | 클라이언트와 게임 | 롤이 실행 중일 때 |
| `mcp-api.op.gg` | 빌드, 티어, 전적 | 챔피언 선택 중, 그리고 프로필 검색 시 |
| `raw.communitydragon.org` | 룬, 아이템, 챔피언의 아이콘과 이름 | 클라이언트가 꺼져 있을 때만. 켜져 있으면 클라이언트에서 직접 읽습니다 |
| `amitilted.com` | 티어별 CS 표 | 7일마다(조정 가능, 0 = 사용 안 함) |
| `api.github.com` 및 `github.com` | Bronze Planner 새 버전 확인 및 다운로드 | 실행 시 및 하루에 한 번(끌 수 있음) |

- LP 기록(`lp.json`)과 설정은 내 컴퓨터에만 저장됩니다.
- 텔레메트리, 계정, API 키가 없습니다. 비밀번호를 저장하지 않습니다. LCU의 비밀번호는 클라이언트가 세션마다 생성하며, `lockfile`에서 읽어 `127.0.0.1`에만 사용합니다.
- 클라이언트의 자체 서명 인증서는 `127.0.0.1`에 대해서만 허용합니다. 외부 연결은 TLS를 정상적으로 검증하며, 로컬 연결은 리디렉션을 따라가지 않습니다.
- 공개 전에 코드에 대한 보안 감사를 진행했으며, CI는 변경이 있을 때마다 `cargo audit`와 `clippy -D warnings`를 실행합니다.

## 데이터 출처

- **빌드, 프로필, 전적:** [OP.GG](https://op.gg), 공개 MCP 서버를 통해 가져옵니다.
- **아이콘:** 롤 클라이언트와 [CommunityDragon](https://communitydragon.org).
- **티어 및 역할별 기준 분당 CS:** [amitilted.com — CS per minute by rank](https://amitilted.com/stats/cs-per-minute). 북미 솔로/듀오 게임을 Riot 공식 API로 계산한 데이터입니다.
  - 프로그램에 표의 사본(패치 25.24–26.20)이 포함되어 있으며, X일마다 해당 페이지에서 갱신합니다(설정에서 조정 가능).
  - 선택한 티어의 "일반적인 플레이어"(중앙값)와 비교합니다.

## 제작자

**Andoni Rueda**가 만들었습니다([@AndoniRueda](https://github.com/AndoniRueda)).

## 라이선스

[MIT](LICENSE) © 2026 Andoni Rueda.

<sub>Bronze Planner는 Riot Games의 보증을 받지 않았으며, Riot Games 또는 Riot Games 자산의 제작이나 관리에 공식적으로 관여하는 누구의 견해도 반영하지 않습니다. Riot Games 및 모든 관련 자산은 Riot Games, Inc.의 상표 또는 등록 상표입니다. OP.GG, U.GG, amitilted.com은 각 소유자의 자산이며, Bronze Planner는 이들과 제휴 관계가 없습니다.</sub>
