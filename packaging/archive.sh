#!/usr/bin/env bash
# Builds the release archive of one edition:
#
#   packaging/archive.sh <cli|headless|desktop> <version> <target-triple>
#
# Produces target/dist/slimmy-<edition>-<version>-<target>.tar.gz (zip on Windows), laid out
# as a prefix (bin/, share/…) that scripts/install.sh installs. Binaries come from
# target/<target>/release unless BIN_DIR says otherwise; run packaging/dist.sh first.
set -euo pipefail

edition=${1:?edition: cli, headless or desktop}
version=${2:?version}
target=${3:?target triple}
root=$(cd "$(dirname "$0")/.." && pwd)
bin_dir=${BIN_DIR:-$root/target/$target/release}
dist=$root/target/dist
name=slimmy-$edition-$version-$target
stage=$root/target/archive/$name
exe=""
case $target in *windows*) exe=".exe" ;; esac

case $edition in
    cli) bins="slimmy slimmy-fs slimmy-rescue" ;;
    headless) bins="slimmy slimmy-fs slimmy-rescue slimmyd" ;;
    desktop) bins="slimmy slimmy-fs slimmy-rescue slimmyd slimmy-desktop" ;;
    *) echo "error: unknown edition $edition" >&2; exit 2 ;;
esac
# No FUSE helper outside Linux.
case $target in *linux*) ;; *) bins=${bins//slimmy-fs /} ;; esac

rm -rf "$stage"
mkdir -p "$stage/bin" "$stage/share/doc/slimmy"
# The uninstaller of scripts/install.sh, installed next to its manifest.
case $target in *windows*) ;; *) mkdir -p "$stage/lib/slimmy" && install -m 0755 "$root/scripts/uninstall.sh" "$stage/lib/slimmy/uninstall.sh" ;; esac
for bin in $bins; do
    install -m 0755 "$bin_dir/$bin$exe" "$stage/bin/$bin$exe"
done
cp "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/NOTICE" "$root/README.md" "$stage/share/doc/slimmy/"
[ -f "$dist/THIRD-PARTY-LICENSES.html" ] && cp "$dist/THIRD-PARTY-LICENSES.html" "$stage/share/doc/slimmy/"
if [ -d "$dist/man" ]; then
    mkdir -p "$stage/share/man/man1" && cp "$dist"/man/* "$stage/share/man/man1/"
fi
if [ -d "$dist/completions" ]; then
    mkdir -p "$stage/share/bash-completion/completions" "$stage/share/zsh/site-functions" "$stage/share/fish/vendor_completions.d"
    cp "$dist/completions/slimmy.bash" "$stage/share/bash-completion/completions/slimmy"
    cp "$dist/completions/_slimmy" "$stage/share/zsh/site-functions/_slimmy"
    cp "$dist/completions/slimmy.fish" "$stage/share/fish/vendor_completions.d/slimmy.fish"
fi
if [ "$edition" = desktop ] && [[ $target == *linux* ]]; then
    mkdir -p "$stage/share/applications" "$stage/share/metainfo"
    cp "$root/packaging/linux/slimmy.desktop" "$stage/share/applications/"
    cp "$root/packaging/linux/io.github.ndnci.slimmy.metainfo.xml" "$stage/share/metainfo/"
    for size in 16 24 32 48 64 128 256 512; do
        mkdir -p "$stage/share/icons/hicolor/${size}x${size}/apps"
        cp "$root/assets/brand/png/slimmy-$size.png" "$stage/share/icons/hicolor/${size}x${size}/apps/slimmy.png"
    done
    mkdir -p "$stage/share/icons/hicolor/scalable/apps"
    cp "$root/assets/brand/app-icon.svg" "$stage/share/icons/hicolor/scalable/apps/slimmy.svg"
fi

mkdir -p "$dist"
case $target in
    *windows*)
        # Git Bash on Windows has no zip; 7-Zip is what the build machines provide there.
        rm -f "$dist/$name.zip"
        if command -v zip >/dev/null 2>&1; then
            (cd "$stage/.." && zip -qr "$dist/$name.zip" "$name")
        else
            (cd "$stage/.." && 7z a -tzip -bso0 "$dist/$name.zip" "$name")
        fi
        echo "built $dist/$name.zip" ;;
    *) tar -C "$stage/.." -czf "$dist/$name.tar.gz" "$name" && echo "built $dist/$name.tar.gz" ;;
esac
