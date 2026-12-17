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
  <a href="#install">Install</a>
</p>

OpenYourDesign is a local design library for Apple silicon Macs. You save references, write the guidance, and hand an agent a `DESIGN.md`. The pictures and the notes stay on your Mac. Nothing here trains a taste model.

<p align="center">
  <img src="docs/demo/start-to-agent.gif" width="880" alt="The website demo, with a cursor clicking through capture, the guidance, and the DESIGN.md handoff.">
</p>

The demo from the site, with the cursor clicking through capture, the guidance, and the DESIGN.md handoff.

## Same agent, three inputs

One coding agent built the same new page three times. The subject was North Glass, a fictional harbor workshop. The reference was a captured storefront already in this repo. The pages were not edited after the agent wrote them. This is one run, on 17 December 2026.

<p align="center">
  <img src="docs/proof/reference-top.png" width="420" alt="Top of the captured reference page">
</p>

<p align="center">
  <a href="docs/proof/text.png"><img src="docs/proof/text.png" width="260" align="top" alt="North Glass page made from a text prompt"></a>
  <a href="docs/proof/screenshot-full.png"><img src="docs/proof/screenshot-top.png" width="260" align="top" alt="Top of the North Glass page made from the reference screenshot"></a>
  <a href="docs/proof/design-md-full.png"><img src="docs/proof/design-md-top.png" width="260" align="top" alt="North Glass page made from the exported DESIGN.md"></a>
</p>

Text prompt, the reference screenshot, and DESIGN.md. Open a picture for the full page.

### Text prompt

The agent received the workshop brief and no reference.

The page is finished, and it is a different design. The saved page's type, color, and layout are not in it.

### Screenshot

The agent received the brief and the captured image.

The pale field, centered headlines, and blue pills come from the reference. The same lines repeat down a long stack of extra tiles.

### DESIGN.md

The agent received the brief and the exported DESIGN.md. It did not receive the image.

The saved system is there: a pale field, centered display type, a small utility control, and one light tile beside one dark tile. The workshop stays one page.

The text page shows what the agent invents. The screenshot page shows what it copies. The DESIGN.md page shows the saved system applied to a new subject. Open the files in [docs/proof](docs/proof).

## Install

Apple silicon Mac.

### Download

The release build is ad-hoc signed. It is not notarized, and it has no Developer ID. Apple has not checked it. After download, macOS can say the app is damaged or that it cannot check the app for malicious software. The archive is intact.

1. Download [OpenYourDesign-0.6.0-macos-arm64.zip](https://github.com/JJongyn/OpenYourDesign/releases/download/v0.6.0/OpenYourDesign-0.6.0-macos-arm64.zip).
2. Unzip it and move `OpenYourDesign.app` to Applications.
3. In Terminal, clear the download mark, then open the app:

```sh
xattr -dr com.apple.quarantine /Applications/OpenYourDesign.app
```

A Developer ID signature and Apple notarization come later, when the project uses the Apple Developer Program. This release does not include them.

### From source

```sh
git clone https://github.com/JJongyn/OpenYourDesign.git
cd OpenYourDesign
./scripts/mac.sh
```

The script checks for Node.js, Rust, and the Apple command line tools, builds the app, ad-hoc signs it, and opens it from `~/Applications`. The first build can take several minutes. `./scripts/mac.sh dev` opens a development window instead.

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
| [Install](docs/INSTALL.md) | The app, and optional Codex registration |
| [Capture](docs/CAPTURE.md) | How an image or a page is saved |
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

`./scripts/mac.sh dev` and `npm run tauri -- dev` open the development window. `./scripts/mac.sh` installs an ad-hoc signed app into `~/Applications`.

</details>

OpenYourDesign 0.6.0 is licensed under [MIT](LICENSE). Dependency notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
