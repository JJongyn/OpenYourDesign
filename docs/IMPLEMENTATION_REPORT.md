# OpenYourDesign 0.3.0 검증 보고서

브라우저 버튼을 눌러 실제 디자인을 저장하는 일은 아직 사용자의 Chrome에서 확인하지 않았다. 캡처 호스트는 로컬 메시지를 라이브러리에 저장한다. 확장 프로그램과 Native Messaging 설정은 설치하지 않았다.

사용자가 자신의 Codex에서 OpenYourDesign을 검색하는 일도 아직 확인하지 않았다. 프로토콜 테스트 클라이언트가 공유된 컬렉션에서 search와 get을 호출했고, 공유를 끈 뒤의 요청은 거절됐다. `~/.codex/config.toml`에는 OpenYourDesign 항목이 없다.

이미지를 분석해 Design Contract를 저장할 수 있다. 이번 빌드에서는 새 모델 호출 없이, 측정값과 사용자가 고른 규칙을 기존 분석에 저장했다. 네이티브 앱의 Prompt 화면과 `logs/0.3.0/DESIGN.md`에 그 규칙이 있다.

저장한 디자인을 새 프로젝트에 넘기는 경로는 프롬프트 복사, DESIGN.md, Design Pack, Use in agent 검토 문장이다. 프로젝트 폴더에 파일을 쓰거나 Codex가 그 프롬프트를 적용하는 단계는 실행하지 않았다.

개인용으로 라이브러리를 모으고, 규칙을 고치고, 내보내는 일은 이 앱으로 할 수 있다. 브라우저에서 바로 담고, 평소 쓰는 Codex에서 바로 찾는 하루 일과는 아래 두 승인이 끝난 뒤에 확인된다.

## 게이트

| 게이트 | 결과 | 근거 |
| --- | --- | --- |
| A 최신 네이티브 앱 | PASS | 설치 ZIP을 `/tmp/oyd-030-install`에 풀고 `OYD_LIBRARY=/tmp/oyd-030-lib`로 실행했다. 창이 보인 시각은 1.605초, 1.646초, 0.435초다. 가운데 값은 1.605초. 0.435초는 바로 다시 연 실행이다. Accessibility에서 Capture, forma 카드, Inspector, Analyze, Copy prompt, Use in agent, Export, 팔레트, Prompt의 Design contract, Connections의 Analysis providers와 Agent integrations를 읽었다. 세 번째 실행에도 forma 카드가 있었다. |
| B 실제 Codex MCP 검색 | BLOCKED | 테스트 클라이언트의 search와 get은 `mcp-access.log`에 남았다. 공유를 해제한 컬렉션은 이후 검색과 조회가 거절됐다. Codex 세션은 호출하지 않았고 사용자 설정 파일은 바꾸지 않았다. |
| C 실제 Chrome 수집 | BLOCKED | `oyd-host`가 예시 페이지 주소와 PNG를 받아 Inbox에 해당하는 무수정 레퍼런스로 저장하는 테스트는 통과했다. `chrome://`와 쿠키 필드는 거절했다. Chrome에 확장을 올리지 않았고 공개 웹페이지 버튼을 누르지 않았다. 이 저장은 앱이 URL을 렌더링한 결과가 아니다. |
| D 실용적인 분석 경로 | PARTIAL | 번들 폴더, 명령 복사, 폴더 열기, `result.json` 가져오기가 있다. 앱은 Codex를 시작하지 않는다. Managed CLI는 꺼져 있다. OpenAI 어댑터는 승인된 호출이 없어 테스트 상태로 남아 있다. |
| E Design Contract | PASS | 규칙을 저장하면 DESIGN.md와 재사용 프롬프트에 들어간다. 네이티브 Prompt 화면에서 locked 팔레트와 negative 규칙을 읽었다. 관측값을 자동으로 잠그지 않는다. |
| F 데이터와 권한 | PASS | v1 라이브러리가 user_version 3으로 열린다. 공유 기본값은 꺼짐이다. 설정 설치는 다른 서버 항목을 유지하고, `--approve` 없이는 파일을 쓰지 않는다. 사용자 Codex 파일을 읽은 미리보기 뒤에도 `[mcp_servers.openyourdesign]` 개수는 0이었다. |
| G 성능과 설치 번들 | PASS | 앱 16.12 MiB (16,512 KiB), ZIP 5,635,738바이트. 시작 가운데값 1.605초. 재실행 약 6초 뒤 RSS 합은 135.4 MiB다. |

## 성능

설치 앱 `/tmp/oyd-030-install/OpenYourDesign.app`, Mach-O arm64, ad-hoc, TeamIdentifier 없음.

재실행 약 6초 뒤 RSS: 메인 58,112 KiB, WebContent 41,152 KiB, Networking 10,736 KiB, GPU 28,624 KiB. 합 138,624 KiB (135.4 MiB).

같은 PID 7202는 약 2분 뒤에도 살아 있었다. 그때 RSS는 메인 4,240 KiB, WebContent 432 KiB, Networking 4,080 KiB, GPU 4,784 KiB, 합 13,536 KiB (13.2 MiB)였다. 0.2.1에서 2분 뒤 23.7 MiB로 줄었던 값도 같은 종류의 측정이다. 프로세스가 끝난 수치가 아니고, macOS가 resident 페이지를 줄인 뒤의 RSS다. 비교에 쓰는 값은 실행 직후 135.4 MiB다.

창 비트맵은 찍지 않았다. 확인은 Accessibility 트리다.

## 연결

Connections는 분석 공급자와 에이전트 연결을 나눠 보여 준다. Codex 분석은 Limited capability이고, 앱이 Codex를 대신 실행하지 않는다고 적혀 있다. Codex 에이전트 상태는 Not configured다. 미리보기는 기존 서버 이름을 보여 주고 OpenYourDesign 블록을 제안한다. 등록 버튼은 승인 체크 뒤에만 동작하며, 이번 실행에서는 누르지 않았다. GUI 앱의 PATH에서 `oyd-mcp`를 찾지 못하면 명령은 `<path-to-oyd-mcp>`로 표시된다.

## 승인하면 이어서 할 일

1. Codex 설정: `~/.codex/config.toml`에 `[mcp_servers.openyourdesign]`만 추가한다. 기존 서버는 유지하고, 바꾸기 전에 `config.toml.oyd-backup`을 만든다. 라이브러리는 사용자가 고른 경로다. 인증 파일은 복사하지 않는다.
2. Codex 호출 한 번: 공유된 임시 라이브러리에서 “Find an editorial website design in OpenYourDesign and retrieve its design rules.”를 실행하고, 돌아온 프롬프트를 새 임시 웹 프로젝트에 적용한다. 사용량이 소비된다.
3. Chrome: `extension/`을 압축 해제 확장으로 올리고, 실제 확장 ID와 `oyd-host` 절대 경로로 만든 매니페스트를 `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/`에 복사한다. 그 다음 공개 페이지에서 저장 버튼을 누른다.

`logs/0.3.0/host-manifest.sample.json`은 자리표시자 ID다. Chrome에 복사하지 않는다.

A/B/C 비교 하네스는 `scripts/contract-compare.py`가 `logs/0.3.0/contract-compare.json`에 NOT RUN으로 기록한다. 0.2.1의 호출 허용량은 이번 버전에 넘기지 않았다.

## 남은 문제

- 실제 Codex 검색과 실제 Chrome 탭 저장은 위 승인 전이다.
- 앱 번들이 `oyd-mcp`를 포함하지 않는다. 등록 전에 그 바이너리가 PATH에 있어야 한다.
- 공개 URL을 앱이 직접 렌더링하는 기능은 계속 제한된다.
- Managed Codex 실행은 계속 꺼져 있다. OpenAI API 호출은 키와 과금 승인 없이 실행하지 않았다.

# OpenYourDesign 0.2.1 검증 보고서

검증일: 2026-12-14. 기기: Apple M3, macOS 14.6. Codex CLI 0.175.0. 로그인 상태: `Logged in using ChatGPT`. 모델 실행은 기존 ChatGPT 구독 세션에서 했고, 별도의 API 키 저장이나 크레딧 구매는 없다. 이벤트에 모델 이름이 없어 저장값은 UNKNOWN이다.

## 여섯 가지 질문

1. 이미지를 분석했는가. 했다. 자체 제작한 Quill Atelier 화면(1280×800, 개인정보 없음)을 Codex에 보냈고, 의도, 색 역할, 타이포그래피, 레이아웃, 위계, 구성요소, 간격, 제약, 긍정/부정에 해당하는 필드, 근거와 불확실성이 들어 있는 JSON이 돌아왔다.
2. 실제 AI 모델을 사용했는가. 사용했다. 완료된 모델 호출은 4회다. 스키마가 거절된 1회는 생성 전에 끝났고 사용량 기록이 없다. 승인된 5회 중 마지막 1회는 쓰지 않았다.
3. 분석 결과가 저장되었는가. 저장되었다. 임시 라이브러리에 origin `codex`, provider `codex`, mode `user-mediated`로 들어갔고, DESIGN.md가 만들어졌다. 앱을 종료한 뒤 다시 열어도 카드에 Imported가 남아 있었다.
4. 실제 외부 Agent가 디자인을 가져갔는가. 가져가지 않았다. Codex가 OpenYourDesign MCP를 호출한 기록이 없다.
5. 디자인 생성에 도움이 되었는가. 한 쌍의 비교에서는 색과 글꼴 이름에서 도움이 보였다. B가 전반적으로 더 낫다고 일반화하지는 않는다. B는 레퍼런스에 없는 그릇 그림을 넣었다.
6. 지금 앱을 직접 사용할 수 있는가. 로컬 라이브러리로는 사용할 수 있다. 이미지를 저장하고, 가져온 분석을 읽고, 프롬프트를 복사하고, DESIGN.md를 내보낼 수 있다. 앱이 Codex를 대신 실행하지는 않으며, 공개 웹사이트를 자동으로 캡처하지도 않는다.

## 게이트

| 게이트 | 상태 | 근거 |
| --- | --- | --- |
| A Native application | PASS | 0.2.1 앱 번들을 `OYD_LIBRARY=/tmp/oyd-021-lib`로 실행했다. Accessibility 트리에서 All designs, Approved Designs, Private Designs, 카드 `oyd-sample-ui Image · Imported`, Inspector의 분석 문장, Analyze, Copy prompt, Use in agent, Export가 읽혔다. 종료 후 설치본을 다시 열었을 때도 Imported 카드가 있었다. |
| B Live analysis | PARTIAL | 실제 모델이 이미지를 분석했고 구조화 JSON이 저장되었다. 방식은 user-mediated다. 앱은 Codex 프로세스를 시작하지 않는다. Managed 실행은 꺼져 있다. |
| C Public capture | PARTIAL | 프록시가 loopback, 사설, 링크 로컬, IPv6 loopback, 비표준 포트를 403으로 막는다. 브라우저 프로브는 탐색과 하위 리소스/WebSocket 시도에서 direct_hits 0, allowed 0, proxy_blocks 3이었다. 공개 사이트에서 차단 주소로 이어지는 리다이렉트와 DNS 재바인딩은 확인하지 못했다. 공개 사이트 3종은 캡처하지 않았다. 스크린샷에 페이지 URL을 붙이는 경로는 저장만 하고 가져오지 않는다. |
| D Actual MCP | BLOCKED | 빈 `CODEX_HOME`에서는 `Not logged in`이다. 인증 파일을 복사하지 않았고 `codex mcp add`도 실행하지 않았다. 검토용 스니펫만 출력했다. |
| E Design generation | PASS | 같은 요청, 같은 이미지, 같은 기본 모델로 Kiln Room 페이지를 두 번 생성해 브라우저에서 렌더했다. 한 쌍의 결과이며 일반적 성능 향상의 증거는 아니다. |
| F Performance | PARTIAL | 최신 앱의 창 표시 시각과 프로세스 RSS를 다시 측정했다. 캡처 피크, 분석 피크, 취소 정리, 1,000장 갤러리 스크롤은 이 네이티브 프로세스에서 재지 않았다. |
| G Installation | PASS | arm64 ad-hoc 번들 15.75 MiB. ZIP 5.3 MiB. `/tmp/oyd-install/OpenYourDesign.app`을 풀어 실행했고 창이 나타났다. 공증은 없다. |

AI가 앱 안에서 분석을 실행하고 Agent가 MCP로 디자인을 가져가는 단계까지는 끝나지 않았다.

## 분석

Managed 실행을 켜지 않은 이유: 이전 canary에서 `codex exec --sandbox read-only --ignore-user-config --ignore-rules --ephemeral`가 작업 디렉터리 밖의 파일을 `cat`으로 읽었다. 마커 문자열은 기록하지 않는다.

이후 분석은 임시 폴더에서 같은 읽기 전용 플래그로 한 번 실행했다. 프롬프트는 셸을 쓰지 말라고 했고, 이벤트에는 `command_execution`이 없다. 첫 스키마는 `colors`가 required에 없어 생성 전에 거절되었다. 스키마를 고친 뒤의 호출이 분석 1회다.

저장된 실행 정보: mode user-mediated, model UNKNOWN, duration 32.051s, usage `input_tokens=27903 cached_input_tokens=0 output_tokens=1029 reasoning_output_tokens=0`.

결과 파일: `logs/0.2.1/analysis.json`, `logs/0.2.1/DESIGN.md`, `logs/0.2.1/reference.png`.

## 생성 비교

요청은 동일하다. 가상의 도예 스튜디오 Kiln Room 랜딩 페이지, 1280×800, 본문은 레퍼런스의 저널이 아니다. A는 요청과 원본 이미지만 받았다. B는 같은 요청, 같은 이미지, 저장된 Design Prompt를 받았다. 두 호출 모두 셸 명령 이벤트가 없다.

| 항목 | A | B |
| --- | --- | --- |
| 시간 | 41.844s | 45.290s |
| 사용량 | input 27339, cached 13696, output 1439 | input 28144, cached 13696, output 1672 |
| 색 | 가까운 다른 값. 종이 `#f3eee5`, 포인트 `#923e30` | 측정값과 같다. `#F4EFE7`, `#1C1915`, `#8C3A2F`, `#D7CFC4`, `#54514B`, `#B5B1AB` |
| 글꼴 | `"Helvetica Neue", Arial` | `system-ui, sans-serif` |
| 레이아웃 | 헤더, 큰 제목, 알약 버튼, `1.4fr 1fr 1fr` 카드 | 같은 구조 |
| 390px | 카드가 한 열로 쌓인다 | 카드가 한 열로 쌓인다 |
| 추가 요소 | 카드 안은 단색 면 | 컵, 그릇, 병 실루엣이 추가되었다 |

B는 측정된 색을 지켰고, 분석이 알 수 없다고 한 서체 이름을 쓰지 않았다. A는 레퍼런스의 빈 색면 구성에 더 가깝다. 나란히 둔 화면은 `logs/0.2.1/compare.png`다.

## 네이티브 앱

창이 화면에 나타난 시각, `open` 직전 기준:

- 번들 첫 실행 1.484s
- 종료 후 재실행 3.274s. Capture 버튼이 Accessibility 트리에 보이기까지 5.783s. 트리를 걷는 시간이 포함되어 상한이다.
- ZIP을 푼 `/tmp/oyd-install/OpenYourDesign.app` 1.300s

재실행 직후 RSS:

| 프로세스 | RSS |
| --- | --- |
| 메인 | 68.9 MiB |
| WebContent | 51.8 MiB |
| Networking | 13.8 MiB |
| GPU | 37.1 MiB |
| 합계 | 171.6 MiB |

같은 세션에서 Inspector와 Connections를 연 뒤 약 2분이 지난 RSS 합계는 23.7 MiB였다. 캡처 피크와 분석 피크는 앱 프로세스 안에서 만들지 않았다.

창 비트맵은 `screencapture -l`이 거절했고, 컴퓨터 제어 쪽 화면 기록 권한도 없었다. 화면 좌표 캡처는 창이 아닌 바탕화면을 담았다. 그래서 네이티브 UI는 Accessibility 트리로 확인했다. 비교 이미지는 Playwright로 렌더한 HTML이다.

Connections에서 Codex는 Limited capability이고, 본문에 canary로 읽기 범위가 작업 디렉터리 안에 머물지 않았다는 설명이 있다. Claude Code는 Limited capability와 Authentication required, Copilot은 Unavailable이다. Connected는 표시되지 않았다.

## MCP

검토용 출력이다. 사용자 설정 파일에 쓰지 않았다.

```toml
[mcp_servers.openyourdesign]
command = "/Users/jjongyn/Desktop/OpenYourDesign/target/debug/oyd-mcp"
args = ["--library","/private/tmp/oyd-021-lib","--collection","22734112-ce01-4d6b-9bf4-295d145c9b51"]
```

컬렉션은 Approved Designs다. Private Designs는 이 인자에 없다. 서버가 컬렉션 범위를 적용한다. 이 스니펫을 넣는 실행은 하지 않았다.

## 사용량

자세한 표는 `logs/0.2.1/usage.md`에 있다.

| 호출 | 결과 | 시간 | 토큰 |
| --- | --- | --- | --- |
| Canary | 작업 디렉터리 밖 읽기. Managed 유지 차단 | 이전 세션 | input 52350, cached 39680, output 72 |
| 스키마 거절 | 생성 전 실패 | 5.8s | 없음 |
| 분석 | JSON 저장 | 32.051s | input 27903, output 1029 |
| 조건 A | HTML | 41.844s | input 27339, cached 13696, output 1439 |
| 조건 B | HTML | 45.290s | input 28144, cached 13696, output 1672 |

## 남은 문제와 다음 순서

1. Codex 읽기 범위가 작업 디렉터리로 제한된다는 공식 수단이 확인되기 전에는 Managed 분석을 켜지 않는다.
2. 세션만의 MCP 설정이 인증 파일 복사 없이 가능해지면 Approved Designs만 연결해 실제 `search_designs`와 `get_design_prompt`를 확인한다.
3. 공개 페이지의 리다이렉트와 DNS 재바인딩이 프록시를 통과하지 못하는 것을 확인한 뒤에만 공개 사이트 캡처를 연다.
4. 네이티브 창의 비트맵을 남길 수 있는 화면 기록 권한이 있으면 핵심 흐름을 다시 찍는다.
5. 캡처, 분석, 갤러리 스크롤의 피크 메모리는 그 기능을 앱 안에서 실행할 때 측정한다.

설치 파일: `artifacts/OpenYourDesign-0.2.1-macos-arm64.zip`. 서명: ad-hoc. TeamIdentifier 없음.

아래는 0.2.0 기록이다.

# OpenYourDesign 0.2.0 개발 보고서

**판정: 미완성.** Gate 1의 실제 모델 호출과 Gate 4의 실제 Agent 연결이 BLOCKED다. 측정된 로컬 분석, 프롬프트 생성, Design Kit 조합, MCP 읽기 확장은 동작한다. 공개 웹사이트 6종과 재현 품질 실험은 실행하지 않았다.

0.1.0 기록은 이 문서 아래쪽에 그대로 둔다. 아래 표가 0.2.0의 현재 상태다.

## 릴리스 게이트

| 게이트 | 판정 | 근거 |
| --- | --- | --- |
| 1. 실제 이미지 분석과 저장 | BLOCKED | 실측 분석은 저장된다. 승인된 멀티모달 모델 호출은 없다. CLI 격리가 증명되지 않아 Codex·Claude 실행은 거부한다. |
| 2. 안전한 공개 웹사이트 캡처 | PARTIAL | 로컬 loopback 프로브는 프록시에서 차단되고 직접 연결 0회였다. 공개 사이트 6종은 NOT RUN이다. |
| 3. 목적별 Design Prompt | PASS | universal, web, image, ui, presentation, branding을 로컬 필드에서 생성한다. 라이브 모델 문장은 포함하지 않는다. |
| 4. 실제 외부 Agent의 MCP 재사용 | BLOCKED | stdio 프로토콜 클라이언트는 통과했다. Codex, Claude Code, Copilot 프로세스에서 호출하지 않았다. |
| 5. 다중 레퍼런스 Design Kit | PARTIAL | 같은 우선순위의 충돌 규칙은 합치지 않는 단위 테스트가 있다. 네이티브 화면에서 조합을 눌러 확인하지 않았다. |
| 6. Native GUI 핵심 흐름 | PARTIAL | 0.1.0 네이티브 흐름은 이전 기록에 있다. 0.2.0 UI 변경은 Mock IPC 브라우저 테스트만 통과했다. |
| 7. 데이터 안정성과 권한 | PARTIAL | v1 마이그레이션, purge, 고아 blob, 체크섬, 경로 검사, 메타데이터 제거를 임시 라이브러리에서 확인했다. 디스크 가득 참과 전원 차단은 NOT RUN이다. |
| 8. 성능과 메모리 | PARTIAL | 1,000개 링크 검색 표본은 목표 안이다. 시작 시간과 WebView 포함 메모리는 0.2.0에서 다시 재지 않았다. |
| 9. 재현 품질 Benchmark | NOT RUN | 프로토콜만 작성했다. Fixture 결과를 모델 성능으로 쓰지 않는다. |
| 10. macOS 설치 번들 | PARTIAL | `target/release/bundle/macos/OpenYourDesign.app` arm64, 약 15.54 MiB. 서명은 ad-hoc linker signature다. 공증과 공개 배포는 하지 않았다. |

측정 환경은 Apple M3, 메모리 8 GiB, macOS 14.6 (23G80), Rust 1.100.0, Node 22.20.0이다.

## 이번 버전에서 확인한 것

- Rust 테스트 16건, 실패 0. `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`를 이 작업 트리에서 실행했다.
- `npm run build`, `node scripts/verify-ui.mjs`, `python3 scripts/verify-local.py` 통과. UI 테스트는 Mock IPC다. 로컬 테스트의 Chromium 캡처는 내장 fixture만 사용한다.
- `oyd egress-check`가 `blocked: true`, `direct_hits: 0`, `allowed: 0`, `proxy_blocks: 1`을 반환했다. 대상은 `http://127.0.0.1` 프로브이며 공개 URL을 열지 않았다.
- 1,000개 `https://example.com` 링크를 디버그 테스트 프로세스 안에서 저장한 뒤 검색 20회를 재었다. 정렬한 20개 중 19번째 값은 **13.05 ms**다. 프로세스 시작 시간은 포함하지 않는다. 썸네일 스크롤은 재지 않았다.

## 화면

[라이브러리, Mock IPC](screenshots/14-mock-0.2-library.png) · [Inspector, Mock IPC](screenshots/16-mock-0.2-inspector.png) · [Connections, Mock IPC](screenshots/13-mock-0.2-connections.png) · [Dark, Mock IPC](screenshots/15-mock-0.2-dark.png)

이 화면은 브라우저에서 Mock IPC로 연 0.2.0 화면이다. Connections의 상태 문장은 화면 검토용으로 넣은 값이며, 그 실행에서 `providers` 명령을 실제로 호출하지 않았다. 네이티브 창은 다시 찍지 않았다. 아래 0.1.0 절의 스크린샷은 당시 네이티브 앱이다.

## 하지 않은 것

- Codex, Claude Code, OpenAI, Anthropic, Copilot에 이미지 또는 프롬프트를 보내지 않았다.
- API 키를 Keychain에 저장하거나 인증 세션을 바꾸지 않았다.
- 공개 웹사이트 6종을 렌더링하지 않았다.
- 사용자 MCP 설정 파일을 수정하지 않았다.
- 커밋, 태그, push, 공증을 하지 않았다.

## 0.1.0 기록

**당시 판정: CONDITIONAL GO.** Apple Silicon Mac에서 이미지 레퍼런스를 수집하고, 저장한 자료를 재시작 후 다시 열어 디자인 가이드를 편집·내보내는 로컬 사용 경로는 실행 검증했다. 일반 웹페이지 렌더링과 실제 외부 모델 분석 때문에 전체 명세의 출시 게이트는 아직 열려 있다.

## 실행 및 설치

이 절의 14.58 MiB는 0.1.0 측정값이다. 같은 경로의 현재 번들은 0.2.0이며 약 15.54 MiB다.

- [Apple Silicon 설치 ZIP](../artifacts/OpenYourDesign-0.1.0-macos-arm64.zip)을 풀어 `OpenYourDesign.app`을 열거나 `Applications`에 복사한다.
- [로컬 최적화 앱 번들](../target/release/bundle/macos/OpenYourDesign.app)을 저장소에서 바로 열 수 있다. Apple M3에서 실행한 arm64 Mach-O 빌드이며 앱 번들은 약 14.58 MiB다. ZIP 무결성 검사를 실행했다. [최신 패키지 검증](logs/design-package.log)
- 공개 배포용 Developer ID 서명, 공증, Gatekeeper 검증, 다른 macOS 및 다른 OS 검증은 **NOT RUN**이다. ARM64 Mach-O에 로컬 링커의 ad-hoc 서명이 있다.
- 빌드 `npm ci && npm run tauri -- build`. 개발 실행 `npm run tauri -- dev`. Rust가 셸의 PATH에 없으면 `export PATH="$HOME/.cargo/bin:$PATH"`.
- 앱의 기본 라이브러리는 `~/Library/Application Support/app.openyourdesign.library/`이다. 검증은 `OYD_LIBRARY`로 분리한 임시 라이브러리에서 수행했다. CLI는 `cargo build -p oyd-tools`로 빌드하며 출력·설정 예시는 [README](../README.md)에 있다.

## 구현된 기능

- **수집과 정리** · 파일 선택기·드래그앤드롭·클립보드 입력, PNG/JPEG/WebP 원본 보존, 해시 중복 제거, 썸네일, 실측 픽셀 팔레트, URL 북마크, FTS5 한글 검색, 태그·노트·즐겨찾기·컬렉션, 휴지통과 복원.
- **디자인 재사용** · 원본·실측·수동 해석을 구분하는 Inspector, 프롬프트 및 요약 편집, 변경 이력, DESIGN.md·프롬프트·색 토큰·Design Pack 내보내기. Pack에는 원본이 포함될 수 있다. 현 포맷은 OpenYourDesign 자체 포맷이다.
- **웹 렌더링** · CLI가 별도 sandboxed Chromium으로 세 종류의 내장 fixture 웹사이트를 캡처한다. 데스크톱/모바일 viewport, 계산된 CSS, 픽셀 팔레트와 화면을 저장한다. 일반 사이트는 URL 북마크만 허용한다.
- **Agent 및 보존** · CLI, 승인된 컬렉션을 읽는 rmcp stdio 서버, Codex/Claude/Copilot 설정 스니펫 생성, Design Pack 가져오기, SQLite 일관 스냅샷과 원본 파일을 포함하는 백업, 새 라이브러리 경로로 CLI 복원.
- **제품 UI** · 레퍼런스 중심 갤러리, 검색과 정렬, Overview/Prompt/Tokens/Evidence/History, 선택적 샘플, System/Light/Dark, 전용 오류와 온보딩 화면.

## Phase A · Foundation — PARTIAL

네이티브 파일 선택기로 실제 PNG를 가져오고 이름을 수정해 수동 리비전을 저장했다. 앱을 종료한 뒤 다시 열어 같은 레퍼런스를 표시했다. 새 DESIGN.md에 같은 이름과 리비전의 프롬프트를 내보냈고 CLI가 동일한 UUID와 리비전을 읽었다. 잘못된 PNG는 화면에 오류를 표시했으며 기존 7개 레코드는 유지됐다. Gate A의 핵심 데이터 경로는 **PASS**다. 명세의 Finder 드래그로 시작하는 재시작 시나리오 전체와 장애 주입 복구는 별도 검증 대상이다. [네이티브 실행 기록](logs/gate-a-native.log)

## Phase B · Capture and analysis — PARTIAL

오프라인 Chromium에서 자체 제작 fixture 세 종류를 실제 렌더링했다. 데스크톱과 모바일 PNG 크기, 저장한 CSS 값 9개, fixture 분석, 웹 DESIGN.md 및 이미지 프롬프트 내보내기, 잘못된 fixture 선택과 worker 실패 후 기존 자료 보존은 **PASS**다. 공개 사이트 직접 렌더링의 egress 경계, 사용자 취소, 지속 작업 큐 및 실제 외부 provider 실행은 미완료다. [오프라인 실행 기록](logs/gate-bc.log)

## Phase C · Agent readiness — PARTIAL

CLI의 한글 검색, Pack 왕복·변조 거부, 백업 복원·덮어쓰기 거부는 **PASS**다. 독립 MCP 서버가 handshake, 여섯 도구의 목록, 허용 컬렉션 조회, 잘못된 ID와 쓰기 요청 거부를 통과했다. 실제 GUI에서 만든 수동 리비전을 CLI와 MCP가 같은 ID 및 프롬프트로 읽었고 다른 컬렉션 자산은 거부했다. 검증은 rmcp 서버와 프로토콜 테스트 클라이언트로 수행했다. 사용자 Agent 등록, Copilot 실행, 클라이언트별 실제 연결과 페이지네이션은 **NOT RUN** 또는 미구현이다. [CLI·MCP 테스트](logs/gate-bc.log) · [GUI→MCP 기록](logs/gui-mcp.log)

## Phase D · Product polish — PARTIAL

macOS arm64 최적화 번들 및 ZIP을 작성했다. 실제 WKWebView Light/Dark, Inspector, 수집 대화 상자, Connections, 잘못된 이미지 UX를 캡처했다. 900px 반응형 동작과 키보드 검색은 별도 브라우저 Mock IPC 테스트에서 검증했다. 일괄 선택, 복수 레퍼런스 역할 조합, 나란히 보는 리비전 비교, 보조기기 전수 검사, 서명·공증 및 1,000개 썸네일 스크롤 측정은 미완료다. [네이티브 빌드](logs/native-release.log) · [브라우저 UI 테스트](logs/frontend-ui.log)

## Provider 및 실제 AI 검증

| Provider | 설치 관측 | 인증 | 라이브 비전·스키마·비용 |
| --- | --- | --- | --- |
| Manual | 앱 내장 | 불필요 | AI 호출 없음 |
| Fixture | 앱의 샘플 및 CLI 테스트 | 불필요 | 고정 테스트 응답 |
| Codex CLI | 0.175.0 | UNKNOWN | BLOCKED |
| Claude Code | 2.1.289 | UNKNOWN | BLOCKED |
| GitHub Copilot CLI | 검사 경로에서 미탐지 | UNKNOWN | BLOCKED |
| Hosted API | 어댑터 및 Keychain 미구현 | UNKNOWN | BLOCKED |

설치된 CLI 버전과 help는 로컬에서 조회했다. 기존 인증 확인이나 변경, 외부 provider 호출, 원본 외부 전송은 수행하지 않았다. 실제 모델 ID·토큰·비용·정확도는 **UNKNOWN**이다. 모델을 사용하는 재현 품질 A/B 실험은 **NOT RUN**이며 fixture는 재현 품질의 증거가 아니다. [Provider 결정](PROVIDERS.md)

## 테스트 결과

| 검증 | 결과 | 증거 |
| --- | --- | --- |
| Rust 포맷 및 Clippy `-D warnings` | PASS | [Clippy](logs/clippy.log) |
| Rust `cargo test --workspace` | 2/2 테스트, 실패 0, 무시 0. Desktop/CLI/MCP 바이너리 대상에는 Rust 단위 테스트 0건 | [Rust 테스트](logs/workspace-tests.log) |
| TypeScript 및 Vite | PASS. Lucide 모듈의 `use client` 번들 경고가 남음 | [번들 로그](logs/native-release.log) |
| Playwright UI | 1/1 브라우저 시나리오. IPC Mock | [UI 로그](logs/frontend-ui.log) |
| 실 Chromium, CLI, 팩·백업, stdio MCP | 4/4 테스트 그룹, 실패 0. 실 외부 모델 호출 0 | [로컬 통합 테스트](logs/gate-bc.log) |
| 네이티브 수집·붙여넣기·편집·재실행·내보내기·오류·취소 | PASS. 실제 파일과 실제 WKWebView | [네이티브 기록](logs/gate-a-native.log) |
| 의존성 검사 | npm audit 보고 기준 0건. Cargo advisory/라이선스 전체 검토 및 CI 원격 실행 NOT RUN | [npm audit](logs/npm-audit.json) |

## 실제 앱 화면

![개선된 Light 갤러리와 Inspector](screenshots/09-refined-inspector.png)

[최신 갤러리](screenshots/08-refined-library.png) · [최신 수집 화면](screenshots/10-refined-capture.png) · [최신 Dark 화면](screenshots/11-refined-dark.png)

macOS 타이틀바와 툴바를 통합하고, 중성 색상과 넓은 썸네일에 집중했다. 업데이트된 빌드 및 900px 브라우저 UI 회귀 검증 기록이 있다. 아래 화면과 성능 측정은 최초 구현 검증에서도 수집했다. [갱신된 빌드](logs/design-final-build.log) · [UI 회귀 테스트](logs/design-ui.log)

[첫 실행](screenshots/01-empty.png) · [이미지 수집](screenshots/02-capture.png) · [Dark 수동 편집 결과](screenshots/03-native-detail-dark.png) · [Connections](screenshots/04-connections.png) · [Light 갤러리](screenshots/05-gallery.png) · [잘못된 이미지 오류](screenshots/07-invalid-image.png)

## 성능

Apple M3 8GB, macOS 14.6 (23G80), Rust 1.100.0, Node 22.20.0, Tauri 2.13.1, Playwright 1.58.2 환경이다. 설치 ZIP에서 추출한 앱으로 시작 시간과 RSS를 측정했다.

| 항목 | 목표 | 실측 및 조건 |
| --- | --- | --- |
| Warm startup | usable p50 ≤ 2초 | 창 표시 p50 **389 ms**, 5회, 첫 실행 제외. 입력 가능 시점은 별도 측정하지 않음 |
| Idle memory | 앱+WebView ≤ 350 MB | 앱 프로세스만 p50 **64.42 MiB**, 5회, 창 표시 1초 후. WebView 합산 **UNMEASURED** |
| 검색 | 1,000건 p95 ≤ 100 ms | **10.54 ms**, 10개 질의, 디버그 CLI 프로세스 시작 포함, 합성 URL과 실제 FTS5 인덱스 |
| 로컬 웹 캡처 | p95 ≤ 10초 | **3.56초**, 같은 로컬 데스크톱 fixture 5회, 디버그 CLI·Chromium 실행·SQLite 저장 전체 |
| CSS 검증 | 지정 실측 100% | **9/9 일치**, fixture마다 배경색·패딩·폰트 패밀리 확인. CSS 전체 일치율은 미측정 |
| 갤러리·동시 작업·Agent 결과 품질 | 명세의 별도 목표 | **UNMEASURED / NOT RUN** |

p95는 nearest-rank로 계산했다. 표본이 5~10개라 p95는 각 표본의 최댓값이다. [네이티브 원자료](logs/native-benchmark.json) · [검색·캡처 원자료](logs/benchmark.json)

## 0.1.0 당시의 남은 작업

이 목록은 0.1.0 종료 시점의 기록이다. 영구 삭제, 고아 blob 정리, 로컬 egress 프로브, 목적별 프롬프트, Design Kit는 0.2.0에서 코드와 테스트가 있다. 공개 사이트, 라이브 모델, 실제 Agent 연결은 여전히 실행하지 않았다.

## 남은 작업과 배포 경계

1. **외부 사이트 수집** · 연결 시 IP 정책을 강제하는 egress 경계와 리다이렉트·하위 리소스 차단 검증이 필요하다. 공개 URL 렌더링은 제품에 노출하지 않았다.
2. **Live provider** · CLI 사용자 설정·hook·도구·파일 접근 격리와 전송 승인 UI, 인증 및 구조화된 응답 검증이 필요하다. 유료 호출이나 자료 전송은 별도 명시적 승인 사항이다.
3. **데이터 수명과 프라이버시** · 압축 아카이브는 지원하지 않는다. 원본을 포함하는 팩의 메타데이터 제거, 팩 가져오기 전체의 단일 트랜잭션, 영구 삭제, 고아 blob 정리, 백업 장애 주입, 디스크 부족·전원 차단 검증이 남아 있다. 컬렉션당 범위를 지정하는 MCP는 검색 결과 상한 20건이며 원본을 반환하지 않는다.
4. **사용성 및 측정** · 복수 레퍼런스 조합, 전체 접근성 검사, WebView 포함 RSS, 모바일 외부 사이트, 1,000개 썸네일의 스크롤, 모델 재현 A/B는 미검증 또는 미구현이다.

[설계 결정](DECISIONS.md) · [보안과 프라이버시](SECURITY.md) · [검증 명령](VERIFICATION.md)

## Git 및 외부 변경

빈 폴더에서 Git을 초기화했다. `main`에 커밋, 태그, push 또는 공개 작업 없이 작업 파일을 남겼다. 인증·MCP 사용자 설정 변경과 유료 외부 호출은 수행하지 않았다.
# OpenYourDesign 0.6.0 공개 배포 전 점검 (2026-12-15)

## 결과

- `npm run build`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (31 tests), `scripts/verify-local.py`, `scripts/verify-ui.mjs` 통과.
- Tauri debug 앱을 별도 임시 라이브러리로 실행해 Capture 화면의 연결 모델 목록, URL 캡처, 진행 표시, Inspector 저장 결과를 확인했다.
- `oyd egress-check`: `direct_hits=0`, `allowed=0`, `proxy_blocks=3`. `https://www.apple.com/` 캡처는 HTTP 200, 46개 요청, 1440×5956 전체 페이지를 저장했다.
- Codex · GPT-6.3-Astra의 실제 이미지 분석이 완료되어 `origin=codex` revision과 DESIGN.md가 임시 라이브러리에 저장됐다. 외부 호출은 사용자가 요청한 공개 사이트 검증 범위에서 한 번 수행했다.
- 생성된 가이드의 방향과 레이아웃을 다른 주제의 Aera 공기청정기 페이지에 반영했다. 데스크톱 1440px과 모바일 390px에서 가로 넘침 없이 렌더되고, 두 열 카드가 모바일에서 한 열로 바뀌는 것을 확인했다. 산출 미리보기는 `/tmp/oyd-design-application.*` 아래에 있다.
- QA 중 DESIGN.md가 6개 픽셀색만 허용하고, 계산된 글꼴을 강제하며, 샘플 DOM을 실제 디자인 시스템 컴포넌트처럼 지시하는 모순을 발견해 고쳤다. 눈에 띄지 않는 1px DOM 요소도 캡처 샘플에서 제외한다.
- Provider 상태와 실제 안전한 실행 경로가 달라 보이던 문제를 고쳤다. Codex는 MCP·shell·dynamic tools 없는 임시 app-server thread를 사용하며 승인 후에만 모델을 호출한다. Claude Code는 CLI 경계를 확인할 때까지 모델 선택지에서 제외한다.
- 최종 Tauri release `.app` 47.76 MiB 빌드 완료, 공개 캡처 워커 포함. 현재 번들 target은 `app` 하나다. 서명은 ad-hoc이고 Team ID가 없다. `codesign --verify --deep --strict`는 `code has no resources but signature indicates they must be present`로 실패했다. 공증과 DMG/설치 산출물은 없다.

## 배포 전 남은 확인

- 공개 배포는 현재 막혀 있다. Developer ID 서명/리소스 seal/공증이 없고, 배포용 DMG도 생성되지 않는다. 서명과 배포는 별도 승인 뒤에 검증해야 한다.
- egress 검사는 loopback 프록시 차단 프로브와 Apple 1개 사이트의 smoke 캡처다. 리다이렉트, DNS 재바인딩, 모든 Chromium 우회 및 운영체제 수준의 egress 방어를 포괄적으로 입증하지 않는다.
- Codex 분석은 실제 1회 성공했다. Claude Code는 의도적으로 제외했으며 Copilot과 API key 기반 공급자도 라이브 분석이 검증되지 않았다.
- Chrome 확장 설치, 사용자 Codex MCP 등록, 다른 머신의 첫 실행/권한 흐름은 이 점검에서 변경하거나 검증하지 않았다.

아래의 이전 버전 보고서는 당시 상태를 보존한 이력이다.

# OpenYourDesign 0.3.0 검증 보고서
