# Install OpenYourDesign 0.6.0

The desktop app is the product. Codex registration is separate and optional. The app does not edit Codex by itself.

## Desktop

Apple silicon only. Build the app on the Mac that will run it.

```sh
git clone https://github.com/JJongyn/OpenYourDesign.git
cd OpenYourDesign
./scripts/mac.sh
```

`./scripts/mac.sh` opens a development window. `npm run tauri -- build` writes `OpenYourDesign.app`.

The built app contains `oyd` and `oyd-mcp` beside its own executable, plus the page-capture worker under `Contents/Resources/resources/`. Your library stays in `~/Library/Application Support/app.openyourdesign.library/` unless you launch with an absolute `OYD_LIBRARY`.

Capture stays inside the app. Press **Capture**, then choose an image or paste an HTTPS address. The steps are in [CAPTURE.md](CAPTURE.md). No browser extension is required.

## Codex

Follow [CONNECT.md](CONNECT.md). Turn Share on for the collections an agent may read. Register the server only after the Connections screen shows the file change and you check the approval box. Other servers in the Codex file stay. Disconnect removes only the OpenYourDesign entry.

Copy prompt and Export work when no agent is connected.
