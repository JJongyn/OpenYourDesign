<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-dark.svg">
    <img src="docs/brand/logo.svg" alt="OpenYourDesign" width="420">
  </picture>
</p>

<p align="center">
  <a href="README.md">English</a>
  &nbsp;·&nbsp;
  <a href="README.ko.md">한국어</a>
</p>

<p align="center">
  <strong>에이전트가 발전할수록, 중요해지는 건 본인만의 디자인 저장소입니다.</strong><br>
  이 맥에 두고, 에이전트에게는 DESIGN.md를 건넵니다.
</p>

<p align="center">
  <a href="https://openyourdesign.vercel.app">미리 보기</a>
  &nbsp;·&nbsp;
  <a href="#설치">설치</a>
</p>

OpenYourDesign은 Apple silicon 맥을 위한 로컬 디자인 저장소입니다. 참고 이미지를 저장하고, 안내를 적고, 에이전트에게 `DESIGN.md`를 건넵니다. 사진과 글은 이 맥에 남습니다. 취향 모델을 학습시키지 않습니다.

<p align="center">
  <img src="docs/demo/start-to-agent.gif" width="880" alt="사이트 가운데에서 커서가 캡처, 안내 작성, DESIGN.md 전달까지 눌러 가는 장면.">
</p>

사이트 가운데에서 커서가 캡처, 안내 작성, DESIGN.md 전달까지 눌러 가는 장면입니다.

## 같은 에이전트, 세 가지 입력

코딩 에이전트 하나가 같은 새 페이지를 세 번 만들었습니다. 주제는 가상의 항구 작업실 North Glass입니다. 참고는 이 저장소에 이미 있는 캡처 페이지입니다. 에이전트가 쓴 뒤 페이지를 고치지 않았습니다. 2026년 12월 17일의 한 차례 실행입니다.

<p align="center">
  <img src="docs/proof/reference-top.png" width="420" alt="캡처한 참고 페이지의 윗부분">
</p>

<p align="center">
  <a href="docs/proof/text.png"><img src="docs/proof/text.png" width="260" align="top" alt="텍스트 프롬프트로 만든 North Glass 페이지"></a>
  <a href="docs/proof/screenshot-full.png"><img src="docs/proof/screenshot-top.png" width="260" align="top" alt="참고 스크린샷으로 만든 North Glass 페이지의 윗부분"></a>
  <a href="docs/proof/design-md-full.png"><img src="docs/proof/design-md-top.png" width="260" align="top" alt="내보낸 DESIGN.md로 만든 North Glass 페이지"></a>
</p>

텍스트 프롬프트, 참고 스크린샷, DESIGN.md 순서입니다. 그림을 누르면 전체 페이지가 열립니다.

### 텍스트 프롬프트

작업실 설명만 전달했습니다. 참고 자료는 없습니다.

페이지는 완성되어 있습니다. 다만 다른 디자인입니다. 저장해 둔 페이지의 글자, 색, 배치는 들어 있지 않습니다.

### 스크린샷

설명과 캡처 이미지를 함께 전달했습니다.

옅은 바탕, 가운데 큰 제목, 파란 버튼은 참고 페이지에서 왔습니다. 같은 문장이 아래쪽 칸마다 반복됩니다.

### DESIGN.md

설명과 내보낸 DESIGN.md만 전달했습니다. 이미지는 주지 않았습니다.

저장해 둔 체계가 남아 있습니다. 옅은 바탕, 가운데 디스플레이 글자, 작은 유틸리티 컨트롤, 밝은 칸 하나와 어두운 칸 하나입니다. 작업실 안내는 한 페이지로 끝납니다.

텍스트는 에이전트가 새로 만든 디자인입니다. 스크린샷은 참고 페이지를 따라 그린 결과입니다. DESIGN.md는 저장한 체계를 새 주제에 적용한 결과입니다. 파일은 [docs/proof](docs/proof)에 있습니다.

## 설치

Apple silicon 맥입니다.

### 다운로드

릴리스 빌드는 Ad-hoc 서명만 되어 있습니다. Apple 공증을 받지 않았고 Developer ID도 없습니다. Apple이 이 파일을 확인하지 않았습니다. 받은 뒤 macOS가 “손상되었습니다” 또는 “악성 소프트웨어가 있는지 확인할 수 없습니다”라고 말할 수 있습니다. 압축 파일은 깨지지 않았습니다.

1. [OpenYourDesign-0.6.0-macos-arm64.zip](https://github.com/JJongyn/OpenYourDesign/releases/download/v0.6.0/OpenYourDesign-0.6.0-macos-arm64.zip)을 받습니다.
2. 압축을 풀고 `OpenYourDesign.app`을 응용 프로그램 폴더로 옮깁니다.
3. 터미널에서 다운로드 표시를 지운 뒤 앱을 엽니다.

```sh
xattr -dr com.apple.quarantine /Applications/OpenYourDesign.app
```

Developer ID 서명과 Apple 공증은 프로젝트가 Apple Developer Program을 쓸 수 있게 된 뒤의 단계입니다. 이 릴리스에는 없습니다.

### 소스에서 설치

```sh
git clone https://github.com/JJongyn/OpenYourDesign.git
cd OpenYourDesign
./scripts/mac.sh
```

스크립트는 Node.js, Rust, Apple 명령줄 도구를 확인한 뒤 앱을 빌드하고 Ad-hoc 서명을 해서 `~/Applications`에서 엽니다. 안내는 영어입니다. 첫 빌드는 몇 분 이상 걸릴 수 있습니다. `./scripts/mac.sh dev`는 개발 창만 엽니다.

## 사용

위쪽 막대는 **Gallery**, **Favorites**, **Settings**입니다. 검색은 **⌘K**, Capture는 **⌘N**입니다.

1. 빈 화면 또는 Settings에서 **Load demo collection**을 누릅니다. 예시 참고 이미지 6장이 들어옵니다.
2. 내 자료를 넣으려면 **Capture**를 누릅니다. 이미지를 고르거나 웹 페이지 주소를 붙여 넣습니다. 창에 이미지를 떨어뜨려도 됩니다.
3. 카드를 누른 뒤 **Write design guidance**에 에이전트가 따를 안내를 적습니다. 측정된 색은 관찰값으로 남습니다.
4. **Download**를 누르면 `DESIGN.md`가 저장됩니다. **Copy prompt**는 같은 안내를 클립보드에 복사합니다.

AI 계정은 없어도 됩니다. 저장, 작성, 다운로드는 계정 없이 됩니다. Codex나 Claude를 나중에 붙이려면 **Settings**에서 **Connections**를 엽니다. 공유를 켜기 전에는 컬렉션을 읽지 않습니다. 방법은 [Connect](docs/CONNECT.md)에 있습니다.

## 보관 위치

라이브러리는 이 맥에 있습니다.

`~/Library/Application Support/app.openyourdesign.library/`

Settings에서 경로를 볼 수 있고, **Create backup**은 그 복사본을 이 맥에 저장합니다. Favorites는 별표를 붙인 자료, Trash는 지운 자료를 복구하기 전까지 보관합니다.

| | |
| --- | --- |
| [Install](docs/INSTALL.md) | 앱, 그리고 선택인 Codex 등록 |
| [Capture](docs/CAPTURE.md) | 이미지나 페이지를 저장하는 방법 |
| [Formats](docs/FORMAT.md) | DESIGN.md, 토큰, Design Pack |
| [Privacy](docs/SECURITY.md) | 이 맥에 남는 것과, 분석을 허용하면 전송되는 것 |

눌러 볼 수 있는 소개 페이지는 [openyourdesign.vercel.app](https://openyourdesign.vercel.app)입니다. 라이브러리 자체는 맥 앱에 있습니다.

## 개발

<details>
<summary>빌드와 검증</summary>

Apple silicon 맥에서 Rust, Node, Apple 명령줄 도구가 있을 때:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
npm ci
npm run tauri -- build
cargo build -p oyd-tools
npx playwright install chromium
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 scripts/verify-local.py
node scripts/verify-ui.mjs
```

개발 창은 `./scripts/mac.sh dev` 또는 `npm run tauri -- dev` 입니다. `./scripts/mac.sh`는 Ad-hoc 서명한 앱을 `~/Applications`에 설치합니다.

</details>

OpenYourDesign 0.6.0의 라이선스는 [MIT](LICENSE)입니다. 의존성 고지는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)에 있습니다.
