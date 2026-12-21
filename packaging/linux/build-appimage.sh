#!/usr/bin/env bash
# Builds the Linux release files:
#
#   dist/hydrodrag-linux-x86_64.AppImage   one file, runs on most distros
#   dist/hydrodrag-linux-x64.tar.gz        plain binary + .desktop + icon
#
# Run from anywhere:
#
#   packaging/linux/build-appimage.sh
#
# Set HYDRODRAG_BIN=/path/to/hydrodrag to package an existing binary instead of
# running cargo. Build on the oldest distro you want to support (CI uses Ubuntu
# 22.04): the binary needs that glibc or newer.
#
# Needs: cargo, curl, file (apt install file). Downloads a pinned appimagetool and AppImage runtime
# into target/appimage-tools and checks their SHA-256.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
HERE="packaging/linux"

VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n1)"
echo "Hydrodrag $VERSION"

for tool in curl file sha256sum; do
    command -v "$tool" >/dev/null || { echo "missing tool: $tool (appimagetool needs 'file')" >&2; exit 1; }
done

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
if [ -z "${HYDRODRAG_BIN:-}" ]; then
    cargo build --release -p hydro_app
    HYDRODRAG_BIN="$TARGET_DIR/release/hydrodrag"
fi
[ -x "$HYDRODRAG_BIN" ] || { echo "binary not found: $HYDRODRAG_BIN" >&2; exit 1; }

DIST="$ROOT/dist"
WORK="$TARGET_DIR/appimage"
rm -rf "$WORK"
mkdir -p "$DIST" "$WORK"

# --- AppDir --------------------------------------------------------------
# No libraries are bundled. Bevy loads Vulkan/GL, X11, Wayland and
# xkbcommon with dlopen and those must come from the system anyway; the rest
# is glibc and libudev, which every desktop distro has.
APPDIR="$WORK/Hydrodrag.AppDir"
install -Dm755 "$HYDRODRAG_BIN" "$APPDIR/usr/bin/hydrodrag"
install -Dm644 "$HERE/hydrodrag.desktop" "$APPDIR/usr/share/applications/hydrodrag.desktop"
install -Dm644 "$HERE/hydrodrag.png" "$APPDIR/usr/share/icons/hicolor/512x512/apps/hydrodrag.png"
install -Dm644 "$HERE/hydrodrag-256.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/hydrodrag.png"
install -Dm644 "$HERE/dev.luisvarela.hydrodrag.metainfo.xml" \
    "$APPDIR/usr/share/metainfo/dev.luisvarela.hydrodrag.metainfo.xml"
# Software centers show the version and date from the metainfo.
sed -i "s/@VERSION@/$VERSION/; s/@DATE@/$(date -u +%Y-%m-%d)/" \
    "$APPDIR/usr/share/metainfo/dev.luisvarela.hydrodrag.metainfo.xml"
install -m644 "$HERE/hydrodrag.desktop" "$HERE/hydrodrag.png" "$APPDIR/"
ln -s hydrodrag.png "$APPDIR/.DirIcon"
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/hydrodrag" "$@"
EOF
chmod 755 "$APPDIR/AppRun"

# --- appimagetool ----------------------------------------------------------
# Pinned versions; update the URL and hash together.
TOOLS="$TARGET_DIR/appimage-tools"
APPIMAGETOOL_URL="https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage"
APPIMAGETOOL_SHA256="ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"
RUNTIME_URL="https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64"
RUNTIME_SHA256="2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"

fetch() { # url sha256 dest
    if [ ! -f "$3" ] || ! echo "$2  $3" | sha256sum -c --status; then
        curl -fsSL --retry 3 -o "$3.part" "$1"
        echo "$2  $3.part" | sha256sum -c --quiet || { echo "checksum mismatch: $1" >&2; exit 1; }
        mv "$3.part" "$3"
    fi
}
mkdir -p "$TOOLS"
fetch "$APPIMAGETOOL_URL" "$APPIMAGETOOL_SHA256" "$TOOLS/appimagetool"
fetch "$RUNTIME_URL" "$RUNTIME_SHA256" "$TOOLS/runtime-x86_64"
chmod +x "$TOOLS/appimagetool"

APPIMAGE="$DIST/hydrodrag-linux-x86_64.AppImage"
rm -f "$APPIMAGE"
# Extract-and-run: works in containers and CI runners without FUSE.
# --no-appstream: the metainfo is validated separately (appstreamcli may be
# missing or too old on the build machine).
APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 VERSION="$VERSION" \
    "$TOOLS/appimagetool" --no-appstream --runtime-file "$TOOLS/runtime-x86_64" \
    "$APPDIR" "$APPIMAGE"
chmod +x "$APPIMAGE"

# --- tar.gz ---------------------------------------------------------------
STAGE="$WORK/hydrodrag-linux-x64"
install -Dm755 "$HYDRODRAG_BIN" "$STAGE/hydrodrag"
install -m644 README.md LICENSE "$HERE/hydrodrag.desktop" "$HERE/hydrodrag.png" "$STAGE/"
tar -czf "$DIST/hydrodrag-linux-x64.tar.gz" -C "$WORK" hydrodrag-linux-x64

ls -lh "$APPIMAGE" "$DIST/hydrodrag-linux-x64.tar.gz"
