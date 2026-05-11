#!/usr/bin/env bash
# Build a self-contained "Vibe Markdown Editor.app" bundle. Drag the
# resulting .app into /Applications (or ~/Applications); markdown files
# will list it under right-click → Open With.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIST="$ROOT/dist"
APP="$DIST/Vibe Markdown Editor.app"
BIN_NAME="vibe-markdown-editor"
CONFIG="${1:-release}"

cd "$ROOT"
cargo build --"$CONFIG" --bin "$BIN_NAME" --features editor

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp "macos/Info.editor.plist" "$APP/Contents/Info.plist"
cp "target/$CONFIG/$BIN_NAME" "$APP/Contents/MacOS/$BIN_NAME"
chmod +x "$APP/Contents/MacOS/$BIN_NAME"

if [ -f "$ROOT/assets/icon.icns" ]; then
  cp "$ROOT/assets/icon.icns" "$APP/Contents/Resources/icon.icns"
  /usr/libexec/PlistBuddy -c "Add :CFBundleIconFile string icon" "$APP/Contents/Info.plist" 2>/dev/null \
    || /usr/libexec/PlistBuddy -c "Set :CFBundleIconFile icon" "$APP/Contents/Info.plist"
fi

LSREG="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [ -x "$LSREG" ]; then
  "$LSREG" -f "$APP" || true
fi

echo
echo "✅ Built $APP"
