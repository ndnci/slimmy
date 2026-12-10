# Getting started

This page takes you from installation to a first optimization in a few minutes. Nothing
changes on your disk until you approve a plan.

## 1. Install

On Linux, for your user only (no root):

```sh
curl -fsSL https://raw.githubusercontent.com/ndnci/slimmy/main/scripts/install.sh | sh
```

Read the script first if you prefer — it is short and [documented](./install-linux.md). Other
systems and packages are described in [Installation](./installation.md).

Transparent compression needs FUSE 3 (`sudo apt install fuse3` or `sudo dnf install fuse3`).
Scanning, Docker management and cleanup work without it.

## 2. With the desktop application

Open **Slimmy** from your applications menu. A short guide walks you through:

1. choosing your language;
2. checking what your disks can do;
3. **Scan my computer** — real progress, from the real scan;
4. what could be saved, by category and ecosystem;
5. what Slimmy may do (compress, share identical files, delete rebuildable content);
6. the plan, line by line;
7. **Optimize now**, with detailed progress;
8. the results, measured on disk;
9. turning on automatic optimization for the folders you approve.

You can stop at any step; nothing is changed before step 7.

## 3. With the command line

```sh
slimmy scan                 # read-only: what takes space, what could be saved
slimmy optimize --dry-run   # the plan, without doing anything
slimmy optimize             # the plan, then a confirmation, then the work
slimmy status               # what is managed and what was saved, measured
```

To let the background service keep approved folders optimized:

```sh
slimmy projects add ~/code   # approve a folder for automatic work
slimmy daemon install        # start the daemon with your session
```

## 4. Undo

Any optimized folder can go back to being an ordinary folder:

```sh
slimmy projects restore ~/code/app/node_modules
slimmy projects restore --all
```

## Next

* [Desktop application](./desktop.md)
* [Automatic optimization](./automatic-optimization.md)
* [Command-line reference](../reference/cli.md)
