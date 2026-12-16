# Decisions

- Use two reusable Rust packages plus the desktop entry point. The initial feature spans common storage invariants and does not need eight independently versioned crates.
- Use bundled rusqlite with the FTS5 trigram tokenizer and escaped substring lookup for one- and two-character terms. Search is lexical.
- Use the native panel for import/export and an original CSS interface with system typography. Six explicitly loaded demo references bundle original screenshots and fixed guidance.
- Keep public web capture restricted to bookmarks. A fixed-fixture capture on the CLI proves rendering and evidence without expanding the network trust boundary. The desktop bundle uses WKWebView and does not require Chromium for its own workflow.
- Release gating keeps external providers disabled until authentication and tool-isolation behavior is verified. Installation detection reads executable metadata. The app never reads stored provider tokens.
- Directory packs avoid archive extraction and use fixed filenames, a versioned manifest and checksums. Original inclusion is part of current pack behavior. For text-only sharing, choose the Markdown, prompt, or token export.
- A restore writes a new library directory. Production data is never replaced by the restore command.
