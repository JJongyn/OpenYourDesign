# Browser capture

OpenYourDesign Capture is a Manifest V3 extension. It saves a tab only when you press its button. The saved record is a screenshot plus the page URL, title, viewport, time, and any measurements you opt into. It does not read cookies, storage, form values, or page HTML.

The extension talks to `oyd-host` through Chrome Native Messaging. That host writes into the local library. It does not call an AI provider.

## Review before installation

1. Build the host: `cargo build -p oyd-tools --bin oyd-host`.
2. Load `extension/` as an unpacked extension and copy its 32 character id.
3. Write a manifest you can read:

```sh
target/debug/oyd host-manifest \
  --extension-id YOUR_EXTENSION_ID \
  --host "$PWD/target/debug/oyd-host" \
  --out /tmp/app.openyourdesign.host.json
```

4. After you approve that file, copy it to `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/app.openyourdesign.host.json`.
5. Quit and reopen Chrome, open a normal web page, and press Save to OpenYourDesign.

A browser-internal page such as `chrome://` is refused. A saved page is an image reference with `capture: browser`. It is not a page rendered by the app's Chromium capture engine. New saves have no analysis revision, so they appear in Inbox.

In the app, Website → Open in browser opens the address in your browser. The app does not render that page. Press the extension button on the open tab to save the screenshot. Save link stores the address only.

The app does not install the extension or the host manifest by itself. `logs/0.3.0/host-manifest.sample.json` uses a placeholder extension id and a debug host path. Do not copy that sample into Chrome.
