#!/bin/sh
# Capture the desktop application's screens, light and dark, on a CI runner.
#
#   screenshots.sh BIN_DIR OUT_DIR
#
# Builds a demo workspace (real projects, really built, really scanned and optimized), starts
# the daemon, opens slimmy-desktop on a virtual X display with software rendering, and saves
# every screen as OUT_DIR/<screen>-<light|dark>.png. Meant for a disposable CI machine: it uses
# sudo, and that machine's Docker daemon to have something to show on the Docker screen. Never
# run it on a machine whose files or Docker resources matter.
#
# Two captures of the same commit give the same images, so that a pull request's preview shows
# only the screens it really changes:
#
# - The demo machine has a disk of its own. Slimmy runs in a mount namespace whose root is a
#   fixed-size ext4 image; the runner's system directories are overlays on top of it, which
#   Slimmy does not count as disks. The Storage screen shows that disk, not the runner's disks
#   and their changing usage. A PID namespace gives the daemon the same process number, and
#   the runner takes a fixed host name, which Docker reports.
# - Time is fixed with libfaketime: each step runs at a set moment of a fixed day and the demo
#   files carry a fixed modification time. The optimization runs with a stopped clock, so the
#   durations it records (0.0 s) do not depend on how fast the runner is at that moment.
# - The demo content is pinned: Rust toolchain and crates, npm packages as published before a
#   fixed date, exact Python and Composer packages, Docker images by digest.
# - Animations are off (appearance.reduce_motion), so the daemon's status dot does not pulse.
set -eu

# The fixed day (UTC): the demo files are written at 08:30, the first scan runs at 09:00, the
# optimization at 09:02, the daemon and the application at 09:10.
built="2026-12-01 08:30:00"
npm_before="2026-12-01T00:00:00Z"
rust_toolchain=1.100.1
# The daemon's process number follows this one in the demo machine's PID namespace.
pid_base=2316

say() { printf '\n== %s\n' "$*"; }

# ─────────────────────────────── On the runner, as its user ───────────────────────────────
on_runner() { # bin out
    [ "${CI:-}" = "true" ] || { echo "error: this script is meant for a disposable CI machine" >&2; exit 1; }
    bin=$(cd "$1" && pwd)
    mkdir -p "$2"
    out=$(cd "$2" && pwd)
    script="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
    exec sudo unshare --mount --pid --fork --propagation private -- \
        sh "$script" --machine "$bin" "$out" "$(id -u)" "$(id -g)" "$HOME" "$RUNNER_TEMP"
}

# ──────────────────────── As root, first process of the namespaces ────────────────────────
# Builds the demo machine: the demo disk at /, the runner's system directories and home as
# overlays (their writes stay in memory), fresh /proc and /tmp, the runner's /dev, /sys, /run.
make_machine() { # bin out uid gid user_home temp
    bin=$1 out=$2 uid=$3 gid=$4 user_home=$5 temp=$6
    script="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
    # Outside the directories the demo machine shows, so that its mounts stay hidden there.
    work=/mnt/demo-machine
    # The Docker screen shows the Docker host's name, which differs from one runner to the next.
    hostname devbox
    grep -q ' devbox$' /etc/hosts || echo '127.0.1.1 devbox' >>/etc/hosts
    mkdir -p "$work"
    mount -t tmpfs -o size=6g,mode=755 demo-layers "$work"
    disk="$temp/demo-disk.img"
    rm -f "$disk"
    truncate -s 256G "$disk"
    # A fixed UUID and directory hash seed: the same directory order on every run.
    mkfs.ext4 -q -F -L demo -U 5e1f2c3d-0000-4000-8000-000000000001 \
        -E hash_seed=5e1f2c3d-0000-4000-8000-000000000002,lazy_itable_init=1,lazy_journal_init=1,nodiscard "$disk"
    # A loop device of a fixed number: its name shows on the Storage screen.
    device=/dev/loop64
    [ -e "$device" ] || mknod -m 660 "$device" b 7 64
    if ! losetup "$device" "$disk"; then
        echo "warning: $device is not available; the Storage screen will show another device" >&2
        device=$(losetup --find --show "$disk")
    fi
    r="$work/root"
    mkdir -p "$r"
    mount -o noinit_itable "$device" "$r"
    for entry in /*; do
        name=${entry#/}
        if [ -L "$entry" ]; then
            ln -s "$(readlink "$entry")" "$r/$name"
        elif [ -d "$entry" ]; then
            mkdir -p "$r/$name"
            case $name in
                proc | sys | dev | run | tmp | home | boot | mnt | media | lost+found | cdrom) ;;
                *) layer "$entry" "$r/$name" ;;
            esac
        fi
    done
    # The runner's home (toolchains, this checkout and its build) and the demo user's home.
    mkdir -p "$r$user_home" "$r/home/demo"
    layer "$user_home" "$r$user_home"
    chown "$uid:$gid" "$r/home/demo"
    mount -t proc proc "$r/proc"
    mount --rbind /sys "$r/sys"
    mount --rbind /dev "$r/dev"
    mount --rbind /run "$r/run"
    mount -t tmpfs -o mode=1777 tmp "$r/tmp"
    mkdir -m 1777 "$r/tmp/.X11-unix"
    status=0
    chroot "$r" setpriv --reuid="$uid" --regid="$gid" --init-groups -- \
        env -i PATH="$user_home/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin" \
        HOME=/home/demo USER_HOME="$user_home" CI=true LANG=C.UTF-8 TZ=UTC \
        sh "$script" --demo "$bin" /tmp/screenshots || status=$?
    cp "$r/tmp/screenshots/"* "$out/" 2>/dev/null || true
    chown -R "$uid:$gid" "$out"
    exit "$status"
}
layer() { # lower mount_point
    upper="$work/layers$1"
    mkdir -p "$upper/upper" "$upper/work"
    mount -t overlay overlay -o "lowerdir=$1,upperdir=$upper/upper,workdir=$upper/work" "$2"
}

# ──────────────────────── On the demo machine, as the runner's user ────────────────────────
on_demo_machine() { # bin out
    bin=$1 out=$2
    mkdir -p "$out"
    export RUSTUP_HOME="$USER_HOME/.rustup" CARGO_HOME="$USER_HOME/.cargo" CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never
    export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share" XDG_STATE_HOME="$HOME/.local/state"
    export XDG_CACHE_HOME="$HOME/.cache" XDG_RUNTIME_DIR="$HOME/run" SLIMMY_LANG=en
    mkdir -p "$HOME/code" "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME/fontconfig"
    chmod 700 "$XDG_RUNTIME_DIR"
    export PATH="$bin:$PATH"
    printf '#!/bin/sh\nunset LD_PRELOAD FAKETIME FAKETIME_DONT_FAKE_MONOTONIC NO_FAKE_STAT\nexec "%s/slimmy-fs" "$@"\n' "$bin" >/tmp/slimmy-fs
    chmod +x /tmp/slimmy-fs

    say "The demo machine's disks"
    findmnt -rno TARGET,SOURCE,FSTYPE,SIZE,USED -t ext2,ext3,ext4,xfs,btrfs,vfat,fuseblk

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

    say "Demo projects"
    # Each project in a subshell: a failing step stops the script (set -e does not look inside &&).
    cd "$HOME/code"
    ( # Rust: a small web service, built with a pinned toolchain and pinned crates.
        cargo +"$rust_toolchain" new --quiet orders-api
        cd orders-api
        cat >>Cargo.toml <<'EOF'
serde = { version = "1", features = ["derive"] }
serde_json = "1"
regex = "1"
clap = { version = "4", features = ["derive"] }
EOF
        # The versions of the lock file; Cargo completes it (dependencies, checksums) and keeps them.
        {
            echo 'version = 4'
            for crate in aho-corasick@1.1.5 anstream@1.0.1 anstyle@1.0.15 anstyle-parse@1.0.1 anstyle-query@1.1.6 \
                anstyle-wincon@3.0.12 clap@4.6.10 clap_builder@4.6.10 clap_derive@4.6.9 clap_lex@1.1.2 \
                colorchoice@1.0.6 heck@0.5.0 is_terminal_polyfill@1.70.2 itoa@1.0.19 memchr@2.8.4 \
                once_cell_polyfill@1.70.2 proc-macro2@1.0.107 quote@1.0.47 regex@1.13.2 regex-automata@0.4.19 \
                regex-syntax@0.8.12 serde@1.0.230 serde_core@1.0.230 serde_derive@1.0.230 serde_json@1.0.157 \
                strsim@0.11.1 syn@3.0.10 unicode-ident@1.0.27 utf8parse@0.2.2 windows-link@0.101.0 \
                windows-sys@0.101.0 zmij@1.0.23; do
                printf '\n[[package]]\nname = "%s"\nversion = "%s"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n' \
                    "${crate%@*}" "${crate#*@}"
            done
        } >Cargo.lock
        cargo +"$rust_toolchain" build --quiet
    )
    ( # JavaScript: a Vite and React front end, installed as npm had it on the fixed day.
        mkdir storefront
        cd storefront
        cat >package.json <<'EOF'
{ "name": "storefront", "private": true, "type": "module",
  "dependencies": { "react": "^19.0.0", "react-dom": "^19.0.0", "zod": "^3.24.0", "date-fns": "^4.1.0" },
  "devDependencies": { "vite": "^6.0.0", "typescript": "^5.7.0", "@vitejs/plugin-react": "^4.3.0", "eslint": "^9.0.0" } }
EOF
        # The lock file is resolved with a cache of its own: the registry's package documents,
        # which change every day, stay out of ~/.npm, which keeps the installed packages only.
        npm install --package-lock-only --silent --no-audit --no-fund --no-update-notifier \
            --before="$npm_before" --cache=/tmp/npm-resolve
        npm ci --silent --no-audit --no-fund --no-update-notifier
    )
    ( # Python: a data notebook with its virtual environment, exact versions.
        mkdir forecasting
        cd forecasting
        printf 'numpy==2.5.5\npandas==3.1.2\npython-dateutil==4.0.0\ntzdata==2026.6\n' >requirements.txt
        python3 -m venv .venv
        # Byte code checked by hash rather than by time; the index pages pip caches change with
        # every release, so its cache stays out of the demo home.
        SOURCE_DATE_EPOCH=$(date -d "$built" +%s) PIP_DISABLE_PIP_VERSION_CHECK=1 \
            .venv/bin/pip install --quiet --cache-dir=/tmp/pip-cache -r requirements.txt
    )
    ( # PHP: a Composer project, exact versions for the runner's PHP 8.3. Its cache holds
        # Packagist's package lists, which change every day: it stays out of the demo home.
        mkdir billing
        cd billing
        COMPOSER_CACHE_DIR=/tmp/composer-cache composer require --quiet --no-interaction \
            symfony/console:7.4.26 symfony/http-client:7.4.26 monolog/monolog:3.13.0 psr/container:2.0.2 \
            psr/log:3.0.2 symfony/deprecation-contracts:3.8.1 symfony/http-client-contracts:3.8.1 \
            symfony/polyfill-ctype:1.37.0 symfony/polyfill-intl-grapheme:1.44.1 symfony/polyfill-intl-normalizer:1.43.0 \
            symfony/polyfill-mbstring:1.44.1 symfony/polyfill-php83:1.44.1 symfony/service-contracts:3.8.1 \
            symfony/string:7.4.26
    )
    cd "$HOME"

    say "Docker resources on this runner"
    alpine=alpine:3.21@sha256:bc21487101ae47172509130ee1092cc273a831968d64b617776d1f69c81e42ab
    for image in "$alpine" \
        node:22-alpine@sha256:2dcba0c1231f6aeb65339ab6c76a46f4c1e5f697de5a48243abdcbf50edbc498 \
        postgres:17-alpine@sha256:69bacad2d537e24ac7f3e54cf875c3f0c2e8a985a40db3f63d27ab777748cd67 \
        redis:7-alpine@sha256:7f7d30b7fdd09467bac58198a1f166dd69789d348d4fe859cccb20e0cf287fbe; do
        docker pull --quiet "${image%%:*}@${image#*@}" >/dev/null
        docker tag "${image%%:*}@${image#*@}" "${image%@*}"
        echo "${image%@*}"
    done
    docker volume create demo-pgdata >/dev/null
    docker create --name demo-old-worker alpine:3.21 true >/dev/null
    mkdir -p /tmp/demo-build && printf 'FROM %s\nRUN echo built >/built\n' "$alpine" >/tmp/demo-build/Dockerfile
    docker build --quiet -t demo-tool /tmp/demo-build >/dev/null

    # Every demo file carries the same modification time, the morning of the fixed day.
    find "$HOME" -xdev -exec touch -h -d "$built" {} +

    say "Slimmy: approve, scan, optimize"
    clock_at "2026-12-01 09:00:00"
    run slimmy config set general.onboarded true
    run slimmy config set appearance.tray_icon false
    run slimmy config set appearance.reduce_motion true
    run slimmy config set automation.enabled true
    run slimmy projects add "$HOME/code"
    projects "$HOME/code"
    run slimmy scan >/dev/null
    clock_at "2026-12-01 09:02:00" stopped
    if ! run slimmy optimize --yes; then
        # What the FUSE helpers said: a failed mount, for instance.
        find "$XDG_DATA_HOME" -name mount.log -size +0 -exec sh -c 'for f; do echo "-- $f"; tail -n 20 "$f"; done' sh {} +
    fi
    clock_at "2026-12-01 09:10:00"
    projects "$HOME/code"
    # Nothing else starts a process in this namespace meanwhile: the daemon's number is fixed.
    echo "$pid_base" | sudo tee /proc/sys/kernel/ns_last_pid >/dev/null
    run slimmy daemon start
    projects
    run slimmy status

    say "Screens"
    # Twice the usual density, for sharp images: the 1180 × 800 window becomes 2360 × 1600 pixels.
    Xvfb :99 -screen 0 2560x1760x24 -nolisten tcp &
    export DISPLAY=:99
    sleep 2
    vulkaninfo --summary 2>/dev/null | grep -E "deviceName|driverName" || true
    capture light
    capture dark

    run slimmy daemon stop || true
}

# The Slimmy processes started next see this moment and no other: the wall clock is frozen.
# With `stopped`, the monotonic clock is frozen too, which fixes the durations they measure.
clock_at() { # "YYYY-MM-DD hh:mm:ss" [stopped]
    clock=$1
    monotonic=1
    if [ "${2:-}" = stopped ]; then monotonic=0; fi
}
# Slimmy runs with a clean environment: the runner's own variables (ANDROID_HOME and the like)
# would point the scan at its preinstalled SDKs. The FUSE helpers (SLIMMY_FS_BIN) keep the real
# clock: they show no time, and the standard library does not accept libfaketime's clocks there.
run() {
    env -i PATH="$bin:/usr/local/bin:/usr/bin:/bin" HOME="$HOME" LANG=C.UTF-8 TZ=UTC SLIMMY_LANG=en \
        XDG_CONFIG_HOME="$XDG_CONFIG_HOME" XDG_DATA_HOME="$XDG_DATA_HOME" XDG_STATE_HOME="$XDG_STATE_HOME" \
        XDG_CACHE_HOME="$XDG_CACHE_HOME" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        DISPLAY="${DISPLAY:-}" GPUI_X11_SCALE_FACTOR=2 \
        LD_PRELOAD=/usr/lib/x86_64-linux-gnu/faketime/libfaketimeMT.so.1 FAKETIME="$clock" \
        FAKETIME_DONT_FAKE_MONOTONIC="$monotonic" NO_FAKE_STAT=1 SLIMMY_FS_BIN=/tmp/slimmy-fs "$@"
}
# Scan (the given directories, or everywhere), and log what it finds: each target's measured
# size and estimate.
projects() {
    run slimmy --json scan "$@" | python3 -c '
import json, sys
report = json.load(sys.stdin)
for p in report["projects"]:
    print(p["name"], p["ecosystems"], p["manifests"], p["vcs"])
for t in [t for p in report["projects"] for t in p["targets"]] + report["global_caches"]:
    print("  ", t["path"], t["tier"], t["size"], t["estimate"])
print("estimate:", report["estimate"])'
}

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

case "${1:-}" in
    --machine)
        shift
        make_machine "$@"
        ;;
    --demo)
        shift
        on_demo_machine "$@"
        ;;
    *) on_runner "$@" ;;
esac
