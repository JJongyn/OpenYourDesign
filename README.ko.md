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
  <a href="https://github.com/JJongyn/OpenYourDesign/releases/latest">맥용 다운로드</a>
</p>

OpenYourDesign은 Apple silicon 맥을 위한 로컬 디자인 저장소입니다. 참고 이미지를 저장하고, 안내를 적고, 에이전트에게 `DESIGN.md`를 건넵니다. 사진과 글은 이 맥에 남습니다. 취향 모델을 학습시키지 않습니다.

<p align="center">
  <img src="docs/screenshots/11-current-library.png" width="880" alt="위쪽에 Gallery, Favorites, Settings가 있고, 예시 참고 이미지 여섯 장이 가운데 놓인 OpenYourDesign">
</p>

## 설치

Apple silicon 맥입니다. 이 파일은 Apple 공증을 받지 않았으므로, 처음 한 번은 이렇게 엽니다.

1. [OpenYourDesign-0.6.0-macos-arm64.zip](https://github.com/JJongyn/OpenYourDesign/releases/download/v0.6.0/OpenYourDesign-0.6.0-macos-arm64.zip)을 받습니다.
2. 압축을 풀고 `OpenYourDesign.app`을 응용 프로그램 폴더로 옮깁니다.
3. “손상되었기 때문에 열 수 없습니다”라고 나오면 파일이 깨진 것이 아닙니다. 터미널에서 한 번 실행하세요.

```sh
xattr -dr com.apple.quarantine /Applications/OpenYourDesign.app
```

그다음 앱을 엽니다. 한 번이면 됩니다.

직접 빌드하려면:

```sh
git clone https://github.com/JJongyn/OpenYourDesign.git
cd OpenYourDesign
./scripts/mac.sh
```

스크립트는 Node.js, Rust, Apple 명령줄 도구를 확인한 뒤 창을 엽니다. 안내는 영어입니다. 첫 빌드는 몇 분 걸립니다.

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
| [Install](docs/INSTALL.md) | 앱, 브라우저 확장, Codex 등록 |
| [Capture](docs/CAPTURE.md) | 웹 페이지를 가져오는 방법 |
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

개발 창은 `./scripts/mac.sh` 또는 `npm run tauri -- dev` 입니다. `npm run tauri -- build`는 `OpenYourDesign.app`을 만듭니다.

</details>

OpenYourDesign 0.6.0. 프로젝트 라이선스는 아직 정하지 않았습니다. 의존성 고지는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)에 있습니다.
