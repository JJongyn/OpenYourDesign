# Changelog

## 0.3.0

- Collections stay private until Share is turned on. The MCP server checks that flag on every read. Unsharing blocks later requests. Preview images need a second flag. Original files are not returned.
- Codex registration previews the config change, keeps other servers, writes a backup, and edits the file only with `--approve`.
- A Chrome extension and `oyd-host` save the visible tab into Inbox. The host rejects internal browser URLs and secret fields. The app does not install either one.
- Analysis can prepare a bundle, reveal that folder, and import `result.json`. Codex is not started by the app. Managed execution stays off.
- A design contract lives in the existing analysis. Locked, flexible, negative, and unknown rules are included in DESIGN.md and the purpose prompts. Observed values are not locked automatically.

A live Codex session was not given the server, and Chrome was not asked to load the extension. See the implementation report.

## 0.2.1

- Codex managed execution stays off. A canary on CLI 0.175.0 showed that read-only sandbox mode still read a file outside the working directory.
- A reference can export an analysis bundle and import a Codex JSON result. Invalid JSON leaves the reference unchanged. The stored mode is user-mediated.
- Each reference exposes Analyze, Copy prompt, and Use in agent beside the existing Export action. Reanalysis import keeps a manual prompt when one was saved.
- Connections report Limited capability, Authentication required, Installed, and Unavailable from the local provider check.
- A supplied screenshot can store a public page URL. The app does not fetch that URL.
- The egress check also loads a loopback image and WebSocket target through the proxy. Public sites were not captured.

One synthetic screenshot was analyzed with the installed Codex CLI, saved, and shown again after the native app relaunched. A real Codex MCP session was not run. See the implementation report.

## 0.2.0

- Measured design analysis, six purpose prompts, and revision metadata are stored locally. Observed and user-written values are kept when a later result conflicts.
- Design kits combine references by role and leave same-priority conflicts unresolved until a choice is stored.
- Provider adapters report install, auth, and live readiness separately. Codex and Claude execution plans are shown and then refused. API calls require an explicit approval flag and a Keychain key.
- Public URL rendering is behind a local egress proxy. A loopback probe passed on the development machine. Public sites were not captured.
- The read-only MCP server adds evidence, thumbnail preview, and design-kit reads. Pagination and design-type filters are capped. Collection isolation is unchanged.
- Gallery layout, selection, prompt purpose, and connection details are in the desktop UI. The mock-IPC browser test covers the previous core flow.

Live model calls, a real Agent MCP session, the public website corpus, and the reproduction benchmark were not run.
