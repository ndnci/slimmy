# Desktop application

`slimmy-desktop` is a native application built with [GPUI](https://www.gpui.rs/). It shows
what takes space, lets you review and approve every change, and controls the
[daemon](./daemon.md). It is included in the **desktop** edition only.

```sh
slimmy-desktop                 # open the window
slimmy-desktop --background    # start in the tray without a window (used at login)
slimmy-desktop --onboarding    # show the first-run guide again
```

The application is a client. When the daemon runs, it shows the daemon's state and sends it
orders; closing the window never stops the daemon or cuts access to managed folders. When the
daemon does not run, the application does the work itself, taking the same machine-wide lock as
the CLI and the daemon so that two programs can never change the same data at once.

Only one copy of the application runs for each user. Starting it again (from the applications
menu, or with `slimmy-desktop`) shows the window of the one already running.

## The window

The window draws its own title bar with the usual buttons (minimize, maximize or restore,
close) where the desktop leaves decorations to applications, as GNOME on Wayland does.
Drag the title bar to move the window, double-click it to maximize, right-click it for the
window menu, and drag an edge or a corner to resize it.

**Closing the window** (`appearance.keep_running`, on by default) keeps the application
running: an operation it started goes on, and the tray icon stays. Open the window again from
the tray or the applications menu; quit from the tray menu. With the option off, closing the
window quits. While an operation runs, Slimmy asks first, then stops it at its next safe point.
Without a tray, closing the window during an operation lets the operation finish, with a
notification, before the application quits.

If an operation was interrupted (a crash, a power cut), it is finished or undone at the next
start, before anything else, as `slimmy repair` would: by the daemon when it runs, otherwise by
the application. The application also mounts the managed folders again when the daemon does
not run.

## First run

The first-run guide opens in a smaller window, centred on the screen, and changes nothing until
you start the optimization:

1. What Slimmy does, and what it never does without you.
2. The language.
3. The volumes found, and what Slimmy can do on each one: compress through a store, use the
   filesystem's own compression, or analysis only.
4. Which folders to scan (your home folder by default): keep the ones that hold your projects
   for a faster scan. The scan is read-only and can be stopped at any time.
5. The scan, with its figures as it runs.
6. What could be saved (estimated), and the part that tools could rebuild.
7. What was found, by kind and by ecosystem.
8. What Slimmy may do: compress, share identical files, and, only if you turn it on, delete
   rebuildable content.
9. The plan, which you can review as described in [Reviewing a plan](#reviewing-a-plan).
10. How to move the folders, then the confirmation. Optimizing starts here.
11. The optimization, which can be paused or cancelled.
12. The results, measured on disk.
13. Whether to keep doing it automatically, and in which folders, and whether to be told
    about new versions. Deleting is not offered here: automatic work never deletes.

## Screens

| Screen | Shortcut | What it shows |
|---|---|---|
| Dashboard | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>1</kbd> | Space saved now (measured), what can be given back, disk usage, the daemon's state, the largest opportunities |
| Projects | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>2</kbd> | Projects and caches found, approval and protection, managed folders and their restoration |
| Docker | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>3</kbd> | Images, containers, volumes, networks and build cache, with what protects each one |
| Storage | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>4</kbd> | Volumes, the storage methods available on each, managed folders and their stores |
| Activity | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>5</kbd> | The history of operations with measured sizes, and the daemon's recent log |
| Settings | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>6</kbd> or <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>,</kbd> | Every option of the [configuration](../reference/configuration.md) |

<div class="sl-shots">
<Screenshot name="dashboard" alt="Dashboard screen of Slimmy" caption="Dashboard: measured savings, disk usage and what could still be saved." />
<Screenshot name="review" alt="Review window of Slimmy" caption="The review window, one step at a time, before anything changes." />
<Screenshot name="projects" alt="Projects screen of Slimmy" caption="Projects: what was found in each project, and what is managed." />
<Screenshot name="docker" alt="Docker screen of Slimmy" caption="Docker: images, containers, volumes and build cache, read from the Engine." />
<Screenshot name="storage" alt="Storage screen of Slimmy" caption="Storage: volumes, the methods available on each, and the stores." />
<Screenshot name="activity" alt="Activity screen of Slimmy" caption="Activity: every operation, with the sizes measured before and after." />
<Screenshot name="settings" alt="Settings screen of Slimmy" caption="Settings: every option of the configuration." />
<Screenshot name="onboarding" alt="First-run guide screen of Slimmy" caption="The first-run guide, which changes nothing until its last step." />
</div>

The screenshots are taken by the [Screenshots workflow](https://github.com/ndnci/slimmy/actions/workflows/screenshots.yml)
on a GitHub-hosted runner, in English, with real projects built there and the runner's own
Docker Engine. It runs again whenever the desktop application or its texts change: on a pull
request, the description shows the screens that changed (before, after and the pixels that
differ); after a merge to `main`, the new images are stored on the
[`screenshots` branch](https://github.com/ndnci/slimmy/tree/screenshots), so that they always
show the current version.

Other shortcuts: <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>O</kbd> opens the review of the plan,
<kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>R</kbd> or <kbd>F5</kbd> refreshes,
<kbd>Esc</kbd> closes a dialog, <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>W</kbd> closes the window,
<kbd>F11</kbd> switches to full screen,
<kbd>Tab</kbd> and <kbd>Shift</kbd> + <kbd>Tab</kbd> move the focus.

## Reviewing a plan

The dashboard sums up the plan built from the last scan in one line (what could be saved, in
how many folders). **Review and optimize**, or <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>O</kbd>,
opens it in a window of steps; nothing has changed until its last step:

1. **What Slimmy may do**: compression, sharing identical files, deletions, Docker.
2. **Folders**: every proposed compression and sharing, one line each, with its estimated
   saving. Small icons say why it is proposed and whether it can be undone; rest the pointer
   on one for the words. Groups of more than ten lines start closed; the chevron opens them.
3. **Deletions**, when the plan offers any. Deleting a rebuildable folder is never ticked for
   you, and each deletion is ticked one by one, which is the only confirmation it needs.
4. **Confirm**: how folders move, and what each disk should get back. **Optimize now**
   carries out what is ticked.

Estimates are labelled as such; the history afterwards shows sizes measured on disk.
**Optimize now** in a project's details opens the same window for that project alone.

A folder that holds files another user owns (most often `root`, because a Docker container
created them) cannot be moved or deleted by you, and a move would stop halfway. The plan lists
**Give the files back to you** first for it: the system asks for the administrator's password
in its own dialog (Slimmy never sees it), makes you the owner again, and the actions that
needed it follow. The same fix is offered in the activity log next to the failure, and
**Give all back** next to the history filter fixes every such folder at once, with one password
at most. To keep it from happening, run the container with your user (`user: "${UID}:${GID}"` in Compose).

* The box at the top selects or clears every compression and deduplication at once, and each
  category has its own box. A box that is partly ticked shows a dash. Deletions are never part
  of these boxes.
* Click a line, then <kbd>Shift</kbd>-click another, to tick or untick every line between
  them.
* Long lists have a scrollbar that can be dragged, or clicked to jump.

Before starting, choose how folders move into their stores
([how it works](./compression.md#how-a-folder-becomes-a-store)):

* **Space-saving** (recommended) moves files in small batches, each verified before its
  originals are deleted, so it needs very little free space and the disk never fills up. Each
  folder is unavailable while it moves.
* **Copy first** copies each folder whole and verifies it before switching. The folder stays
  usable until then, but the disk needs room for the whole store.

When the store would not fit, the copy is disabled, with the space it would need.

## Tray icon and notifications

On Linux the application puts an icon in the tray (StatusNotifierItem: KDE Plasma, GNOME with
the [AppIndicator extension](https://extensions.gnome.org/extension/615/appindicator-support/),
and most other desktops). From there you can open the window, see the space saved, start a scan,
pause or resume the operation in progress, and quit the application (the daemon keeps
running). When no tray is available, closing the window quits the application; the daemon
keeps running. There is no tray icon on macOS and Windows yet.

Notifications report the end of an automatic run with the space saved, errors, and volumes
that run short of space. Each kind can be turned off in **Settings → Notifications**.
Notifications of the same kind do not pile up: on Linux the last one is updated and counts
them, "(3)"; elsewhere a kind is shown at most once every ten minutes, and the next one says how
many came meanwhile. Several folders that cannot be opened at once make a single notification.

While the window is open, what happens shows at its bottom right instead: the operation in
progress with its progress bar (and pause and cancel when it can stop safely), what the
automatic work is doing, and each result with what can be done next. Information goes away
after a few seconds, not while the pointer rests on it; errors stay until closed. An operation
asked for while the automatic work runs waits for it and starts by itself.

## Appearance and accessibility

* Light, dark, or following the system (`appearance.theme`).
* Text size from 80 % to 160 % (`appearance.text_scale`).
* Reduced motion (`appearance.reduce_motion`).
* Every action is reachable from the keyboard, and colour is never the only way information
  is shown. Text colours meet WCAG AA contrast in both themes; a test checks it.
* Screen-reader support goes through GPUI's AccessKit integration and is limited by it.

The interface is available in English, French, German, Spanish, Italian, Portuguese, Turkish,
Russian, Chinese and Japanese. It follows the system language unless you choose one in
**Settings → Language**.
