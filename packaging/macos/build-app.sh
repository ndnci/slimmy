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

# Everything lives next to the desktop executable, where it looks for the daemon and the CLI.
for bin in slimmy-desktop slimmyd slimmy slimmy-rescue; do
    install -m 0755 "$release/$bin" "$app/Contents/MacOS/$bin"
done

iconset=$root/target/macos/Slimmy.iconset
rm -rf "$iconset" && mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    cp "$root/assets/brand/png/slimmy-$size.png" "$iconset/icon_${size}x${size}.png"
    cp "$root/assets/brand/png/slimmy-$((size * 2)).png" "$iconset/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Slimmy.icns"

if [ -n "${MACOS_SIGNING_IDENTITY:-}" ]; then
    codesign --force --options runtime --timestamp --sign "$MACOS_SIGNING_IDENTITY" "$app/Contents/MacOS/"*
    codesign --force --options runtime --timestamp --sign "$MACOS_SIGNING_IDENTITY" "$app"
else
    echo "warning: MACOS_SIGNING_IDENTITY is not set; the app is ad-hoc signed and Gatekeeper will warn" >&2
    # The executables first: a cross-built one is not signed at all, and a bundle cannot be
    # signed around unsigned code.
    codesign --force --sign - "$app/Contents/MacOS/"*
    codesign --force --sign - "$app"
fi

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
