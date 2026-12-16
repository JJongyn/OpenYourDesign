# Formats

- **DESIGN.md** follows Google's open DESIGN.md alpha structure: YAML front matter for portable design tokens and ordered Markdown sections for visual rationale. Values derived from pixel palettes and computed CSS remain labeled as observations; unknown scales are declared in omitted instead of guessed. Analysis schema 2.0 adds a design type and purpose-specific prompts. See [Design schema](DESIGN_SCHEMA.md).
- **Tokens JSON** schema 1.0 contains measured pixel colors. Each records `observed` origin and the palette evidence identifier. Roles remain `unknown`. The file does not claim DTCG conformance.
- **Design Pack** is a directory with `manifest.json`, `design.json`, `DESIGN.md`, `tokens.json` and, where available, `prompt.txt` or `image-prompt.txt` and the original bytes in `reference`. The manifest stores the canonical JSON and original SHA-256 hashes. Import allocates new design and revision IDs. Imported pixel observations are recomputed. CSS evidence is not reasserted as observed after import. Pack export carries the active revision, while backup preserves full history.
- **Backup** is a versioned directory containing a consistent SQLite snapshot plus content-addressed originals and derived thumbnails. Use a new directory for restore. Treat snapshots as local private data.

[Stitch DESIGN.md announcement](https://blog.google/innovation-and-ai/models-and-research/google-labs/stitch-design-md/)
[Google DESIGN.md format specification](https://github.com/google-labs-code/design.md/blob/main/docs/spec.md)
