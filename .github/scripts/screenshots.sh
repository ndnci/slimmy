#!/bin/sh
# Capture the desktop application's screens, light and dark, on a CI runner.
#
#   screenshots.sh BIN_DIR OUT_DIR
#
# Builds a demo workspace in a throwaway HOME (real projects, really built, really scanned and
# optimized), starts the daemon, opens slimmy-desktop on a virtual X display with software
# rendering, and saves every screen as OUT_DIR/<screen>-<light|dark>.png. Meant for a disposable
# CI machine: it uses that machine's Docker daemon to have something to show on the Docker
# screen. Never run it on a machine whose Docker resources matter.
set -eu
bin=$(cd "$1" && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)
[ "${CI:-}" = "true" ] || { echo "error: this script is meant for a disposable CI machine" >&2; exit 1; }

# The toolchains stay where the runner installed them, under the real home.
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export PATH="$CARGO_HOME/bin:$PATH"
export HOME="$RUNNER_TEMP/demo-home"
export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share" XDG_STATE_HOME="$HOME/.local/state"
export XDG_CACHE_HOME="$HOME/.cache" XDG_RUNTIME_DIR="$HOME/run" SLIMMY_LANG=en LANG=C.UTF-8
mkdir -p "$HOME/code" "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME/fontconfig"
chmod 700 "$XDG_RUNTIME_DIR"
export PATH="$bin:$PATH"

# The interface font: Inter, as on most desktops Slimmy is shown on.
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

say() { printf '\n== %s\n' "$*"; }

# Slimmy runs with a clean environment: the runner's own variables (ANDROID_HOME and the like)
# would point the scan at its preinstalled SDKs.
run() {
    env -i PATH="$bin:/usr/local/bin:/usr/bin:/bin" HOME="$HOME" LANG=C.UTF-8 SLIMMY_LANG=en \
        XDG_CONFIG_HOME="$XDG_CONFIG_HOME" XDG_DATA_HOME="$XDG_DATA_HOME" XDG_STATE_HOME="$XDG_STATE_HOME" \
        XDG_CACHE_HOME="$XDG_CACHE_HOME" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        DISPLAY="${DISPLAY:-}" GPUI_X11_SCALE_FACTOR=2 "$@"
}
projects() {
    ls -la "$HOME/code"
    run slimmy --json scan "$HOME/code" |
        python3 -c 'import json, sys; [print(p["name"], p["root"], p["ecosystems"], p["manifests"], p["vcs"]) for p in json.load(sys.stdin)["projects"]]'
}

say "Demo projects"
# Each project in a subshell: a failing step stops the script (set -e does not look inside &&).
cd "$HOME/code"
( # Rust: a small web service, built.
    cargo new --quiet orders-api
    cd orders-api
    cat >>Cargo.toml <<'EOF'
serde = { version = "1", features = ["derive"] }
serde_json = "1"
regex = "1"
clap = { version = "4", features = ["derive"] }
EOF
    cargo build --quiet
)
( # JavaScript: a Vite and React front end, installed.
    mkdir storefront
    cd storefront
    cat >package.json <<'EOF'
{ "name": "storefront", "private": true, "type": "module",
  "dependencies": { "react": "^19.0.0", "react-dom": "^19.0.0", "zod": "^3.24.0", "date-fns": "^4.1.0" },
  "devDependencies": { "vite": "^6.0.0", "typescript": "^5.7.0", "@vitejs/plugin-react": "^4.3.0", "eslint": "^9.0.0" } }
EOF
    npm install --silent --no-audit --no-fund
)
( # Python: a data notebook with its virtual environment.
    mkdir forecasting
    cd forecasting
    printf 'numpy\npandas\n' >requirements.txt
    python3 -m venv .venv
    .venv/bin/pip install --quiet -r requirements.txt
)
( # PHP: a Composer project.
    mkdir billing
    cd billing
    composer require --quiet symfony/console symfony/http-client monolog/monolog
)
cd "$HOME"

say "Docker resources on this runner"
for image in alpine:3.21 node:22-alpine postgres:17-alpine redis:7-alpine; do docker pull --quiet "$image"; done
docker volume create demo-pgdata >/dev/null
docker create --name demo-old-worker alpine:3.21 true >/dev/null
mkdir -p "$RUNNER_TEMP/demo-build" && printf 'FROM alpine:3.21\nRUN echo built >/built\n' >"$RUNNER_TEMP/demo-build/Dockerfile"
docker build --quiet -t demo-tool "$RUNNER_TEMP/demo-build" >/dev/null

say "Slimmy: approve, scan, optimize"
run slimmy config set general.onboarded true
run slimmy config set appearance.tray_icon false
run slimmy config set automation.enabled true
run slimmy projects add "$HOME/code"
projects
run slimmy scan >/dev/null
run slimmy optimize --yes || true
projects
run slimmy daemon start
run slimmy scan >/dev/null
run slimmy status

say "Screens"
# Twice the usual density, for sharp images: the 1180 × 800 window becomes 2360 × 1600 pixels.
Xvfb :99 -screen 0 2560x1760x24 -nolisten tcp &
export DISPLAY=:99
sleep 2
vulkaninfo --summary 2>/dev/null | grep -E "deviceName|driverName" || true

# The desktop runs under `run` (a function) and dbus-run-session, so $! is not its pid: it is
# found and stopped by name, and the next launch waits until its window is really gone.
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
    echo "error: the desktop did not quit" >&2
    exit 1
}

capture() { # theme
    run slimmy config set appearance.theme "$1"
    launch "$out/desktop-$1.log"
    sleep 6
    for screen in 1:dashboard 2:projects 3:docker 4:storage 5:activity 6:settings; do
        key=${screen%%:*}
        name=${screen#*:}
        xdotool windowfocus --sync "$wid" key "ctrl+$key"
        sleep 3
        if [ "$name" = docker ]; then
            # "Analyze Docker", centred in the empty state (window pixels, scale 2), then the
            # pointer moves away so that nothing shows as hovered. The analysis lives in the
            # application's memory, so each launch asks for it again.
            xdotool mousemove --window "$wid" 1403 678 click 1
            sleep 8
            xdotool mousemove --window "$wid" 2300 1580
            sleep 1
        fi
        import -window "$wid" "$out/$name-$1.png"
        echo "  $name-$1.png"
        if [ "$name" = dashboard ]; then
            # The review window (Ctrl+O), on its first step.
            xdotool windowfocus --sync "$wid" key "ctrl+o"
            sleep 3
            xdotool mousemove --window "$wid" 2300 1580
            sleep 1
            import -window "$wid" "$out/review-$1.png"
            echo "  review-$1.png"
            xdotool windowfocus --sync "$wid" key Escape
            sleep 1
        fi
    done
    quit
    # The first-run guide, on its own launch.
    launch "$out/desktop-$1.log" --onboarding
    sleep 5
    import -window "$wid" "$out/onboarding-$1.png"
    echo "  onboarding-$1.png"
    quit
}
capture light
capture dark

run slimmy daemon stop || true
