#!/usr/bin/env bash
# Build a self-contained "Vibe Markdown.app" bundle. After running this,
# drag the resulting .app into ~/Applications, then in Finder right-click any
# .md file → Get Info → Open With → Vibe Markdown → Change All… so macOS
# routes future double-clicks to this app.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIST="$ROOT/dist"
APP="$DIST/Vibe Markdown.app"
BIN_NAME="vibe-markdown"
CONFIG="${1:-release}"

cd "$ROOT"
cargo build --"$CONFIG"

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp "macos/Info.plist" "$APP/Contents/Info.plist"
cp "target/$CONFIG/$BIN_NAME" "$APP/Contents/MacOS/$BIN_NAME"
chmod +x "$APP/Contents/MacOS/$BIN_NAME"

# Optional icon — drop assets/icon.icns in beside the script and it'll be
# bundled in. macOS shows the generic doc icon if it's missing.
if [ -f "$ROOT/assets/icon.icns" ]; then
  cp "$ROOT/assets/icon.icns" "$APP/Contents/Resources/icon.icns"
  /usr/libexec/PlistBuddy -c "Add :CFBundleIconFile string icon" "$APP/Contents/Info.plist" 2>/dev/null \
    || /usr/libexec/PlistBuddy -c "Set :CFBundleIconFile icon" "$APP/Contents/Info.plist"
fi

# Re-register with Launch Services so the document-types declaration takes
# effect immediately. Harmless if invoked repeatedly.
LSREG="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [ -x "$LSREG" ]; then
  "$LSREG" -f "$APP" || true
fi

echo
echo "✅ Built $APP"
echo "   Drag it into ~/Applications, then right-click a .md file →"
echo "   Get Info → Open With → Vibe Markdown → Change All…"
