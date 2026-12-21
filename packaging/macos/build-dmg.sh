#!/usr/bin/env bash
# Builds the macOS release file on a Mac:
#
#   dist/hydrodrag-macos-universal.dmg   Hydrodrag.app for Apple silicon and Intel
#
#   packaging/macos/build-dmg.sh
#
# Needs Rust with both Apple targets (the script adds them with rustup) and the
# Xcode command line tools (lipo, codesign, hdiutil).
#
# Signing: by default the app is ad-hoc signed ("codesign -s -"), which Apple
# silicon needs to run it at all. Gatekeeper still asks on first open
# (right-click > Open). To sign with a Developer ID instead, set
# MACOS_SIGN_IDENTITY="Developer ID Application: ..." (notarizing is a separate
# step, see docs/V2-PLAN.md).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
HERE="packaging/macos"

VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n1)"
echo "Hydrodrag $VERSION"

# Oldest macOS the app supports; keep in step with LSMinimumSystemVersion in Info.plist.
export MACOSX_DEPLOYMENT_TARGET=11.0

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
TARGETS=(aarch64-apple-darwin x86_64-apple-darwin)
if command -v rustup >/dev/null; then
    rustup target add "${TARGETS[@]}"
fi
BINS=()
for t in "${TARGETS[@]}"; do
    cargo build --release -p hydro_app --target "$t"
    BINS+=("$TARGET_DIR/$t/release/hydrodrag")
done

DIST="$ROOT/dist"
WORK="$TARGET_DIR/macos-bundle"
rm -rf "$WORK"
mkdir -p "$DIST" "$WORK"

# --- Hydrodrag.app ---------------------------------------------------------
APP="$WORK/Hydrodrag.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/hydrodrag" "${BINS[@]}"
lipo -info "$APP/Contents/MacOS/hydrodrag"
sed "s/@VERSION@/$VERSION/g" "$HERE/Info.plist" > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist"
cp "$HERE/hydrodrag.icns" "$APP/Contents/Resources/hydrodrag.icns"
printf 'APPL????' > "$APP/Contents/PkgInfo"

IDENTITY="${MACOS_SIGN_IDENTITY:--}"
if [ "$IDENTITY" = "-" ]; then
    codesign --force --sign - "$APP"
else
    codesign --force --options runtime --timestamp --sign "$IDENTITY" "$APP"
fi
codesign --verify --strict --verbose=2 "$APP"

# --- .dmg -------------------------------------------------------------------
# The window shows the app next to an Applications link: drag one onto the other.
STAGE="$WORK/dmg"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
cp LICENSE "$STAGE/LICENSE.txt"

DMG="$DIST/hydrodrag-macos-universal.dmg"
rm -f "$DMG"
# hdiutil sometimes fails with "Resource busy" on CI runners; retry a few times.
for attempt in 1 2 3; do
    if hdiutil create -volname "Hydrodrag" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$DMG"; then
        break
    fi
    [ "$attempt" = 3 ] && exit 1
    sleep 5
done
if [ "$IDENTITY" != "-" ]; then
    codesign --force --timestamp --sign "$IDENTITY" "$DMG"
fi
hdiutil verify "$DMG"

ls -lh "$DMG"
