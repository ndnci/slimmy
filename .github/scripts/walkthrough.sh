#!/bin/sh
# Walk through the desktop application's first-run guide on a CI runner, as a person would,
# and save every step as OUT_DIR/onb-<step>-<theme>.png, to review the interface.
#
#   walkthrough.sh BIN_DIR OUT_DIR
#
# Builds two small real projects in a throwaway HOME, opens slimmy-desktop --onboarding on a
# virtual X display and presses the main button of each step. Light: up to the last step before
# anything changes. Dark: all the way, optimizing the demo projects. Meant for a disposable CI
# machine only.
set -eu
bin=$(cd "$1" && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
[ "${CI:-}" = "true" ] || { echo "error: this script is meant for a disposable CI machine" >&2; exit 1; }

export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export PATH="$CARGO_HOME/bin:$bin:$PATH"
export HOME="$RUNNER_TEMP/walk-home"
export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share" XDG_STATE_HOME="$HOME/.local/state"
export XDG_CACHE_HOME="$HOME/.cache" XDG_RUNTIME_DIR="$HOME/run" LANG=C.UTF-8
mkdir -p "$HOME/code" "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME/fontconfig"
chmod 700 "$XDG_RUNTIME_DIR"
cat >"$XDG_CONFIG_HOME/fontconfig/fonts.conf" <<'EOF'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <alias><family>sans-serif</family><prefer><family>Inter</family></prefer></alias>
  <alias><family>system-ui</family><prefer><family>Inter</family></prefer></alias>
  <alias><family>monospace</family><prefer><family>JetBrains Mono</family></prefer></alias>
</fontconfig>
EOF
fc-cache -f >/dev/null

run() {
    env -i PATH="$bin:/usr/local/bin:/usr/bin:/bin" HOME="$HOME" LANG=C.UTF-8 SLIMMY_LANG="${SLIMMY_LANG:-en}" \
        XDG_CONFIG_HOME="$XDG_CONFIG_HOME" XDG_DATA_HOME="$XDG_DATA_HOME" XDG_STATE_HOME="$XDG_STATE_HOME" \
        XDG_CACHE_HOME="$XDG_CACHE_HOME" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        DISPLAY="${DISPLAY:-}" GPUI_X11_SCALE_FACTOR="${SCALE:-2}" "$@"
}

echo "== Demo projects"
cd "$HOME/code"
(cargo new --quiet orders-api && cd orders-api &&
    printf 'serde = { version = "1", features = ["derive"] }\nserde_json = "1"\nregex = "1"\n' >>Cargo.toml && cargo build --quiet)
(mkdir storefront && cd storefront &&
    printf '{ "name": "storefront", "private": true, "dependencies": { "react": "^19.0.0", "zod": "^3.24.0" }, "devDependencies": { "vite": "^6.0.0", "typescript": "^5.7.0" } }\n' >package.json &&
    npm install --silent --no-audit --no-fund)
cd "$HOME"
run slimmy config set appearance.tray_icon false

Xvfb :99 -screen 0 2560x1760x24 -nolisten tcp &
export DISPLAY=:99
sleep 2

launch() { # log, arguments…
    log=$1
    shift
    run dbus-run-session -- slimmy-desktop "$@" >>"$log" 2>&1 &
    wid=$(timeout 60 xdotool search --sync --onlyvisible --name '^Slimmy' | head -n 1)
    [ -n "$wid" ] || { echo "error: the desktop window did not appear" >&2; exit 1; }
}
quit() {
    pkill -x slimmy-desktop || true
    for _ in $(seq 30); do
        xdotool search --name '^Slimmy' >/dev/null 2>&1 || return 0
        sleep 1
    done
}
shot() { # name
    # `import` with no window waits for a click: never let it.
    [ -n "$wid" ] || { echo "error: no Slimmy window to capture for $1" >&2; exit 1; }
    xdotool mousemove --window "$wid" 4 4
    sleep 1
    import -window "$wid" "$out/$1.png"
    echo "  $1.png ($(identify -format '%wx%h' "$out/$1.png"))"
}
# Wait up to $2 seconds (default 10) for the screen's main button to be there and enabled;
# its window coordinates are left in $at.
wait_button() { # name-for-errors [seconds]
    tries=${2:-10}
    while [ "$tries" -gt 0 ]; do
        import -window "$wid" "$RUNNER_TEMP/probe.png"
        at=$(python3 "$here/find-primary.py" "$RUNNER_TEMP/probe.png" "$accent")
        [ -n "$at" ] && return 0
        tries=$((tries - 1))
        sleep 1
    done
    cp "$RUNNER_TEMP/probe.png" "$out/stuck-$1.png"
    echo "error: no main button found at $1 (see stuck-$1.png)" >&2
    return 1
}
press() { # name-for-errors [seconds]
    wait_button "$@"
    # shellcheck disable=SC2086
    xdotool mousemove --window "$wid" $at click 1
    sleep 2
}
# Scroll the content down, where long steps continue.
scroll() { # clicks
    xdotool mousemove --window "$wid" 900 900
    xdotool click --repeat "$1" --delay 60 5
    sleep 1
}

walk() { # theme, last step to reach (9 or 12)
    theme=$1
    case $theme in light) accent=047857 ;; dark) accent=34D399 ;; esac
    run slimmy config set appearance.theme "$theme"
    launch "$out/desktop-$theme.log" --onboarding
    sleep 5
    # The whole screen, to see the guide's window size and position.
    import -window root -resize 50% "$out/screen-$theme.png"
    for step in 0 1 2; do
        shot "onb-$step-$theme"
        press "$step-$theme"
    done
    shot "onb-3-$theme"
    press "3-$theme"
    sleep 1
    shot "onb-4-$theme"
    # The scan ends on step 5 by itself.
    wait_button "4-$theme" 300
    shot "onb-5-$theme"
    press "5-$theme"
    for step in 6 7 8; do
        shot "onb-$step-$theme"
        if [ "$step" = 8 ]; then
            scroll 15
            shot "onb-8-scrolled-$theme"
        fi
        press "$step-$theme"
    done
    shot "onb-9-$theme"
    scroll 15
    shot "onb-9-scrolled-$theme"
    if [ "$2" = 12 ]; then
        press "9-$theme"
        sleep 2
        shot "onb-10-$theme"
        wait_button "10-$theme" 900
        shot "onb-11-$theme"
        press "11-$theme"
        shot "onb-12-$theme"
        press "12-$theme"
        sleep 4
        # The guide's window gave way to the application's.
        import -window root -resize 50% "$out/screen-after-$theme.png"
        wid=$(timeout 30 xdotool search --sync --onlyvisible --name '^Slimmy' | tail -n 1)
        shot "after-onboarding-$theme"
        # The guide turned the daily check on: the latest release shows as an update.
        sleep 15
        shot "update-bar-$theme"
    fi
    quit
}

walk light 9
walk dark 12

echo "== The application at common window widths"
# At scale 1, so that the virtual screen holds a window as wide as a 2560 px monitor.
SCALE=1 launch "$out/desktop-wide.log"
sleep 8
# From the top left corner: a wide window placed where it opened would run off the screen.
xdotool windowmove --sync "$wid" 0 0
for size in 1280x800 1920x1080 2560x1440; do
    xdotool windowsize --sync "$wid" "${size%x*}" "${size#*x}"
    sleep 2
    shot "wide-$size"
done
for screen in 2:projects 5:activity; do
    xdotool windowfocus --sync "$wid" key "ctrl+${screen%%:*}"
    sleep 2
    shot "wide-${screen#*:}"
done
quit
