<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-dark.svg">
    <img src="docs/brand/logo.svg" alt="OpenYourDesign" width="440">
  </picture>
</p>

<p align="center">
  <strong>Turn a reference into a specification.</strong><br>
  A local design library for the coding agents you already use.
</p>

<p align="center">
  <img alt="macOS on Apple Silicon" src="https://img.shields.io/badge/macOS-Apple_Silicon-1d1d1f">
  <img alt="version 0.6.0" src="https://img.shields.io/badge/version-0.6.0-1d1d1f">
  <img alt="library stays on this Mac" src="https://img.shields.io/badge/library-on_this_Mac-1d1d1f">
</p>

<p align="center">
  <a href="docs/INSTALL.md">Install</a>
  &nbsp;·&nbsp;
  <a href="docs/CONNECT.md">Connect an agent</a>
  &nbsp;·&nbsp;
  <a href="docs/CAPTURE.md">Capture</a>
  &nbsp;·&nbsp;
  <a href="docs/FORMAT.md">Formats</a>
  &nbsp;·&nbsp;
  <a href="docs/SECURITY.md">Privacy</a>
</p>

<p align="center">
  <img src="docs/screenshots/09-refined-inspector.png" width="880" alt="The OpenYourDesign library, with six studio references and the inspector open on Botanical Fieldnotes">
</p>

Capture a screenshot or a public page. Keep the image, the notes, the sampled colors, and a versioned prompt together on this Mac. When the work moves to Codex, Claude, or another agent, export **DESIGN.md**, a specification the agent can follow.

The library does not train a taste model, score designs, or sync an account.

## What it keeps

<table>
<tr>
<td width="50%" valign="top">

### Capture

Drop or paste a PNG, JPEG, or WebP, or capture a public page through a local proxy. A Chrome extension can also save the tab you are looking at. That save is a screenshot of the tab, not a page rendered by the app.

</td>
<td width="50%" valign="top">

### Library

Collections, tags, favorites, inbox, and trash. **⌘K** searches titles, tags, notes, URLs, and guidance, including Korean. **Esc** closes a dialog or the inspector.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Guidance

Write a summary and a prompt, then lock the rules that should survive the next edit. Every successful edit appends a revision. A later model result cannot replace a measured value or text you saved.

</td>
<td width="50%" valign="top">

### DESIGN.md

Export the guidance, design tokens, the prompt, or a Design Pack. A pack includes the specification and, when one exists, the original reference. [Google's DESIGN.md format](https://github.com/google-labs-code/design.md) is the portable file. Sampled pixels stay labeled as observations.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Agents

Share a collection when an agent may read it. The default is off. A shared collection exposes the id, title, tags, overview, prompt, tokens, and kit. Preview images need a second switch. Original files are not returned.

</td>
<td width="50%" valign="top">

### This Mac

SQLite and the original files live under Application Support. Appearance follows System, Light, or Dark. Backups are local snapshots. API keys, when you choose to store them, go to the macOS Keychain.

</td>
</tr>
</table>

## Try it

From the repository on Apple Silicon macOS, with Rust, Python 3, and Apple Command Line Tools. The demo imports a fixture, adds guidance, and prints the Markdown export. It does not call a model.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
python3 scripts/demo.py
```

The first Cargo build may download dependencies. To keep the export without replacing an existing file:

```sh
(set -C; python3 scripts/demo.py > DESIGN.md)
```

## Open the app

Node.js is required in addition to the tools above. Distribution and notarization are still pending, so the supported path is a local build.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
npm ci
npm run tauri -- dev
```

Start with **Load demo collection**. Six original references open in the library, with example guidance you can inspect, revise, and export.

1. Press **Capture**. Choose an image, or enter an HTTPS address and inspect the page before saving it.
2. Select a design, add tags and notes, then use **Write design guidance**.
3. Export **DESIGN.md**, tokens, the prompt, or a **Design Pack**.

To keep a development library separate from the one the app uses, set `OYD_LIBRARY` to an absolute path before launching, and pass the same path to `oyd --library`.

## What an agent receives

Colors and omissions from the demo export of [fixtures/forma.png](fixtures/forma.png), after a short hand-written prompt. The real file also names what the tokens are allowed to mean. Spacing, radii, motion, and components stay omitted when they were not measured. The body carries the overview, the prompt, the palette, and an explicit limit on what one reference can prove.

```yaml
version: alpha
name: forma
colors:
  primary: "#E6E4DB"
  observed-2: "#D2D0C3"
  observed-3: "#CAC7BA"
  observed-4: "#C8AD92"
  observed-5: "#AB8E74"
  observed-6: "#B2A593"
omitted:
  - section: spacing
    reason: "No consistent spacing scale was measured from the sampled elements."
  - section: rounded
    reason: "No corner radius was measured."
  - motion
  - components
```

Sampled pixel colors are incomplete. A computed CSS font stack does not prove the font is installed. A handful of DOM nodes does not establish named components or responsive behavior. The format is specified in [Formats](docs/FORMAT.md) and [Design schema](docs/DESIGN_SCHEMA.md).

## Connect an agent

Collections stay private until Share is on. Unsharing blocks the next request. It does not erase anything the agent already received.

The Connections screen previews the Codex file change, keeps every other server, writes a backup, and edits the file only after you approve it. The CLI does the same.

```sh
target/debug/oyd mcp-install \
  --config "$HOME/.codex/config.toml" \
  --server "$PWD/target/debug/oyd-mcp" \
  --approve
```

Without `--approve`, nothing is written. `oyd mcp-config` prints a snippet for Codex, Claude, or Copilot and does not edit those files. Copy prompt and Export work when no agent is connected.

The read-only server can search the shared collection, open a design, and read its prompt, tokens, evidence, and kit. Search defaults to a short summary. Guides: [Connect Codex](docs/CONNECT.md) · [Install](docs/INSTALL.md).

## Command line

Build the tools with `cargo build -p oyd-tools`, then:

```sh
target/debug/oyd import ./reference.png
target/debug/oyd search '디자인'
target/debug/oyd export YOUR_ASSET_ID --format design-md --out ./DESIGN.md
target/debug/oyd export YOUR_ASSET_ID --format pack --out ./my-design-pack
target/debug/oyd import-pack ./my-design-pack
target/debug/oyd backup ./library-backup
target/debug/oyd --library "$PWD/restored-library" restore ./library-backup
```

`--format` also accepts `tokens` and `prompt`. Backup and restore destinations must be new paths. A restore leaves the current library intact. Launch with the restored path when you want to use it. The snapshot includes originals and trash.

A built app carries `oyd`, `oyd-mcp`, and `oyd-host` beside its own executable. See [Install](docs/INSTALL.md).

## Website capture

The desktop app and the CLI render a public HTTP(S) page through a local egress proxy, then save a full-page screenshot, computed styles, and a bounded tour of visible headings, sections, and actions. The worker waits for content, presses Escape, and closes a dialog only when it finds an exact close label such as “닫기” or “Close” inside that dialog. It does not follow links or submit forms.

Capture is bounded to 80 requests, a 30-second process, 15 MiB of image data, and an 8,000-pixel page height. It needs the repository, Node, and Playwright Chromium. Offline fixture capture does not open a public site.

`oyd egress-check` probes that loopback navigation and subresources are blocked before a public render. That probe is a smoke check. It is not a proof that every Chromium, redirect, DNS-rebinding, or operating-system path is closed. Details and the recorded result are in [Privacy and security](docs/SECURITY.md).

After you approve an analysis, Codex can inspect the live page with a restricted browser tool: inspect, scroll, open same-origin links, and click visible buttons outside forms. Each action returns a screenshot and a page snapshot. The model has no shell, local files, sign-in, or form submission, and the browser stops at five actions. Image analysis uses no browser. Claude Code analysis is separate and cannot browse the page directly yet.

## Analysis

| Mode | What it does |
| --- | --- |
| Manual | Offline. You write the summary and the prompt. |
| Fixture | Fixed local test data. |
| Measured | Offline. Builds prompts from pixels, CSS, and saved text. A model cannot replace an observed value. |
| Codex and ChatGPT | Device sign-in through Codex. The model list comes from the signed-in account. Analysis starts only after you approve the model and the preview that will be sent. |
| Claude Code and Claude | Browser sign-in through Claude Code. The model list comes from the account's picker. Analysis starts only after approval, and only the temporary preview is in scope. |
| GitHub Copilot | Installation and connection status. Image analysis is not enabled. |
| OpenAI and Anthropic APIs | Official hosts on port 443, and only with an explicit approval flag. Keys go to the macOS Keychain. |

[Provider verification](docs/PROVIDERS.md)

## On this Mac

The app window, the CLI, and the browser host share one library:

`~/Library/Application Support/app.openyourdesign.library/`

Settings shows that path. Quit the app and delete the application bundle to uninstall. User data stays at the library path until you remove it yourself.

Original bytes are stored by hash and are not rewritten. Thumbnails are PNG. Search is SQLite FTS5. The agent server uses the same read path over stdio, with no HTTP listener, and only for a collection you have shared.

## Documentation

| | |
| --- | --- |
| [Install](docs/INSTALL.md) | App, browser host, and Codex registration. They install separately. |
| [Connect](docs/CONNECT.md) | What a shared collection exposes, and how registration is approved. |
| [Capture](docs/CAPTURE.md) | Page capture and the Chrome extension. |
| [Formats](docs/FORMAT.md) | DESIGN.md, tokens, Design Pack, and backup. |
| [Design schema](docs/DESIGN_SCHEMA.md) | Observed, inferred, user-written, and unknown fields. |
| [Privacy and security](docs/SECURITY.md) | What stays local, and what an approved analysis can send. |
| [Architecture](docs/ARCHITECTURE.md) | Tauri, the Rust library, capture, and the agent server. |
| [Personal style](docs/STYLE.md) | Reusable taste, separate from one reference's DESIGN.md. |
| [Implementation history](docs/IMPLEMENTATION_REPORT.md) | What has been verified, and what has not. |

## Build and verify

<details>
<summary>Checks for a change on this machine</summary>

Apple Silicon macOS, with Rust, Node, and Apple Command Line Tools:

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

`npm run tauri -- dev` opens the development window. `npm run tauri -- build --debug` makes a debug bundle.

</details>

## Status

OpenYourDesign **0.6.0** is developed and run from source on Apple Silicon macOS. A signed, notarized download is not published yet.

A project license has not been chosen. Dependency notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

The mark and wordmark live in [docs/brand](docs/brand).
