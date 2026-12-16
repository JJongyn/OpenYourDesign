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
  <strong>As agents improve, the design library that matters is your own.</strong><br>
  Keep it on your Mac, and hand the agent a DESIGN.md.
</p>

## Open it on your Mac

There is no installer yet. On an Apple silicon Mac, one command opens the window.

If this folder is already on your Mac, run the last line.

```sh
git clone https://github.com/JJongyn/OpenYourDesign.git
cd OpenYourDesign
./scripts/mac.sh
```

The first launch compiles the app, so give it a few minutes. When the window appears, you are ready. If Node.js, Rust, or the Apple command line tools are missing, the script tells you what to install.

Once the window is open:

1. Press **Load demo collection**. Six sample references appear. The same button is on the empty screen and in Settings.
2. Press **Capture** to add your own image, or paste a web page address.
3. Click a card, write the guidance, and press **Download**. That saves `DESIGN.md`. **Copy prompt** puts the same guidance on the clipboard for your agent.

You can connect an AI account later. Saving and downloading work without one.

## See it in the browser

The site is a short tour of the idea, with a window you can click. The library itself stays in the Mac app.

```sh
cd web
npm install
npm run dev
```

Open [http://127.0.0.1:4173](http://127.0.0.1:4173). The `web` folder can be deployed on Vercel.

<p align="center">
  <img src="docs/screenshots/11-current-library.png" width="880" alt="OpenYourDesign with Gallery, Favorites, and Settings across the top, and six sample references in the middle">
</p>

The top bar is **Gallery**, **Favorites**, and **Settings**. Search is **⌘K**. Capture is **⌘N**. The references stay on this Mac.

## Next

To connect an agent, open Connections from Settings. A collection stays private until you turn sharing on. The steps are in [Connect](docs/CONNECT.md).

The library lives at `~/Library/Application Support/app.openyourdesign.library/`. Settings shows the path.

| | |
| --- | --- |
| [Install](docs/INSTALL.md) | The app, the browser extension, and Codex registration |
| [Capture](docs/CAPTURE.md) | How a web page is captured |
| [Formats](docs/FORMAT.md) | DESIGN.md, tokens, and a Design Pack |
| [Privacy](docs/SECURITY.md) | What stays on this Mac, and what an approved analysis can send |

## Development

<details>
<summary>Build and verify</summary>

On an Apple silicon Mac with Rust, Node, and the Apple command line tools:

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

`./scripts/mac.sh` and `npm run tauri -- dev` both open the development window.

</details>

OpenYourDesign 0.6.0. A project license has not been chosen. Dependency notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
