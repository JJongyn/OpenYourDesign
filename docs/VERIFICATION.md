# Verification

See the [implementation report](IMPLEMENTATION_REPORT.md) for measured results and observed product scope.

```sh
cargo fmt --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked -p oyd-tools
npm run build
node scripts/verify-ui.mjs
python3 scripts/verify-local.py
python3 scripts/benchmark.py
python3 scripts/benchmark-native.py
npm run tauri -- build
```

The desktop smoke ran on native WKWebView. The Playwright frontend test uses mocked Tauri messages. The separate worker test really launches Chromium against three first-party offline fixtures. The MCP test starts the Rust stdio server and sends protocol requests without a connected AI provider. The reuse A/B quality benchmark requires authorized model access and is not part of the local test suite.

Native smoke sequence: open an isolated library, use the file picker to import `fixtures/forma.png`, rename it, write a manual revision, quit with ⌘Q, reopen, select the same asset, and export DESIGN.md to a new local file. Verify matching IDs with `oyd show`. Repeat with a malformed PNG to exercise the visible error. Load the sample collection explicitly for screenshot QA.
