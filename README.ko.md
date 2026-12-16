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

## 맥에서 열기

설치 파일은 아직 없습니다. Apple silicon 맥에서는 명령 하나로 창이 열립니다.

이 폴더가 이미 있다면 마지막 줄만 실행하세요.

```sh
git clone https://github.com/JJongyn/OpenYourDesign.git
cd OpenYourDesign
./scripts/mac.sh
```

처음 실행은 컴파일 때문에 몇 분 걸립니다. 창이 뜨면 준비된 것입니다. Node.js, Rust, Apple 명령줄 도구 중 없는 것이 있으면 스크립트가 영어로 무엇을 설치할지 알려 줍니다.

창이 열리면 이렇게 시작하면 됩니다.

1. **Load demo collection**을 누릅니다. 예시 참고 이미지 6장이 들어옵니다. 빈 화면과 Settings 안에 같은 버튼이 있습니다.
2. 내 자료를 넣으려면 **Capture**를 누릅니다. 이미지 파일을 두거나, 웹 페이지 주소를 붙여 넣습니다.
3. 카드를 눌러 설명을 적고 **Download**를 누릅니다. `DESIGN.md`가 저장됩니다. **Copy prompt**로 그 내용을 에이전트에 붙여 넣을 수도 있습니다.

AI 계정은 나중에 연결해도 됩니다. 저장과 다운로드는 계정 없이 됩니다.

## 브라우저에서 보기

사이트는 제품 소개입니다. 가운데 창을 눌러 참고 이미지와 안내가 바뀌는 것을 볼 수 있습니다. 라이브러리 자체는 맥 앱에 있습니다.

```sh
cd web
npm install
npm run dev
```

[http://127.0.0.1:4173](http://127.0.0.1:4173) 을 엽니다. `web` 폴더는 Vercel에 배포할 수 있습니다.

<p align="center">
  <img src="docs/screenshots/11-current-library.png" width="880" alt="위쪽에 Gallery, Favorites, Settings가 있고, 예시 참고 이미지 여섯 장이 가운데 놓인 OpenYourDesign">
</p>

위쪽 막대는 **Gallery**, **Favorites**, **Settings**입니다. 검색은 **⌘K**, Capture는 **⌘N**입니다. 자료는 이 맥 안에만 있습니다.

## 그다음

에이전트를 붙이려면 Settings에서 Connections를 엽니다. 공유를 켜기 전에는 컬렉션을 읽지 않습니다. 연결 방법은 [Connect](docs/CONNECT.md)에 있습니다.

라이브러리 위치는 `~/Library/Application Support/app.openyourdesign.library/` 입니다. Settings에서 경로를 확인할 수 있습니다.

| | |
| --- | --- |
| [Install](docs/INSTALL.md) | 앱, 브라우저 확장, Codex 등록 |
| [Capture](docs/CAPTURE.md) | 웹 페이지를 가져오는 방법 |
| [Formats](docs/FORMAT.md) | DESIGN.md, 토큰, Design Pack |
| [Privacy](docs/SECURITY.md) | 이 맥에 남는 것과, 분석을 허용하면 전송되는 것 |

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

개발 창은 `./scripts/mac.sh` 또는 `npm run tauri -- dev` 입니다.

</details>

OpenYourDesign 0.6.0. 프로젝트 라이선스는 아직 정하지 않았습니다. 의존성 고지는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)에 있습니다.
