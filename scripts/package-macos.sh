#!/usr/bin/env bash
# Package a macOS executable as a proper Nyx.app bundle and zip it for release.
# Usage: scripts/package-macos.sh <nyx-binary> <output-zip>
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "usage: $0 <nyx-binary> <output-zip>" >&2
    exit 2
fi

BIN="$1"
OUT="$2"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="$(awk -F'"' '
    /^\[package\]/ { in_package = 1; next }
    /^\[/ { in_package = 0 }
    in_package && /^version[[:space:]]*=/ { print $2; exit }
' "$ROOT/Cargo.toml")"
if [ -z "$VERSION" ]; then
    echo "could not read package version from Cargo.toml" >&2
    exit 1
fi
# CFBundleVersion wants a numeric build string; keep the SemVer core for plist metadata.
SHORT_VERSION="${VERSION%%-*}"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
APP="$WORK/Nyx.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp "$BIN" "$APP/Contents/MacOS/nyx"
chmod +x "$APP/Contents/MacOS/nyx"
cp "$ROOT/Info.plist" "$APP/Contents/Info.plist"

/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $SHORT_VERSION" "$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion $SHORT_VERSION" "$APP/Contents/Info.plist"

ICONSET="$WORK/AppIcon.iconset"
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$ROOT/assets/icon.png" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" "$ROOT/assets/icon.png" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

# Ad-hoc signing by default gives the bundle a stable code signature for the lifetime of
# the build, which lets macOS TCC remember folder/microphone grants instead of re-prompting
# for every child process. Release builds can opt into a Developer ID identity via
# NYX_CODESIGN_IDENTITY.
SIGN_IDENTITY="${NYX_CODESIGN_IDENTITY:--}"
codesign --force --deep --identifier com.vincethegamer.nyx --sign "$SIGN_IDENTITY" "$APP"
codesign --verify --deep --strict "$APP"

mkdir -p "$(dirname "$OUT")"
rm -f "$OUT"
COPYFILE_DISABLE=1 ditto -c -k --sequesterRsrc --keepParent "$APP" "$OUT"
echo "packaged $APP -> $OUT"
