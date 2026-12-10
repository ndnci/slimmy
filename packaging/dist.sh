#!/usr/bin/env bash
# Prepares everything the packages ship besides the binaries, in target/dist/:
# manual pages, shell completions and the third-party licence list.
#
#   packaging/dist.sh [path/to/slimmy]
#
# The `slimmy` binary used to generate pages and completions defaults to the release build of
# the host. The licence list needs `cargo about` (cargo install cargo-about --locked --features cli).
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
slimmy=${1:-$root/target/release/slimmy}
dist=$root/target/dist

if [ ! -x "$slimmy" ]; then
    echo "error: $slimmy is not an executable; build it first (cargo build --release -p slimmy-cli)" >&2
    exit 2
fi

rm -rf "$dist"
mkdir -p "$dist/man" "$dist/completions"

# Generated in English, whatever the build machine's language.
export SLIMMY_LANG=en NO_COLOR=1
"$slimmy" man --out "$dist/man" >/dev/null
"$slimmy" completions bash >"$dist/completions/slimmy.bash"
"$slimmy" completions zsh >"$dist/completions/_slimmy"
"$slimmy" completions fish >"$dist/completions/slimmy.fish"
"$slimmy" completions powershell >"$dist/completions/slimmy.ps1"
gzip -9n "$dist"/man/*.1

if command -v cargo-about >/dev/null 2>&1; then
    (cd "$root" && cargo about generate --workspace --locked -o "$dist/THIRD-PARTY-LICENSES.html" about.hbs)
else
    echo "warning: cargo-about is not installed; THIRD-PARTY-LICENSES.html was not generated" >&2
fi

echo "prepared $dist"
