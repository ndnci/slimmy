#!/bin/sh
# Slimmy uninstaller for installations made by scripts/install.sh.
#
#   sh ~/.local/lib/slimmy/uninstall.sh [--prefix DIR] [slimmy uninstall options]
#
# Order matters, and the script stops at the first problem:
#   1. `slimmy uninstall` decides what happens to managed directories (restore them, or leave
#      them managed) and stops the daemon. If it fails, nothing is removed.
#   2. Only the files listed in the install manifest are removed.
#   3. If managed directories were left managed, slimmy-rescue is kept so they stay readable.
# Package installations (deb, rpm) are removed with the package manager after step 1.
set -eu

prefix="${HOME}/.local"
passthrough=""
leave_managed=0

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix) prefix="${2:?}"; shift 2 ;;
        -h | --help)
            cat <<USAGE
Usage: uninstall.sh [--prefix DIR] [options of slimmy uninstall]

  --restore-all     turn every managed directory back into an ordinary one first
  --leave-managed   keep managed directories as they are (slimmy-rescue is kept to read them)
  --purge-config    also delete the configuration
USAGE
            exit 0 ;;
        --leave-managed) leave_managed=1; passthrough="$passthrough $1"; shift ;;
        *) passthrough="$passthrough $1"; shift ;;
    esac
done

fail() { printf 'error: %s\n' "$*" >&2; exit 1; }
manifest="$prefix/lib/slimmy/install-manifest.txt"
[ -f "$manifest" ] || fail "no installation found in $prefix (missing $manifest)"

slimmy="$prefix/bin/slimmy"
[ -x "$slimmy" ] || fail "$slimmy is missing; reinstall Slimmy first so managed directories can be handled"

# Step 1. Word splitting of the options is intended.
# shellcheck disable=SC2086
"$slimmy" uninstall $passthrough || fail "slimmy uninstall did not complete; nothing was removed"

# Step 2.
while IFS= read -r file; do
    case "$file" in
        "" | /* | *..* | */) continue ;;
        bin/slimmy-rescue) [ "$leave_managed" -eq 1 ] && continue ;;
    esac
    rm -f "$prefix/$file"
done <"$manifest"
# Then the directories the installer created, deepest first. rmdir keeps any that still
# holds something, such as bin/ with slimmy-rescue or a file another program put there.
created=$(grep '/$' "$manifest" || true)
rm -f "$manifest"
printf '%s\n' "$created" | sort -r | while IFS= read -r dir; do
    case "$dir" in "" | /* | *..*) continue ;; esac
    rmdir "$prefix/$dir" 2>/dev/null || true
done
rmdir "$prefix/lib/slimmy" 2>/dev/null || true

if [ "$leave_managed" -eq 1 ]; then
    printf '%s\n' "Slimmy was removed. $prefix/bin/slimmy-rescue was kept: managed directories need it (or Slimmy) to be read."
else
    printf '%s\n' "Slimmy was removed from $prefix."
fi
