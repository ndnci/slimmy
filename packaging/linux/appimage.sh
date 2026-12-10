#!/usr/bin/env bash
# Builds Slimmy-<version>-<arch>.AppImage from release binaries.
#
#   packaging/linux/appimage.sh <version> <target-triple>
#
# Needs appimagetool on PATH (https://github.com/AppImage/appimagetool). The AppImage bundles
# the desktop application, the daemon, the CLI and the FUSE helper; it relies on the system
# for FUSE (fuse3), X11/Wayland and the graphics drivers, which cannot be bundled portably.
set -euo pipefail

version=${1:?version}
target=${2:?target triple}
root=$(cd "$(dirname "$0")/../.." && pwd)
release=$root/target/$target/release
arch=${target%%-*}
appdir=$root/target/appimage/Slimmy.AppDir

rm -rf "$appdir"
mkdir -p "$appdir/usr/bin" "$appdir/usr/share/applications" "$appdir/usr/share/metainfo" \
    "$appdir/usr/share/icons/hicolor/256x256/apps"

for bin in slimmy-desktop slimmyd slimmy slimmy-fs slimmy-rescue; do
    install -m 0755 "$release/$bin" "$appdir/usr/bin/$bin"
done
install -m 0644 "$root/packaging/linux/slimmy.desktop" "$appdir/usr/share/applications/slimmy.desktop"
install -m 0644 "$root/packaging/linux/io.github.ndnci.slimmy.metainfo.xml" "$appdir/usr/share/metainfo/"
install -m 0644 "$root/assets/brand/png/slimmy-256.png" "$appdir/usr/share/icons/hicolor/256x256/apps/slimmy.png"
cp "$root/packaging/linux/slimmy.desktop" "$appdir/slimmy.desktop"
cp "$root/assets/brand/png/slimmy-256.png" "$appdir/slimmy.png"

cat >"$appdir/AppRun" <<'APPRUN'
#!/bin/sh
# The desktop finds slimmyd, slimmy and slimmy-fs next to itself.
here=$(dirname "$(readlink -f "$0")")
exec "$here/usr/bin/slimmy-desktop" "$@"
APPRUN
chmod 0755 "$appdir/AppRun"

ARCH=$arch appimagetool --no-appstream "$appdir" "$root/target/dist/Slimmy-$version-$arch.AppImage"
