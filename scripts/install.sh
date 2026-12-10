#!/bin/sh
# Slimmy installer for Linux. Installs for the current user only: no root, no system change.
#
#   curl -fsSL https://raw.githubusercontent.com/ndnci/slimmy/main/scripts/install.sh | sh
#   sh install.sh --edition headless --version 0.1.0
#
# What it does, and nothing else:
#   1. downloads the release archive of the chosen edition and the release's SHA256SUMS;
#   2. checks the archive against its checksum and stops if it does not match;
#   3. copies its files under the prefix (default ~/.local) and records every file it wrote
#      in <prefix>/lib/slimmy/install-manifest.txt, which the uninstaller installed next to it
#      (<prefix>/lib/slimmy/uninstall.sh) reads.
# It changes no configuration. On a first installation of the desktop edition in a graphical
# session it opens the application, unless --no-launch is given. Read it before running it:
# it is short.
set -eu

REPO="ndnci/slimmy"
prefix="${HOME}/.local"
edition=""
version="latest"
archive=""
checksums=""
launch=1

usage() {
    cat <<USAGE
Usage: install.sh [options]

  --edition NAME     desktop, headless or cli (default: desktop in a graphical session,
                     headless otherwise)
  --version X.Y.Z    release to install (default: the latest stable release, or the
                     latest pre-release while there is no stable one)
  --prefix DIR       where to install (default: ~/.local; binaries go to DIR/bin)
  --archive FILE     install this local archive instead of downloading one
  --checksums FILE   SHA256SUMS to check a local archive against
  --no-launch        do not open the application after a first installation
  -h, --help         show this help

Editions: desktop = application + daemon + CLI; headless = daemon + CLI; cli = CLI only.
USAGE
}

say() { printf '%s\n' "$*"; }
fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

while [ $# -gt 0 ]; do
    case "$1" in
        --edition) edition="${2:?}"; shift 2 ;;
        --version) version="${2:?}"; shift 2 ;;
        --prefix) prefix="${2:?}"; shift 2 ;;
        --archive) archive="${2:?}"; shift 2 ;;
        --checksums) checksums="${2:?}"; shift 2 ;;
        --no-launch) launch=0; shift ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; fail "unknown option: $1" ;;
    esac
done

[ "$(id -u)" -eq 0 ] && fail "run this as your own user, not root: Slimmy works per user"

case "$(uname -s)" in
    Linux) ;;
    Darwin) fail "on macOS, install the DMG from https://github.com/$REPO/releases" ;;
    *) fail "this script installs on Linux; see https://ndnci.github.io/slimmy/guide/installation" ;;
esac
case "$(uname -m)" in
    x86_64 | amd64) target="x86_64-unknown-linux-gnu" ;;
    aarch64 | arm64) target="aarch64-unknown-linux-gnu" ;;
    *) fail "no release for $(uname -m)" ;;
esac

if [ -z "$edition" ]; then
    if [ -n "${WAYLAND_DISPLAY:-}" ] || [ -n "${DISPLAY:-}" ]; then edition="desktop"; else edition="headless"; fi
fi
case "$edition" in desktop | headless | cli) ;; *) fail "unknown edition: $edition" ;; esac

need() { command -v "$1" >/dev/null 2>&1 || fail "$1 is required"; }
need tar
if command -v sha256sum >/dev/null 2>&1; then sha="sha256sum"; elif command -v shasum >/dev/null 2>&1; then sha="shasum -a 256"; else fail "sha256sum is required"; fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT INT TERM

if [ -z "$archive" ]; then
    need curl
    if [ "$version" = "latest" ]; then
        url=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") || fail "cannot reach GitHub"
        version=${url##*/v}
        if [ -z "$version" ] || [ "$version" = "$url" ]; then
            # No stable release yet: the most recent pre-release.
            version=$(curl -fsSL --proto '=https' --tlsv1.2 "https://api.github.com/repos/$REPO/releases?per_page=1" |
                sed -n 's/.*"tag_name": *"v\([^"]*\)".*/\1/p' | head -n 1) || fail "cannot reach GitHub"
            [ -n "$version" ] || fail "no release published yet"
        fi
    fi
    name="slimmy-$edition-$version-$target.tar.gz"
    base="https://github.com/$REPO/releases/download/v$version"
    say "Downloading $name…"
    curl -fsSL --proto '=https' --tlsv1.2 -o "$work/$name" "$base/$name" || fail "cannot download $base/$name"
    curl -fsSL --proto '=https' --tlsv1.2 -o "$work/SHA256SUMS" "$base/SHA256SUMS" || fail "cannot download SHA256SUMS"
    archive="$work/$name"
    checksums="$work/SHA256SUMS"
fi

[ -f "$archive" ] || fail "$archive does not exist"
name=$(basename "$archive")
if [ -n "$checksums" ]; then
    expected=$(awk -v n="$name" '$2 == n || $2 == "*"n { print $1 }' "$checksums")
    [ -n "$expected" ] || fail "$name is not listed in $checksums"
    actual=$($sha "$archive" | awk '{ print $1 }')
    [ "$expected" = "$actual" ] || fail "checksum mismatch for $name: the download is damaged or was altered"
    say "Checksum verified."
else
    say "warning: no checksums given; the archive was not verified" >&2
fi

tar -xzf "$archive" -C "$work"
root=$(find "$work" -mindepth 1 -maxdepth 1 -type d -name 'slimmy-*' | head -n 1)
[ -n "$root" ] && [ -x "$root/bin/slimmy" ] || fail "$name is not a Slimmy release archive"

# Not share/slimmy: with the default prefix that is Slimmy's own data folder.
manifest="$prefix/lib/slimmy/install-manifest.txt"
listing="$work/install-manifest.txt"
: >"$listing"
# Directories created by an earlier installation stay Slimmy's to remove.
[ -f "$manifest" ] && { grep '/$' "$manifest" >>"$listing" || true; }

# Create a directory under the prefix, recording (with a trailing /) every level that did not
# exist, so that the uninstaller removes exactly those and never one that was already there.
make_dir() {
    path=""
    set -f
    old_ifs=$IFS
    IFS=/
    for part in $1; do
        path="${path:+$path/}$part"
        if [ ! -d "$prefix/$path" ]; then
            mkdir "$prefix/$path"
            printf '%s/\n' "$path" >>"$listing"
        fi
    done
    IFS=$old_ifs
    set +f
}

# An update runs this script too: only a first installation opens the application.
first_install=1
[ -f "$manifest" ] && first_install=0

mkdir -p "$prefix"
make_dir lib/slimmy
(cd "$root" && find . -type f | sed 's|^\./||') | while IFS= read -r file; do
    make_dir "$(dirname "$file")"
    case "$file" in
        bin/* | lib/slimmy/*.sh) install -m 0755 "$root/$file" "$prefix/$file" ;;
        *) install -m 0644 "$root/$file" "$prefix/$file" ;;
    esac
    printf '%s\n' "$file" >>"$listing"
done
# An update: files of the earlier version that this one no longer ships are Slimmy's own,
# recorded in its manifest, so they go (directories stay, for the uninstaller).
if [ -f "$manifest" ]; then
    grep -v '/$' "$manifest" | while IFS= read -r file; do
        case "$file" in "" | /* | ../* | */../*) continue ;; esac
        grep -qxF "$file" "$listing" || rm -f "$prefix/$file"
    done
fi
mv "$listing" "$manifest"

if [ "$edition" = "desktop" ]; then
    # Desktop sessions often do not have ~/.local/bin in their PATH, and a launcher whose
    # program cannot be found is hidden from the applications menu (and the window gets no
    # icon): name the program by its full path.
    entry="$prefix/share/applications/slimmy.desktop"
    if [ -f "$entry" ]; then
        sed "s|^Exec=slimmy-desktop|Exec=\"$prefix/bin/slimmy-desktop\"|" "$entry" >"$work/slimmy.desktop" && cat "$work/slimmy.desktop" >"$entry"
    fi
    command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q "$prefix/share/applications" 2>/dev/null || true
    command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$prefix/share/icons/hicolor" 2>/dev/null || true
fi

say ""
say "Slimmy $edition was installed in $prefix."
say "To remove it: sh $prefix/lib/slimmy/uninstall.sh"
case ":$PATH:" in *":$prefix/bin:"*) ;; *) say "Add $prefix/bin to your PATH to use the slimmy command." ;; esac
if ! command -v fusermount3 >/dev/null 2>&1; then
    say "Transparent compression needs FUSE 3: install the fuse3 package (sudo apt install fuse3, sudo dnf install fuse3)."
fi
opened=0
if [ "$edition" = "desktop" ] && [ "$launch" = 1 ] && [ "$first_install" = 1 ] &&
    { [ -n "${WAYLAND_DISPLAY:-}" ] || [ -n "${DISPLAY:-}" ]; } && ! pgrep -u "$(id -u)" -x slimmy-desktop >/dev/null 2>&1; then
    # Detached from this shell, so that closing the terminal does not close the application.
    if command -v setsid >/dev/null 2>&1; then
        setsid "$prefix/bin/slimmy-desktop" </dev/null >/dev/null 2>&1 &
    else
        nohup "$prefix/bin/slimmy-desktop" </dev/null >/dev/null 2>&1 &
    fi
    opened=1
fi
case "$edition" in
    desktop)
        if [ "$opened" = 1 ]; then
            say "Slimmy is opening, with a short guide. Later, find it in your applications menu."
        else
            say "Open Slimmy from your applications menu, or run slimmy-desktop. It starts with a short guide."
        fi
        ;;
    headless) say "Next: slimmy scan, then slimmy daemon install to keep optimizing approved folders." ;;
    cli) say "Next: slimmy scan" ;;
esac
