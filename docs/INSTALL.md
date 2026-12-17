# Install OpenYourDesign 0.6.0

The desktop app is the product. Codex registration is separate and optional. The app does not edit Codex by itself.

## Desktop

Apple silicon only.

The downloadable build is [OpenYourDesign-0.6.0-macos-arm64.zip](https://github.com/JJongyn/OpenYourDesign/releases/download/v0.6.0/OpenYourDesign-0.6.0-macos-arm64.zip). It is ad-hoc signed. It is not notarized, and it has no Developer ID. macOS can refuse the downloaded app until the quarantine mark is removed:

```sh
xattr -dr com.apple.quarantine /Applications/OpenYourDesign.app
```

A Developer ID signature and Apple notarization are the later distribution step, when the project uses the Apple Developer Program.

From source, `./scripts/mac.sh` checks for Node.js, Rust, and the Apple command line tools, builds `OpenYourDesign.app`, ad-hoc signs it, and opens `~/Applications/OpenYourDesign.app`. `./scripts/mac.sh dev` opens a development window.

The built app contains `oyd` and `oyd-mcp` beside its own executable, plus the page-capture worker under `Contents/Resources/resources/`. Your library stays in `~/Library/Application Support/app.openyourdesign.library/` unless you launch with an absolute `OYD_LIBRARY`.

Capture stays inside the app. Press **Capture**, then choose an image or paste an HTTPS address. The steps are in [CAPTURE.md](CAPTURE.md). No browser extension is required.

## Codex

Follow [CONNECT.md](CONNECT.md). Turn Share on for the collections an agent may read. Register the server only after the Connections screen shows the file change and you check the approval box. Other servers in the Codex file stay. Disconnect removes only the OpenYourDesign entry.

Copy prompt and Export work when no agent is connected.
