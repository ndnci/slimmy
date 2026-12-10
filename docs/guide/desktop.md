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

## First run

The onboarding guide walks through five things, and changes nothing until the last step:

1. What Slimmy does, and what it never does without you.
2. The volumes found, and what Slimmy can do on each one: compress through a store, use the
   filesystem's own compression, or analysis only.
3. A scan of your home folder (read-only, stoppable at any time).
4. What was found, by kind, with the part that tools could rebuild.
5. Your choices: which folders are approved for automatic work, and whether to compress and
   share identical files there. Deleting is not offered here: automatic work never deletes.

## Screens

| Screen | Shortcut | What it shows |
|---|---|---|
| Dashboard | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>1</kbd> | Space saved (measured), disk usage, the daemon's state, the largest opportunities |
| Projects | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>2</kbd> | Projects and caches found, approval and protection, managed folders and their restoration |
| Docker | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>3</kbd> | Images, containers, volumes, networks and build cache, with what protects each one |
| Storage | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>4</kbd> | Volumes, the storage methods available on each, managed folders and their stores |
| Activity | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>5</kbd> | The history of operations with measured sizes, and the daemon's recent log |
| Settings | <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>6</kbd> or <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>,</kbd> | Every option of the [configuration](../reference/configuration.md) |

<div class="sl-shots">
<Screenshot name="dashboard" alt="Dashboard screen of Slimmy" caption="Dashboard: measured savings, disk usage and what could still be saved." />
<Screenshot name="projects" alt="Projects screen of Slimmy" caption="Projects: what was found in each project, and what is managed." />
<Screenshot name="docker" alt="Docker screen of Slimmy" caption="Docker: images, containers, volumes and build cache, read from the Engine." />
<Screenshot name="storage" alt="Storage screen of Slimmy" caption="Storage: volumes, the methods available on each, and the stores." />
<Screenshot name="activity" alt="Activity screen of Slimmy" caption="Activity: every operation, with the sizes measured before and after." />
<Screenshot name="settings" alt="Settings screen of Slimmy" caption="Settings: every option of the configuration." />
<Screenshot name="onboarding" alt="First-run guide screen of Slimmy" caption="The first-run guide, which changes nothing until its last step." />
</div>

The screenshots are taken by the [Screenshots workflow](https://github.com/ndnci/slimmy/actions/workflows/screenshots.yml)
on a GitHub-hosted runner, with real projects built there and the runner's own Docker Engine.

Other shortcuts: <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>R</kbd> or <kbd>F5</kbd> refreshes,
<kbd>Esc</kbd> closes a dialog, <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>W</kbd> closes the window,
<kbd>Tab</kbd> and <kbd>Shift</kbd> + <kbd>Tab</kbd> move the focus.

## Reviewing a plan

**Review & optimize** builds a plan from the last scan and shows every proposed action with
its estimated saving, its risk and whether it can be undone. Nothing has changed at that
point. Compression and deduplication are selected by default; deleting a rebuildable folder is
listed only when you ask for it, and each deletion must be ticked one by one. Estimates are
labelled as such; the history afterwards shows sizes measured on disk.

## Tray icon and notifications

On Linux the application puts an icon in the tray (StatusNotifierItem: KDE Plasma, GNOME with
the [AppIndicator extension](https://extensions.gnome.org/extension/615/appindicator-support/),
and most other desktops). From there you can open the window, see the space saved, start a scan,
pause or resume the operation in progress, and quit the application (the daemon keeps
running). When no tray is available, closing the window quits the application; the daemon
keeps running. There is no tray icon on macOS and Windows yet.

Notifications report the end of an automatic run with the space saved, errors, and volumes
that run short of space. Each kind can be turned off in **Settings → Notifications**.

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
