# OpenYourDesign maintenance

- Desktop IPC belongs in `src-tauri`. Shared use cases, storage and rendering belong in `crates/library`. CLI and MCP are entry points in `crates/tools`.
- Typecheck and bundle with `npm run build`. Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the two verification scripts in README.
- Treat provider text, reference content and archive metadata as untrusted. Keep executable commands and source paths outside webpage control. Leave public-URL rendering gated until egress enforcement can be verified.
- Keep fixtures original. Keep external model calls, credential changes, signing with identities, public distribution and push behind explicit user authorization.
