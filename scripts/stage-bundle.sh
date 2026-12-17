#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
npm run build
cargo build -p oyd-tools --release --locked --bins
triple="$(rustc -vV | sed -n 's/^host: //p')"
mkdir -p src-tauri/binaries src-tauri/resources/extension src-tauri/resources/schemas
for name in oyd oyd-mcp oyd-host; do
  cp "target/release/$name" "src-tauri/binaries/$name-$triple"
  chmod +x "src-tauri/binaries/$name-$triple"
done
rm -rf src-tauri/resources/extension
mkdir -p src-tauri/resources/extension src-tauri/resources/schemas
cp extension/manifest.json extension/popup.html extension/popup.js src-tauri/resources/extension/
cp schemas/manual-analysis.v1.schema.json src-tauri/resources/schemas/
cp crates/library/src/analysis-schema.json src-tauri/resources/schemas/analysis-schema.json
