#!/bin/sh
# Open the OpenYourDesign window on this Mac.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v node >/dev/null 2>&1; then
  echo "Node.js가 없습니다. https://nodejs.org 에서 macOS 설치 파일을 받은 뒤 다시 실행하세요."
  exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust가 없습니다. 아래를 실행하고, 설치가 끝나면 이 스크립트를 다시 실행하세요."
  echo 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh'
  exit 1
fi
if ! xcode-select -p >/dev/null 2>&1; then
  echo "Apple 명령줄 도구가 없습니다. 터미널에서 이걸 실행하세요: xcode-select --install"
  exit 1
fi
if [ ! -d node_modules ]; then
  echo "필요한 파일을 받는 중입니다. 처음 한 번만 합니다."
  npm ci
fi
echo "OpenYourDesign을 여는 중입니다. 처음에는 컴파일이 몇 분 걸립니다."
exec npm run tauri -- dev
