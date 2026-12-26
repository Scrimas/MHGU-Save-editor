#!/usr/bin/env bash
# Build the macOS app into app/dist/, on a Mac:
#   MHGU Save Editor.app                         the app
#   MHGU-Save-Editor-<version>-<arch>.dmg        the same in a disk image, to share
# <arch> is this Mac's (arm64 or x86_64), or MHGU_ARCH.
#
# Needs: rustup and Xcode's command line tools. The other architecture also needs its
# target: rustup target add x86_64-apple-darwin (or aarch64-apple-darwin).
# Without the game-asset pack (app/assets/gen) the editor shows #ID instead of names.
#
# The app is signed ad hoc, which Apple silicon requires to run it at all. It is not
# notarized: a downloaded copy has to be allowed once in System Settings.
set -euo pipefail
arch=${MHGU_ARCH:-$(uname -m)}
case "$arch" in
    arm64) triple=aarch64-apple-darwin ;;
    x86_64) triple=x86_64-apple-darwin ;;
    *) echo "MHGU_ARCH must be x86_64 or arm64, not $arch" >&2; exit 1 ;;
esac
here=$(cd "$(dirname "$0")" && pwd)
cd "$(dirname "$here")"
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
# Rust's own minimum on Apple silicon; also written to Info.plist
export MACOSX_DEPLOYMENT_TARGET=11.0

cargo build --release --locked -p mhgu-editor --target "$triple"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/dmg/MHGU Save Editor.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$work/icon.iconset"
install -m755 "target/$triple/release/mhgu-editor" "$app/Contents/MacOS/mhgu-editor"
sed -e "s/@VERSION@/$ver/g" -e "s/@MINIMUM@/$MACOSX_DEPLOYMENT_TARGET/g" "$here/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

for size in 16 32 128 256 512; do
    for scale in 1 2; do
        px=$((size * scale))
        name=icon_${size}x${size}
        [ "$scale" = 1 ] || name=$name@2x
        sips -s format png --resampleHeightWidth "$px" "$px" gui/assets/icon.svg --out "$work/icon.iconset/$name.png" >/dev/null
    done
done
iconutil -c icns "$work/icon.iconset" -o "$app/Contents/Resources/icon.icns"

codesign --force --sign - "$app"
codesign --verify --strict "$app"

mkdir -p dist
rm -rf "dist/MHGU Save Editor.app"
ditto "$app" "dist/MHGU Save Editor.app"
ln -s /Applications "$work/dmg/Applications"
hdiutil create -quiet -ov -format UDZO -volname "MHGU Save Editor" -srcfolder "$work/dmg" "dist/MHGU-Save-Editor-$ver-$arch.dmg"
ls -la dist
