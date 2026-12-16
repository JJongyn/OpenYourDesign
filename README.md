# OpenYourDesign

Turn a screenshot into a **DESIGN.md** your coding agent can use.

Keep references, sampled colors and versioned design notes together on your Mac. Export a prompt or design tokens, or let an MCP client search your library.

The app stays on this Mac. It does not train a taste model, score designs, or sync a cloud account.

## Try it without installing the app

From the repository root on Apple Silicon macOS with Rust, Python 3 and Apple Command Line Tools:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
python3 scripts/demo.py
```

The demo imports [this screenshot](fixtures/forma.png) into a temporary library, adds hand-written guidance and prints the actual Markdown export. No API key, browser or AI inference is involved. The first Cargo build may download dependencies. To keep the result without overwriting an existing file:

```sh
(set -C; python3 scripts/demo.py > DESIGN.md)
```

![OpenYourDesign running on macOS](docs/screenshots/09-refined-inspector.png)

Earlier native window (0.1.0). [Implementation and verification history](docs/IMPLEMENTATION_REPORT.md)

## Open the app

With Node.js and the prerequisites above, run `npm ci` then `npm run tauri -- dev` from the repository root. Start with **Load demo collection** to explore six original references. Distribution and notarization are still pending.

1. Press **Capture**. Choose a PNG, JPEG, or WebP, or enter an HTTPS website address to inspect and capture the page. A browser extension can also save the active tab.
2. Select a design, add tags and notes, then use **Write design guidance** to create a versioned summary and prompt.
3. Export **DESIGN.md**, tokens, prompt text, or a **Design Pack**. A pack includes the original reference when one exists.

**⌘ K** focuses search. Search indexes titles, tags, notes, URLs and guidance, including Korean text. **Esc** closes dialogs or the inspector. Local data lives in `~/Library/Application Support/app.openyourdesign.library/`. Settings shows the path, supports a local backup, and offers System, Light and Dark appearance.

## Build and verify

From the repository root on Apple Silicon macOS with Rust, Node and Apple Command Line Tools:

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

Development window: `npm run tauri -- dev`. Debug bundle: `npm run tauri -- build --debug`. To keep a development library independent, set `OYD_LIBRARY` to an absolute path before launching the desktop process and pass the same path as `oyd --library`.

### Website capture

The desktop and CLI render a public HTTP(S) page through a local egress proxy, then save a full-page screenshot, computed styles, and a bounded browser tour of visible headings, sections, and actions at scroll positions. The capture worker waits for page content, presses Escape, and closes a visible dialog only when it finds an exact close label such as “닫기” or “Close” inside that dialog. It never follows page links or submits forms. Capture is bounded to 80 requests, a 30-second process, 15 MiB of image data, and an 8,000-pixel page height. It requires the repository, Node and Playwright Chromium. Offline fixture capture remains available without opening public websites.

Before public rendering, `oyd egress-check` probes that loopback navigation and subresources are blocked. On 2026-12-15 the check reported direct hits 0, allowed 0, and proxy blocks 3; an Apple homepage capture then returned HTTP 200 with 46 requests. This is a smoke check, not a comprehensive audit of every Chromium, redirect, DNS rebinding or operating-system egress path. The capture output is stored locally. A separate live analysis can send the preview and selected evidence to a model after explicit user approval, if that provider is eligible.

DESIGN.md distinguishes sampled evidence from a complete design system. Dominant pixel colors are incomplete; computed CSS font stacks do not prove a font is installed; sampled DOM elements do not establish named components or responsive behavior. After approval, Codex can inspect the live website using a restricted browser tool: inspect, scroll, open same-origin links, and click safe visible buttons outside forms. Each action returns a screenshot and page snapshot. The model has no shell, local file, sign-in, or form-submission access, and the browser is limited to five actions through the egress proxy. Image analysis uses no browser tools. Claude Code analysis remains separate and cannot directly browse the website yet.

```sh
target/debug/oyd capture-fixture botanical --node "$(command -v node)" \
  --worker "$PWD/workers/web-capture/capture.mjs"
target/debug/oyd analyze YOUR_ASSET_ID --provider fixture
```

### CLI, packs and backup

```sh
target/debug/oyd import ./reference.png
target/debug/oyd bundle YOUR_ASSET_ID --out ./oyd-analysis
target/debug/oyd import-analysis YOUR_ASSET_ID ./result.json --duration 32s --usage "input_tokens=1 output_tokens=1"
target/debug/oyd search '디자인'
target/debug/oyd export YOUR_ASSET_ID --format pack --out ./my-design-pack
target/debug/oyd import-pack ./my-design-pack
target/debug/oyd backup ./library-backup
target/debug/oyd --library "$PWD/restored-library" restore ./library-backup
```

Backups and restore destinations must be new paths. A restore leaves the current library intact. To use the restored data, launch with its library path. The backup includes originals and trash. To uninstall, quit and remove the application bundle. Local user data lives at the separately listed library path.

### Agent access and providers

Collections are not shared until you turn Share on. A shared collection exposes the id, title, tags, overview, prompt, tokens, and kit. Preview images stay private until Preview is on. Original files are not returned. Unsharing blocks the next request.

The Connections screen previews the Codex file change, keeps other servers, writes a backup, and registers only after you approve it. The CLI does the same:

```sh
target/debug/oyd mcp-install \
  --config "$HOME/.codex/config.toml" \
  --server "$PWD/target/debug/oyd-mcp" \
  --approve
```

Without `--approve`, nothing is written. `mcp-config` still prints a review snippet for Codex, Claude, or Copilot and does not edit those files. Guides: [CONNECT.md](docs/CONNECT.md), [INSTALL.md](docs/INSTALL.md), [CAPTURE.md](docs/CAPTURE.md).

The Chrome extension saves the visible tab through `oyd-host` when you press its button. That record is a browser capture, not a page rendered by the app. Installing the extension and the host manifest needs a separate approval.

On the Prompt tab, lock or add rules. Those rules are stored in the existing analysis and included in DESIGN.md. Copy prompt and Export work when no agent is connected.

| Analysis mode | Status |
| --- | --- |
| Manual analysis | Available offline |
| Fixture analysis | Fixed local test data |
| Codex and ChatGPT | Connect with the Codex device sign-in. Capture reads the signed-in account's vision-capable model list from Codex app-server. Analysis starts only after you approve the selected model and transmitted preview. |
| Claude Code and Claude | Connect through Claude Code's browser sign-in. Capture reads the account's model picker with its `list_models` control request. Analysis starts only after approval, with access limited to the temporary preview image. |
| GitHub Copilot | Installation and connection status only. Image analysis is not enabled. |
| OpenAI and Anthropic APIs | Adapters call only the official host on port 443, and only after an explicit approval flag. Keys go to the macOS Keychain. No approved API call was made. |
| Measured guidance | Offline. Builds prompts from pixels, CSS, and saved text. A model cannot replace an observed value |

[Privacy and security](docs/SECURITY.md) · [Formats](docs/FORMAT.md) · [Provider verification](docs/PROVIDERS.md)
