#!/bin/bash
# Install OpenYourDesign on this Mac, or open a development window.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

mode="${1:-install}"

need() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "$2"
    exit 1
  fi
}

sign_adhoc() {
  local app="$1" file kind list
  list="$(mktemp)"
  find "$app" -depth -type f -print0 > "$list"
  while IFS= read -r -d '' file; do
    kind="$(file -b "$file" || true)"
    case "$kind" in
      Mach-O*) codesign --force --sign - "$file" ;;
    esac
  done < "$list"
  rm -f "$list"
  codesign --force --sign - "$app"
  codesign --verify --deep --strict "$app"
}

if ! xcode-select -p >/dev/null 2>&1; then
  echo "The Apple command line tools are not installed. In Terminal, run: xcode-select --install"
  exit 1
fi
need node "Node.js is not installed. Download the macOS installer from https://nodejs.org and run this again."
need cargo "Rust is not installed. Run the line below, then run this script again.
curl --proto \"=https\" --tlsv1.2 -sSf https://sh.rustup.rs | sh"

if [ ! -d node_modules ]; then
  echo "Downloading dependencies. This happens once."
  npm ci
fi

if [ "$mode" = "dev" ]; then
  echo "Opening the development window. The first build can take a few minutes."
  exec npm run tauri -- dev
fi

if [ "$mode" != "install" ]; then
  echo "Use ./scripts/mac.sh to install the app, or ./scripts/mac.sh dev for a development window."
  exit 1
fi

echo "Building OpenYourDesign. The first build can take several minutes."
npm run tauri -- build

app="target/release/bundle/macos/OpenYourDesign.app"
if [ ! -d "$app" ]; then
  echo "The build did not produce $app"
  exit 1
fi
echo "Applying an ad-hoc signature. This build is not notarized."
sign_adhoc "$app"

dest="$HOME/Applications/OpenYourDesign.app"
mkdir -p "$HOME/Applications"
osascript -e 'tell application "OpenYourDesign" to quit' >/dev/null 2>&1 || true
rm -rf "$dest"
ditto "$app" "$dest"
xattr -dr com.apple.quarantine "$dest" 2>/dev/null || true
echo "Installed to $dest"
echo "A downloaded copy can still show a macOS warning until its quarantine mark is removed."
open "$dest"
