#!/bin/sh
# Open the OpenYourDesign window on this Mac.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v node >/dev/null 2>&1; then
  echo "Node.js is not installed. Download the macOS installer from https://nodejs.org and run this again."
  exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust is not installed. Run the line below, then run this script again."
  echo 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh'
  exit 1
fi
if ! xcode-select -p >/dev/null 2>&1; then
  echo "The Apple command line tools are not installed. In Terminal, run: xcode-select --install"
  exit 1
fi
if [ ! -d node_modules ]; then
  echo "Downloading dependencies. This happens once."
  npm ci
fi
echo "Building OpenYourDesign from source. A downloadable app is on the GitHub release."
echo "Opening the window. The first build can take a few minutes."
exec npm run tauri -- dev
