# Architecture

Tauri hosts a React/TypeScript gallery. Narrow Rust commands handle native file selection, platform drop events, image decode, metadata, revision edits and export. Rust passes preview bytes back as a PNG thumbnail. Native file selection and drop events keep filesystem paths out of the frontend command interface.

The Rust library owns SQLite and content-addressed originals. PNG thumbnails are stored by original hash. Raw bytes remain immutable. SQLite uses WAL, foreign keys, a busy timeout and transactional FTS5 indexing. Every successful analysis edit appends an immutable revision. Local filesystem operations happen before the metadata commit. An interruption can leave an unreferenced blob. Automated reclamation is deferred.

The offline capture path supervises a Node process and sandboxed Chromium. The worker receives a fixed fixture identifier and staging directory. The Rust reader validates regular files, schema dimensions, style entries and data size before committing. Capture evidence and palette observations remain separate from editable summaries and prompts.

The agent server shares the same Rust read functions and an SQLite read-only connection. A command-line argument identifies one approved collection. Its protocol uses rmcp stdio without an HTTP listener. Backups snapshot SQLite first, then copy and verify immutable reference hashes.

References: [Tauri capabilities](https://v2.tauri.app/security/capabilities/), [Playwright BrowserType](https://playwright.dev/docs/api/class-browsertype), [MCP Rust SDK](https://docs.rs/rmcp).
