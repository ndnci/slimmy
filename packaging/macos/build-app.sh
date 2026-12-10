#!/usr/bin/env bash
# Builds Slimmy.app and Slimmy-<version>-<arch>.dmg from release binaries. Runs on macOS.
#
#   packaging/macos/build-app.sh <version> <target-triple>
#
# Signing and notarization happen only when their credentials are present:
#   MACOS_SIGNING_IDENTITY   "Developer ID Application: …" in the keychain
#   MACOS_NOTARY_PROFILE     a profile stored with `xcrun notarytool store-credentials`
# Without them the bundle is ad-hoc signed and the script says so; it never pretends to have
# signed or notarized.
set -euo pipefail

version=${1:?version}
target=${2:?target triple}
root=$(cd "$(dirname "$0")/../.." && pwd)
release=$root/target/$target/release
arch=${target%%-*}
out=$root/target/dist
app=$root/target/macos/Slimmy.app

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$out"
sed "s/@VERSION@/$version/g" "$root/packaging/macos/Info.plist" >"$app/Contents/Info.plist"

if [ -n "${MACOS_SIGNING_IDENTITY:-}" ]; then
    sign() { codesign --force --options runtime --timestamp --sign "$MACOS_SIGNING_IDENTITY" "$@"; }
else
    echo "warning: MACOS_SIGNING_IDENTITY is not set; the app is ad-hoc signed and Gatekeeper will warn" >&2
    sign() { codesign --force --sign - "$@"; }
fi

# Everything lives next to the desktop executable, where it looks for the daemon and the CLI.
# The helpers are signed before they enter the bundle: codesign takes an executable inside
# Contents/MacOS for part of the bundle, and an Intel cross-build is not signed at all. The
# desktop executable is the bundle's own and is signed with it, at the end.
helpers=$root/target/macos/helpers
rm -rf "$helpers" && mkdir -p "$helpers"
for bin in slimmyd slimmy slimmy-rescue; do
    install -m 0755 "$release/$bin" "$helpers/$bin"
    sign "$helpers/$bin"
    install -m 0755 "$helpers/$bin" "$app/Contents/MacOS/$bin"
done
install -m 0755 "$release/slimmy-desktop" "$app/Contents/MacOS/slimmy-desktop"

iconset=$root/target/macos/Slimmy.iconset
rm -rf "$iconset" && mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    cp "$root/assets/brand/png/slimmy-$size.png" "$iconset/icon_${size}x${size}.png"
    cp "$root/assets/brand/png/slimmy-$((size * 2)).png" "$iconset/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Slimmy.icns"

sign "$app"
codesign --verify --strict --verbose=2 "$app"

dmg=$out/Slimmy-$version-$arch.dmg
rm -f "$dmg"
hdiutil create -volname "Slimmy $version" -srcfolder "$app" -ov -format UDZO "$dmg"

if [ -n "${MACOS_SIGNING_IDENTITY:-}" ] && [ -n "${MACOS_NOTARY_PROFILE:-}" ]; then
    codesign --force --timestamp --sign "$MACOS_SIGNING_IDENTITY" "$dmg"
    xcrun notarytool submit "$dmg" --keychain-profile "$MACOS_NOTARY_PROFILE" --wait
    xcrun stapler staple "$dmg"
else
    echo "warning: not notarized (MACOS_SIGNING_IDENTITY and MACOS_NOTARY_PROFILE are needed)" >&2
fi

echo "built $dmg"
