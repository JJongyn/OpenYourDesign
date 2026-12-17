# Install OpenYourDesign 0.6.0

The desktop app, the capture extension, and the Codex registration are separate. The app does not install the extension or edit Codex by itself.

## Desktop

Apple silicon only. The zip on the release is not notarized.

1. Download [OpenYourDesign-0.6.0-macos-arm64.zip](https://github.com/JJongyn/OpenYourDesign/releases/download/v0.6.0/OpenYourDesign-0.6.0-macos-arm64.zip), unzip it, and move `OpenYourDesign.app` to Applications.
2. If macOS says the app is damaged, clear the download mark. The file itself is intact.

```sh
xattr -dr com.apple.quarantine /Applications/OpenYourDesign.app
```
3. The app contains `oyd`, `oyd-mcp`, and `oyd-host` beside its own executable, plus the extension and schemas under `Contents/Resources/resources/`.
4. Your library stays in `~/Library/Application Support/app.openyourdesign.library/` unless you launch with an absolute `OYD_LIBRARY`.

To build that app yourself: `./scripts/mac.sh` opens a development window. `npm run tauri -- build` writes `OpenYourDesign.app`.

## Browser capture

The extension files are inside the app at `Contents/Resources/resources/extension/`. Follow [CAPTURE.md](CAPTURE.md). Load that folder unpacked, review the host manifest, and copy that manifest into Chrome’s Native Messaging folder only after you approve it. Point the host at the `oyd-host` inside this app. The host writes into the local library. It does not call a model.

A saved tab is a screenshot plus the page address. It is not a page rendered by the app.

## Codex

Follow [CONNECT.md](CONNECT.md). Turn Share on for the collections an agent may read. Register the server only after the Connections screen shows the file change and you check the approval box. Other servers in the Codex file stay. Disconnect removes only the OpenYourDesign entry.

Copy prompt and Export work when no agent is connected.
