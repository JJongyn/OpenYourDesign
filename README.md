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

<p align="center">
  <a href="https://openyourdesign.vercel.app">See it</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/JJongyn/OpenYourDesign/releases/latest">Download for Mac</a>
</p>

OpenYourDesign is a local design library for Apple silicon Macs. You save references, write the guidance, and hand an agent a `DESIGN.md`. The pictures and the notes stay on your Mac. Nothing here trains a taste model.

<p align="center">
  <img src="docs/screenshots/11-current-library.png" width="880" alt="OpenYourDesign with Gallery, Favorites, and Settings across the top, and six sample references in the middle">
</p>

## Install

Apple silicon Mac. The download is not notarized, so the first open needs one extra click.

1. Download [OpenYourDesign-0.6.0-macos-arm64.zip](https://github.com/JJongyn/OpenYourDesign/releases/download/v0.6.0/OpenYourDesign-0.6.0-macos-arm64.zip).
2. Unzip it and move `OpenYourDesign.app` to Applications.
3. If macOS says the app is damaged, the file is fine. In Terminal, run:

```sh
xattr -dr com.apple.quarantine /Applications/OpenYourDesign.app
```

Then open the app. Once is enough.

From source, if you would rather build it:

```sh
git clone https://github.com/JJongyn/OpenYourDesign.git
cd OpenYourDesign
./scripts/mac.sh
```

The script checks for Node.js, Rust, and the Apple command line tools, then opens the window. The first build takes a few minutes.

## Use it

The top bar is **Gallery**, **Favorites**, and **Settings**. Search is **⌘K**. Capture is **⌘N**.

1. Press **Load demo collection** on the empty screen, or in Settings. Six sample references appear.
2. Press **Capture** to add your own image, or paste a web page address. You can also drop an image on the window.
3. Click a card. Press **Write design guidance** and describe what an agent should follow. Measured colors stay observations.
4. Press **Download**. That saves `DESIGN.md`. **Copy prompt** puts the same guidance on the clipboard.

An AI account is optional. Saving, writing, and downloading work without one. To connect Codex or Claude later, open **Settings**, then **Connections**. A collection stays private until you turn sharing on. The steps are in [Connect](docs/CONNECT.md).

## Where it lives

The library is on this Mac:

`~/Library/Application Support/app.openyourdesign.library/`

Settings shows that path, and **Create backup** writes a local copy. Favorites keeps the references you star. Trash holds the ones you remove, until you restore them.

| | |
| --- | --- |
| [Install](docs/INSTALL.md) | The app, the browser extension, and Codex registration |
| [Capture](docs/CAPTURE.md) | How a web page is captured |
| [Formats](docs/FORMAT.md) | DESIGN.md, tokens, and a Design Pack |
| [Privacy](docs/SECURITY.md) | What stays on this Mac, and what an approved analysis can send |

A clickable tour of the idea, not the library itself, is at [openyourdesign.vercel.app](https://openyourdesign.vercel.app).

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

`./scripts/mac.sh` and `npm run tauri -- dev` both open the development window. `npm run tauri -- build` writes `OpenYourDesign.app`.

</details>

OpenYourDesign 0.6.0. A project license has not been chosen. Dependency notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
