# Slimmy — English (source language and fallback).
#
# Identifiers are stable: never rename one without updating the code and every language.
# Text in { $braces } is a variable and must be kept as it is.
# Command names, option names and configuration keys (slimmy optimize, --yes,
# automation.enabled) are typed by the user and are never translated.

app-name = Slimmy
app-tagline = More free disk space, automatically and safely.

## Units

unit-b = B
unit-kib = KiB
unit-mib = MiB
unit-gib = GiB
unit-tib = TiB
unit-pib = PiB
unit-hour = h
unit-minute = min
unit-second = s

## Counts

count-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
count-projects = { $count ->
    [one] { $count } project
   *[other] { $count } projects
}
count-directories = { $count ->
    [one] { $count } directory
   *[other] { $count } directories
}
count-actions = { $count ->
    [one] { $count } action
   *[other] { $count } actions
}
count-warnings = { $count ->
    [one] { $count } warning
   *[other] { $count } warnings
}

## Notifications

notice-optimized = Slimmy freed { $size } in your approved folders.
notice-compacted = Slimmy gave back { $size } that deleted or rewritten files still took.
notice-rewritten = { $path } is rewritten all the time ({ $size } a day). An ordinary folder would suit it better: Slimmy can restore it.
notice-action-failed = Slimmy could not optimize { $path }. It was left as it was; the activity log says why.
notice-mount-failed = { $path } could not be mounted. Its data is safe; run “slimmy repair”.
notice-mounts-failed = { $count } managed folders could not be mounted. Their data is safe; run “slimmy repair”.
notice-disk-pressure = { $path } is almost full: { $size } left.
notice-disk-writes = Much more than usual is written to the disk { $path }: about { $size } a day. “slimmy disk” shows the details.
notice-disk-wear = The disk { $path } is wearing out. “slimmy disk” shows the details.
notice-cycle-failed = Slimmy could not finish optimizing. What could not be done was left as it was; the activity log says why.
notice-cycle-started = Slimmy is checking your approved folders.
time-in = in { $span }
time-ago = { $span } ago
time-soon = in a moment
time-just-now = just now

## Common words and labels

label-error = error:
label-warning = warning:
word-yes = yes
word-no = no
word-free = free
confirm-choices = [y/N]
confirm-yes = yes
confirm-needs-yes = This command needs a confirmation. Run it in a terminal, or add --yes once you have checked what it does.
progress-remaining = about { $time } left
list-more = { $count ->
    [one] … and { $count } more
   *[other] … and { $count } more
}
dry-run-note = Nothing was changed.

## Table columns

column-action = Action
column-activity = Activity
column-backend = Method
column-content = Content
column-count = Count
column-created = Created
column-date = Date
column-description = Description
column-directory = Directory
column-driver = Driver
column-duration = Duration
column-ecosystem = Ecosystem
column-estimate = Estimate
column-filesystem = Filesystem
column-free = Free
column-fuse = FUSE
column-gc = Garbage collection
column-id = ID
column-image = Image
column-kind = Kind
column-last-used = Last used
column-location = Location
column-name = Name
column-native-compression = Native compression
column-number = #
column-on-disk = On disk
column-outcome = Outcome
column-project = Project
column-projects = Projects
column-protection = Protected by
column-ratio = Ratio
column-reflink = Copy-on-write
column-regenerable = Regenerable
column-reversibility = Reversible
column-risk = Risk
column-rule = Rule
column-savable = Could save
column-saved = Saved
column-selected = Sel.
column-source = Source
column-state = State
column-target = Target
column-unused = Unused
column-used-by = Used by
column-volume = Volume

## Scan

scan-title = Scan
scan-summary = { $projects ->
    [one] { $files } files scanned in { $time }, { $projects } project found.
   *[other] { $files } files scanned in { $time }, { $projects } projects found.
}
scan-incomplete = The scan was interrupted: these figures are partial.
scan-on-disk = Dependencies, build output and caches on disk: { $size }
scan-savable = Could be saved without deleting anything: { $size }
scan-savable-detail = compression { $compression }, deduplication { $dedup }
scan-regenerable = Regenerable content that could be deleted on request: { $size }
scan-estimates-note = These are estimates from samples. Real savings are measured after each operation.
scan-next-step = Run “slimmy optimize --dry-run” to see the plan, or “slimmy optimize” to carry it out.

## Status

status-saved = Added up over time, as measured then: { $size }
status-gain-now = Space saved right now: { $size }
status-loss-now = The stores take { $size } more than their files would
status-unmeasured = { $count ->
    [one] 1 folder is not counted: it is not mounted, or an older version of Slimmy mounted it.
   *[other] { $count } folders are not counted: they are not mounted, or an older version of Slimmy mounted them.
}
status-store-bigger = { $path } takes { $disk } for { $content } of files
status-waste = Up to { $size } can be given back
status-compact-hint = `slimmy compact --all` gives it back now; the background service does it on its own when there is enough.
status-rewritten = { $path } is rewritten too much for a store: { $written } a day for { $content } of files
status-rewritten-hint = `slimmy projects restore { $path }` makes it an ordinary folder again, and automatic optimization then leaves it alone.
status-saved-detail = compression { $compression }, deduplication { $dedup }
status-freed-cleanup = freed by deleting regenerable content: { $size }
status-managed = { $count ->
    [one] { $count } managed directory, { $served } available
   *[other] { $count } managed directories, { $served } available
}
status-repair-hint = Run “slimmy repair” to bring them back.
status-automation-off = Automatic optimization is off. Turn it on with “slimmy config set automation.enabled true”.
status-last-scan = Last scan { $time }: { $size } could still be saved.
status-no-scan = No scan yet. Run “slimmy scan”.
state-managed = managed
state-excluded = excluded
state-disabled = disabled
state-mounted = available
state-not-mounted = not mounted
state-stale = mount helper stopped
state-obstructed = something else is at this path
state-migrating = interrupted operation
state-native = compressed by the filesystem

## Plan and apply

plan-title = Plan
plan-empty = There is nothing worth doing right now.
plan-selected = { $count ->
    [one] { $count } action selected, about { $size } to save.
   *[other] { $count } actions selected, about { $size } to save.
}
plan-unselected = { $count ->
    [one] { $count } action is offered but not selected; choose it with “slimmy apply --only”.
   *[other] { $count } actions are offered but not selected; choose them with “slimmy apply --only”.
}
plan-skipped = { $count ->
    [one] { $count } directory left out:
   *[other] { $count } directories left out:
}
plan-next-step = Run “slimmy apply” to carry out the selected actions.
apply-title = Results
apply-nothing = Nothing to do.
apply-no-plan = no saved plan; run “slimmy plan” first
apply-unknown-action = the plan has no action number { $number }
apply-downtime-note = Each directory is briefly unavailable while it is moved. Directories in use are skipped.
apply-confirm = { $count ->
    [one] Carry out { $count } action (about { $size })?
   *[other] Carry out { $count } actions (about { $size })?
}
apply-saved = Saved { $size } in { $time }.
apply-measured-note = Sizes are measured on disk before and after each action.
apply-failures = { $count ->
    [one] { $count } action failed. Nothing was lost; “slimmy history” has the details.
   *[other] { $count } actions failed. Nothing was lost; “slimmy history” has the details.
}
cleanup-explanation = Deleting is the one thing Slimmy cannot undo. Only your tools can rebuild these directories (by installing or building again).
cleanup-not-asked = Nobody is here to choose deletions, so none were selected. To delete some, run “slimmy plan --cleanup”, then “slimmy apply --only” with their numbers.
cleanup-confirm = { $count ->
    [one] Also delete { $count } regenerable directory ({ $size })?
   *[other] Also delete { $count } regenerable directories ({ $size })?
}
outcome-done = done
outcome-skipped = skipped
outcome-failed = failed
outcome-cancelled = cancelled

action-compress-native = Compress with the filesystem
action-adopt-into-store = Compress
action-dedup-files = Share identical files
action-clean-directory = Delete
action-prune-cache = Prune with its tool
action-clean-variants = Delete old builds
action-docker-remove = Remove Docker resources
action-docker-build-cache-prune = Prune the Docker build cache
action-restore = Restore
action-compact = Compact
action-fix-access = Give the files back to you
risk-low = low
risk-medium = medium
risk-high = high
reversibility-reversible = yes
reversibility-content-preserving = yes, content untouched
reversibility-requires-downtime = yes, brief pause
reversibility-irreversible = no

reason-active = in use right now
reason-deleted-instead = deleted instead
reason-rebuilt-on-next-build = in use: deleted, it is rebuilt by the next build
reason-unmovable = part of it belongs to another user (often a Docker container)
reason-failed-before = failed last time and unchanged since
reason-already-managed = already managed
reason-changed = changed since the scan
reason-disabled = turned off in the configuration
reason-experimental-backend = needs an experimental method (off by default)
reason-link-source = other directories link into it
reason-no-executor = Docker is not available
reason-not-approved = outside the approved folders
reason-not-worth-it = too little to save
reason-protected = excluded by you
reason-recently-used = used recently
reason-left-alone = left alone: rewritten too often for a store
reason-unsupported = not supported on this filesystem
reason-compressible-content = compressible content
reason-unused-regenerable = regenerable and unused
reason-worktree-orphaned = its worktree was removed from the repository: nothing will build it again
reason-worktree-branch-deleted = the branch of its worktree was deleted, usually once merged
reason-rebuildable-cache = tool cache, rebuilt on its own
reason-tool-prune = only what nothing uses any more, by the tool itself
reason-superseded-builds = old builds replaced by newer ones and unused for a week
estimate-after-run = measured afterwards
reason-duplicate-content = identical files

kind-dependencies = dependencies
kind-build-artifacts = build output
kind-project-cache = project cache
kind-global-cache = shared cache
kind-toolchain = toolchain
tier-hot = active
tier-warm = recent
tier-cold = idle

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C and C++
ecosystem-jvm = Java and JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart and Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Slimmy store
backend-btrfs-compression = Btrfs compression
backend-zfs-compression = ZFS compression
backend-ntfs-compression = NTFS compression
backend-reflink-dedup = copy-on-write sharing

phase-scan-volumes = Looking at the disks
phase-scan-discover = Looking for projects
phase-scan-measure = Measuring
phase-scan-estimate = Estimating savings
phase-scan-duplicates = Looking for identical files
phase-scan-done = Scan finished
phase-optimize-prepare = Preparing
phase-optimize-import = Compressing
phase-optimize-move = Moving files, batch by batch
phase-optimize-verify = Verifying
phase-optimize-switch = Switching over
phase-optimize-cleanup = Finishing
phase-restore-prepare = Preparing
phase-restore-export = Restoring
phase-restore-verify = Verifying
phase-restore-switch = Switching over
phase-compact = Compacting
phase-repair-search = Looking for moved mount points

warning-permission-denied = access denied
warning-unreadable = could not be read
warning-not-a-directory = not a directory
warning-skipped-mount = another filesystem, not entered
warning-skipped-other-user = belongs to another user
warning-too-deep = nested too deeply
warning-more-warnings = further warnings not listed

## Projects and managed directories

projects-title = Projects
managed-title = Managed directories
managed-none = Slimmy manages no directory yet.
projects-approved = Approved for automatic optimization
projects-excluded = Never touched
projects-added = { $path } is approved for automatic optimization.
projects-add-excluded = { $path } is excluded; remove it from scan.protected first
projects-excluded-done = Slimmy will never touch anything under { $path }.
projects-excluded-managed = { $count ->
    [one] { $count } directory under it is already managed and stays so; restore it with “slimmy projects restore”.
   *[other] { $count } directories under it are already managed and stay so; restore them with “slimmy projects restore”.
}
restore-done = { $path } is an ordinary directory again ({ $size }, { $time }).
restore-left-alone = Automatic optimization will leave it alone (automation.skip).
restore-left = { $count ->
    [one] { $count } directory is still managed.
   *[other] { $count } directories are still managed.
}

## Compression and deduplication

compression-title = Compression
compression-saved = Saved by compression, measured: { $size }
compression-settings = Codec { $codec }; levels: active { $hot }, recent { $warm }, idle { $cold }
compression-now = Managed content: { $content }, stored in { $disk }.
dedup-title = Deduplication
dedup-disabled = Deduplication is turned off in the configuration.
dedup-saved = Saved by sharing identical files, measured: { $size }
dedup-found = Last scan ({ $time }): { $files } identical files in { $groups } groups, about { $size } to share.
dedup-explanation = Identical files share their storage and stay independent: changing one never changes another.

## Verify and repair

compact-offline-note = A directory is unavailable for a moment while its store is compacted. Directories in use are skipped.
compact-done = { $path }: { $size } given back.
compact-total = Given back in total: { $size }.
update-checking = Looking for a new version…
update-up-to-date = Slimmy { $version } is the latest version.
update-none-published = No version has been published on this channel yet.
update-available = Slimmy { $version } is available (installed: { $current }).
update-notes = What is new: { $url }
update-confirm = Install Slimmy { $version } now?
update-installing = Installing Slimmy { $version }…
update-installed = Slimmy { $version } is installed.
update-daemon-restarted = The daemon now runs the new version. Managed directories stayed available throughout.
update-daemon-restart-failed = The daemon could not be restarted ({ $reason }). Restart it with slimmy daemon stop, then slimmy daemon start.
update-how-package = This copy was installed from a package. Update it with:
update-how-page = This copy is updated the way it was installed. Download the new version from:
update-how-source = This copy was built from source or copied by hand. Download the new version from:
update-check-only = Install it with slimmy update.
verify-offline-note = A directory is unavailable for a moment while it is verified. Directories in use are skipped.
verify-ok = { $path }: intact ({ $blocks } blocks, { $size }).
verify-damaged = { $count ->
    [one] { $path }: { $count } problem found.
   *[other] { $path }: { $count } problems found.
}
verify-summary-damaged = { $count ->
    [one] { $count } problem found; the files listed above are affected
   *[other] { $count } problems found; the files listed above are affected
}
repair-nothing = Nothing to repair.
repair-elsewhere = { $path }: no managed directory here. This folder is only searched for moved mount points.
repair-rolled-back = interrupted operation undone
repair-completed = interrupted operation finished
repair-returned-incomplete = put back, but some files were lost in a failed move: reinstall it with its tool
repair-mounted = available
repair-not-mounted = could not be mounted
repair-stale = mount helper is not answering
repair-failed = failed

## Daemon

daemon-running = The daemon is running (process { $pid }, since { $since }).
daemon-not-running = The daemon is not running.
daemon-already-running = The daemon is already running.
daemon-started = The daemon is running.
daemon-stopped = The daemon is stopped.
daemon-stopped-mounts = { $count ->
    [one] { $count } managed directory stays available. Nothing watches over it until the daemon runs again.
   *[other] { $count } managed directories stay available. Nothing watches over them until the daemon runs again.
}
daemon-stop-timeout = the daemon did not stop in time; it may be finishing an operation
daemon-executable-missing = the slimmyd program was not found next to slimmy or in PATH
daemon-installed = The daemon now starts with your session.
daemon-uninstalled = The daemon no longer starts with your session.
daemon-uninstall-warning = { $count ->
    [one] { $count } managed directory needs the daemon after a restart. Without it, run “slimmy repair” to make it available.
   *[other] { $count } managed directories need the daemon after a restart. Without it, run “slimmy repair” to make them available.
}
daemon-uninstall-confirm = Stop starting the daemon with your session?
daemon-working = Working: { $job }
daemon-holding = Waiting: { $reason }
daemon-idle = Idle, watching the approved folders.
daemon-idle-manual = Idle. Automatic optimization is off.
daemon-paused = Automatic work is paused until “slimmy resume”.
daemon-paused-until = Automatic work is paused until { $time }.
daemon-resumed = Automatic work continues.
daemon-next-cycle = Next check: { $time }
daemon-disk-pressure = { $path } is almost full.
pause-mounts-note = Managed directories stay available while paused.
job-scan = scan
job-apply = optimization
job-restore = restoration
job-compact = giving space back
job-automatic = automatic optimization
holding-paused = paused
holding-on-battery = on battery
holding-busy = the computer is busy
holding-low-memory = memory is low
service-not-installed = Not set to start with your session (“slimmy daemon install”).
service-installed = Set to start with your session.
service-running = Started by your session.
service-unavailable = No service manager in this session; start it with “slimmy daemon start”.
config-reload-failed = The running daemon did not take the new configuration; restart it.

## Docker

docker-title = Docker { $version } ({ $context })
docker-disabled = Docker support is turned off (docker.enabled).
docker-not-found = no Docker daemon found for this user
docker-images = Images
docker-containers = Containers
docker-volumes = Volumes
docker-networks = Networks
docker-build-cache = Build cache
docker-builders = Builders
docker-anonymous = anonymous
docker-count-resources = { $count ->
    [one] { $count } resource
   *[other] { $count } resources
}
docker-volumes-note = Volumes are listed for information. Slimmy never removes one unless you name it.
docker-volumes-never = Volumes are never part of a cleanup.
docker-coolify = Coolify runs here and cleans up after itself: tagged images, containers and networks are left to it.
docker-advice-title = Recommendations
docker-cleanup-title = Docker cleanup
docker-cleanup-empty = Nothing to remove: everything is in use, recent or protected.
docker-cleanup-cache = Build cache that can be pruned: about { $size }
docker-cleanup-estimate = At most { $size } would be freed (layers shared with kept images stay).
docker-cleanup-kept = { $count ->
    [one] { $count } unused resource is kept:
   *[other] { $count } unused resources are kept:
}
docker-cleanup-confirm = { $count ->
    [one] Remove { $count } item? This cannot be undone.
   *[other] Remove { $count } items? This cannot be undone.
}
docker-cleanup-done = Freed { $size }, measured.
docker-cache-summary = { $size } in { $count } records, { $in_use } in use.
docker-cache-gc-hint = To keep the cache bounded for good, turn on BuildKit's own garbage collection: “slimmy docker cache gc --budget 20GB”.
docker-cache-prune-confirm = Prune the build cache now? Later builds rebuild what they need.
docker-gc-needs-budget = give a budget with --budget (for example 20GB) or set docker.build_cache_budget_bytes
docker-gc-desktop = Docker Desktop keeps this setting in its own preferences (Settings, Docker Engine); Slimmy does not edit it
docker-gc-unchanged = Garbage collection is already set up this way.
docker-gc-validated = Checked with dockerd --validate.
docker-gc-not-validated = dockerd is not available here to check this file.
docker-gc-confirm = Write { $path }?
docker-gc-written = Written.
docker-gc-backup = The previous file is kept as { $path }.
docker-gc-restart = Docker reads this file when it starts. Slimmy does not restart Docker: do it when stopping your containers is acceptable.
docker-gc-how-to-write = Nothing was written. Add --write to change the file (a backup is kept).
docker-protect-title = Never removed by a cleanup
docker-protect-labels = Labels
docker-protect-images = Images
docker-protect-compose = Compose projects
docker-protect-always = Always kept as well: anything in use, recent images, and the newest versions of each repository.
docker-protect-remove-what = say what to remove: --label, --image or --compose-project
docker-volumes-remove-warning = A volume holds data that nothing can rebuild. These will be deleted if nothing uses or protects them:
docker-volumes-remove-confirm = { $count ->
    [one] Delete { $count } volume for good?
   *[other] Delete { $count } volumes for good?
}
docker-kind-image = image
docker-kind-container = container
docker-kind-network = network
docker-kind-volume = volume
docker-outcome-removed = removed
docker-outcome-gone = already gone
docker-outcome-protected = protected
docker-outcome-in-use = in use
docker-outcome-refused = refused
docker-outcome-failed = failed
protection-in-use = in use
protection-builtin = built in
protection-label = label
protection-pinned = image pattern
protection-compose-project = Compose project
protection-coolify = Coolify
protection-recent = recent
protection-rollback = kept for rollback
advice-coolify-manages-cleanup = Coolify cleans up Docker itself; let it, and use Slimmy for the build cache.
advice-log-rotation = Container logs grow without limit with this log driver unless max-size is set.
advice-build-cache-over-budget = The build cache is over its budget.
advice-build-cache-large = The build cache is large; set a budget.
advice-builder-without-gc = This builder has no garbage collection.
advice-large-image = Large image; a slimmer base or a multi-stage build would help.
advice-stopped-containers = Stopped containers hold data.
advice-unused-volumes-review = Unused volumes hold data; review them yourself with “slimmy docker volumes”.
advice-native-compression-possible = Docker's storage is on a filesystem that can compress.
advice-remote-context = This context is another machine: its disk is not this one.

## History, configuration, doctor

history-title = History
history-empty = Nothing has been done yet.
history-clear-confirm = Forget the whole history, including the savings counters?
history-cleared = { $count ->
    [one] { $count } entry removed.
   *[other] { $count } entries removed.
}
rules-builtin = built in
rules-user = yours
doctor-config = Configuration
doctor-rules = Detection rules
doctor-fuse = FUSE
doctor-mount-helper = Mount helper
doctor-fusermount = fusermount
doctor-state = State database
doctor-volume = Volume
doctor-disk = Disk
doctor-managed = Managed directories
doctor-service = Service
doctor-daemon = Daemon
doctor-docker = Docker
doctor-fuse-missing = not available: compressed stores cannot be served here
doctor-helper-missing = the slimmy-fs program was not found next to slimmy or in PATH
doctor-fusermount-missing = not found; install the fuse3 package
doctor-daemon-running = running
doctor-healthy = Everything looks healthy.
doctor-problems = Problems were found; see the lines marked ✗.

## Benchmark, uninstall, manual

benchmark-missing = the slimmy-bench tool is not installed; it ships with the source repository (cargo build -p slimmy-benchmarks)
uninstall-managed = { $count ->
    [one] Slimmy still manages { $count } directory:
   *[other] Slimmy still manages { $count } directories:
}
uninstall-choose = choose --restore-all to turn them back into ordinary directories, or --leave-managed to keep them as they are
uninstall-confirm = Remove Slimmy's service and stop its daemon?
uninstall-history-exported = History saved to { $path }.
uninstall-restored = { $path } restored.
uninstall-stopped = Uninstallation stopped here so that everything stays reachable. Free some space or close the programs using these directories, then try again.
uninstall-done = The service is removed and the daemon is stopped.
uninstall-left-managed = { $count ->
    [one] { $count } directory is still managed.
   *[other] { $count } directories are still managed.
}
uninstall-recovery = They stay available until the next restart. After that, “slimmy repair” or the standalone “slimmy-rescue” tool reads them; keep one of the two.
uninstall-data-kept = Slimmy's data is kept in { $path }; it is never deleted for you.
uninstall-packages = Remove the programs themselves with the tool you installed them with.
man-written = { $count ->
    [one] { $count } page written to { $path }.
   *[other] { $count } pages written to { $path }.
}

## Errors

error-io = A file operation failed.
error-permission-denied = Permission denied.
error-not-found = Not found.
error-no-space = Not enough free space.
error-config = The configuration is not valid.
error-invalid = This cannot be done as asked.
error-unsupported = Not supported here.
error-busy = Something is in use.
error-integrity = An integrity check failed.
error-cancelled = Cancelled.
error-refused = Refused by a safety rule.
error-protocol = The daemon and this program do not understand each other.
error-docker = Docker reported a problem.
error-db = The state database reported a problem.
error-daemon-unavailable = The daemon is not running.
error-network = A network request failed.
hint-busy = Close the programs using it, or wait for the running operation, then try again.
hint-daemon-unavailable = Start it with “slimmy daemon start”.
hint-no-space = Nothing was changed. Free some space and try again.
hint-protocol = Restart the daemon so that both are the same version.
hint-integrity = Nothing was changed by this check. Restore the affected files from their source.

## Command descriptions

help-scan = Find what takes space and estimate what can be saved, without changing anything
help-status = Show what Slimmy manages, what it saved and what the daemon is doing
help-optimize = Scan, show the plan, and carry it out after confirmation
help-plan = Build the plan of the last scan and save it for “slimmy apply”
help-apply = Carry out the plan saved by “slimmy plan”
help-projects = Projects and directories: list, approve, exclude, restore
help-projects-list = Projects of the last scan and directories Slimmy manages
help-projects-add = Approve a folder for automatic optimization
help-projects-exclude = Never touch anything under a folder
help-projects-restore = Turn managed directories back into ordinary ones
help-compression = Transparent compression
help-compression-status = Show the current state and measured savings
help-dedup = Deduplication
help-dedup-status = Show the current state and measured savings
help-daemon = The background service
help-daemon-start = Start the background service
help-daemon-stop = Stop it; managed directories stay available
help-daemon-status = Show what it is doing
help-daemon-install = Start it with your session from now on
help-daemon-uninstall = Stop starting it with your session
help-pause = Hold automatic work back
help-resume = Let automatic work continue
help-docker = Docker and BuildKit: analysis and selective cleanup
help-docker-scan = List images, containers, volumes, networks and build cache with what protects each
help-docker-status = Summarize Docker's disk usage and recommendations
help-docker-cleanup = Remove unused images and, when asked, stopped containers and unused networks
help-docker-protect = Show or change what a cleanup never removes
help-docker-cache = Build cache: usage, pruning, and BuildKit's own garbage collection
help-docker-cache-status = Show the build cache and the builders
help-docker-cache-prune = Ask BuildKit to prune its cache now
help-docker-cache-gc = Turn on BuildKit's own garbage collection in Docker's daemon.json
help-docker-volumes = List volumes; remove only those named explicitly
help-history = What was done, with measured sizes
help-config = Read or change the configuration
help-config-show = Print the whole configuration
help-config-get = Print one value
help-config-set = Change one value; the result is validated before it is saved
help-config-path = Print where the configuration file is
help-config-rules = List the detection rules, built in and yours
help-doctor = Check that this machine and this installation are healthy
help-verify = Read every stored block back and check it
help-compact = Give back the space of data that managed directories no longer use
help-update = Look for a new version of Slimmy and install it
help-repair = Finish or undo interrupted operations and bring managed directories back
help-tune = Tool settings that keep space from being used in the first place
help-tune-list = The settings offered for the tools on this machine, and their state
help-tune-apply = Set one in the tool's configuration file, remembering what was there
help-tune-undo = Put back what was there before Slimmy set it
help-disk = How the disks wear, and what is written to them each day
help-disk-trim = Tell the disks now which space was freed; the system asks for the administrator
tune-title = Tool settings
disk-none = No local disk can be examined here. This works on Linux only.
disk-volumes = Volumes: { $paths }
disk-trim-supported = TRIM: supported
disk-trim-blocked = TRIM: the disk supports it, but a layer above it (encryption, most often) does not pass it on
disk-trim-unsupported = TRIM: not supported
disk-wear = Wear: { $percent } of the planned endurance used
disk-wear-unknown = Wear: unknown. The disk does not say, or UDisks is missing (version 2.10 or later for NVMe disks).
disk-lifetime-written = Written over its whole life: { $size }
disk-written-per-day = Written each day: { $size } on average
disk-written-unknown = Written each day: not known yet. The Slimmy service counts it, over full days.
disk-slimmy-per-day = The folders Slimmy serves write about { $size } a day, on all disks together.
disk-alert-worn = This disk has used { $percent } of its planned endurance. Back up what matters and plan to replace it.
disk-alert-wearing-fast = This disk wears out fast. At the pace seen so far, months left before the end of its planned endurance: about { $months }. This is an estimate.
disk-alert-unusual-writes = Much more is written than usual: about { $size } a day over the last 3 days, against { $usual } before.
disk-schedule-on = The system runs TRIM by itself, usually once a week.
disk-schedule-off = The system does not run TRIM by itself.
disk-schedule-last = Last TRIM: { $when }
disk-trim-password = The system itself runs TRIM and may ask for the administrator password. Slimmy never sees it.
disk-trim-done = TRIM is done. Announced to the disks as free: { $size }.
disk-trim-hint = { $size } was freed. To tell the SSD now rather than at the system's next TRIM: slimmy disk trim
tune-empty = No setting is offered for the tools on this machine.
tune-applied = { $id }: set in { $file }. “slimmy tune undo { $id }” puts back what was there.
tune-undone = { $id }: { $file } is as it was.
tune-column-id = Setting
tune-column-setting = What it does
tune-column-state = State
tune-state-available = not set
tune-state-applied = set by Slimmy
tune-state-already = already set by you
tune-note = Each setting changes one key of the tool's own file; the rest of the file is kept.
tuning-rust-dev-line-tables-only = Smaller Rust debug builds
tuning-rust-dev-line-tables-only-detail = Debug builds keep line numbers for backtraces and leave out the rest of the debug information, so build output is smaller. Debuggers show fewer variables. Applies to every project, ahead of its own Cargo.toml.
tuning-javascript-yarn-global-cache = One Yarn cache for every project
tuning-javascript-yarn-global-cache-detail = Yarn 2 and 3 keep a copy of every package in each project's .yarn/cache; this shares one cache instead. Yarn 4 already does. A project's own .yarnrc.yml still decides for it.
help-benchmark = Run the reproducible benchmarks (needs the slimmy-bench tool)
help-uninstall = Prepare the removal of Slimmy without losing access to any data
help-completions = Print a shell completion script
help-man = Write the manual pages

## Rescue tool (slimmy-rescue)

rescue-about = Extract files from a Slimmy store without Slimmy, its daemon or its database
rescue-help-find = List the stores of this user
rescue-help-info = Describe a store and check that its structure is readable
rescue-help-list = List the files of a store
rescue-help-verify = Read every block and check it against its checksum, without writing anything
rescue-help-extract = Copy the files of a store into a new, empty folder
rescue-none = No Slimmy store found. Searched:
rescue-unknown-origin = origin unknown
rescue-shared = shared store, { $count ->
    [one] one folder
   *[other] { $count } folders
}
rescue-state-ready = readable
rescue-state-interrupted = operation interrupted
rescue-state-in-use = in use
rescue-in-use = Another program has this store open, most likely to serve its directory.
rescue-in-use-hint = Reading it now gives its last saved state. Unmount the directory first, or pass --allow-in-use.
rescue-label-store = Store
rescue-label-origin = Belongs to
rescue-label-created = Created
rescue-format = Format: { $name } version { $version }, blocks of { $size }
rescue-log = Metadata log records: { $records } (log files: { $files })
rescue-log-damaged = The metadata log is damaged in log file { $file } at byte { $offset }. Files are shown as they were just before that point.
rescue-segments = Stored blocks: { $blocks } (segment files: { $segments }, { $size } on disk)
rescue-torn = Unreadable bytes at the end of segments, ignored (an interrupted write or damage): { $size }
rescue-segment-error = Segment { $id } could not be read: { $error }
rescue-contents = Contents: { $files }, { $dirs }, links: { $links }, { $size }
rescue-missing = Blocks missing from every segment: { $count }. The affected files will have zeros in their place.
rescue-interrupted = An operation on this store was interrupted ({ $operation }). If Slimmy is still installed, "slimmy repair" finishes or undoes it.
rescue-no-space = Extracting needs { $needed }, but only { $free } is free at { $path }.
rescue-extracting = Extracting into { $path }
rescue-extracted = Extracted { $files }, { $dirs }, links: { $links }, { $size } in { $time }.
rescue-damaged = Damaged files, with zeros where their content could not be read: { $count }
rescue-bad-blocks = unreadable blocks: { $count }
rescue-warnings = Not reproduced exactly: { $count }
rescue-store-untouched = The store was only read; nothing in it changed.
rescue-move-hint = Check the result, then move it to { $path } if that is where it belongs.
rescue-move-member-hint = Check { $folder }, then move it to { $path } if that is where it belongs.
rescue-verify-ok = Every block of { $files } was read and matched its checksum ({ $size }).

## Desktop application (slimmy-desktop)

desk-on = On
desk-off = Off
desk-loading = Loading…
desk-loading-detail = Reading Slimmy's state on this computer.
desk-load-failed = Slimmy's state could not be read
desk-starting = Starting…
desk-saved = Saved.
desk-done = Done.
desk-dismiss = Dismiss
desk-close = Close
desk-collapse = Collapse
desk-expand = Expand
desk-notifications = Notifications
desk-action-failed = That did not work
desk-open-activity = Open activity
desk-waiting-daemon = Starts once the automatic check is finished.
desk-cancel = Cancel
desk-continue = Continue
desk-pause = Pause
desk-resume = Resume
desk-retry = Try again
desk-refresh = Refresh
desk-enable = Turn on
desk-remove = Remove
desk-remove-item = Remove { $item }
desk-add = Add
desk-add-to = Add to { $list }
desk-browse = Choose a folder…
desk-back = Back
desk-next = Next
desk-skip = Skip setup
desk-finish = Finish
desk-get-started = Get started
desk-none = None
desk-auto = Automatic
desk-never = Never
desk-unlimited = No limit
desk-available = available
desk-unavailable = not available
desk-idle = idle
desk-estimate = estimate
desk-list-empty = Nothing yet.
desk-search = Search projects
desk-search-placeholder = Name or path
desk-path = Folder
desk-path-placeholder = ~/Projects
desk-pattern = Pattern
desk-pattern-placeholder = **/vendor/**
desk-docker-protect-input = Label, image or Compose project
desk-docker-protect-placeholder = com.example.keep or postgres:*
desk-filter = Filter
desk-sort = Sort by
desk-reveal = Show in file manager
desk-see-all = See all
desk-version = Version

desk-nav = Sections
desk-nav-dashboard = Dashboard
desk-nav-projects = Projects
desk-nav-docker = Docker
desk-nav-storage = Storage
desk-nav-activity = Activity
desk-nav-settings = Settings

desk-daemon = Background service
desk-daemon-active = Active
desk-daemon-working = Working
desk-daemon-paused = Paused
desk-daemon-holding = Waiting
desk-daemon-manual = Automation off
desk-daemon-off = Not running
desk-daemon-off-detail = The background service is not running: nothing happens automatically.
desk-daemon-start = Start it
desk-daemon-job = { $job }, started { $time } by { $origin }
desk-origin-schedule = the schedule
desk-origin-cli = the command line
desk-origin-desktop = this application
desk-until = until { $time }
desk-until-resumed = until you resume it
desk-next-cycle = next check { $time }
desk-pause-hour = Pause for an hour
desk-pause-hour-detail = No automatic work for an hour; it comes back by itself.
desk-pause-forever-detail = No automatic work until you resume it.
desk-paused-for = { $minutes ->
    [one] Automatic work is paused for { $minutes } minute.
   *[other] Automatic work is paused for { $minutes } minutes.
}
desk-service = Start with the session
desk-service-running = Started by your session
desk-service-installed = Starts with your session
desk-service-not-installed = Does not start with your session
desk-service-unavailable = No service manager here
desk-service-install = Start with my session
desk-service-uninstall = Stop starting with my session

desk-job-scan = Scanning
desk-job-plan = Preparing the plan
desk-job-optimize = Optimizing
desk-job-fix-access = Giving folders back to you
desk-job-restore = Restoring
desk-job-repair = Repairing
desk-job-verify = Verifying
desk-job-compact = Giving space back
desk-job-compact-failed = The space could not be given back
desk-job-trim = Running TRIM
desk-job-docker = Analyzing Docker
desk-job-docker-cleanup = Cleaning up Docker
desk-job-docker-cache-prune = Pruning the build cache
desk-job-scan-failed = The scan failed
desk-job-plan-failed = The plan could not be prepared
desk-job-optimize-failed = The optimization failed
desk-job-fix-access-failed = The folders could not be given back
desk-job-restore-failed = The restoration failed
desk-job-repair-failed = The repair failed
desk-job-verify-failed = The verification failed
desk-job-trim-failed = TRIM was not run
desk-job-docker-failed = Docker could not be analyzed
desk-job-docker-cleanup-failed = The Docker cleanup failed
desk-job-docker-cache-prune-failed = The build cache could not be pruned
desk-job-paused = Paused at a safe point
desk-cancelling = Stopping at the next safe point…
desk-files-scanned = { $count ->
    [one] { $count } file examined
   *[other] { $count } files examined
}
desk-files-processed = { $count ->
    [one] { $count } file processed
   *[other] { $count } files processed
}
desk-rate = { $size }/s
desk-saved-so-far = { $size } saved so far
desk-errors = { $count ->
    [one] { $count } error
   *[other] { $count } errors
}

desk-scan-done = Scan complete
desk-scan-partial = Scan stopped early: the figures are partial
desk-scan-done-detail = { $projects ->
    [one] { $projects } project, { $size } of dependencies, builds and caches, in { $time }.
   *[other] { $projects } projects, { $size } of dependencies, builds and caches, in { $time }.
}
desk-optimize-done = Optimization complete
desk-optimize-partial = Optimization finished with failures
desk-optimize-done-detail = { $failed ->
    [0] Saved { $saved } and freed { $freed }, measured on disk, in { $time }.
    [one] Saved { $saved } and freed { $freed }, measured on disk, in { $time }. { $failed } action failed; nothing was lost.
   *[other] Saved { $saved } and freed { $freed }, measured on disk, in { $time }. { $failed } actions failed; nothing was lost.
}
desk-optimize-saved-detail = { $failed ->
    [0] Saved { $saved }, measured on disk, in { $time }.
    [one] Saved { $saved }, measured on disk, in { $time }. { $failed } action failed; nothing was lost.
   *[other] Saved { $saved }, measured on disk, in { $time }. { $failed } actions failed; nothing was lost.
}
desk-restore-done = { $count ->
    [one] { $count } directory restored
   *[other] { $count } directories restored
}
desk-repair-done = { $count ->
    [one] { $count } directory checked and served
   *[other] { $count } directories checked and served
}
desk-verify-ok = { $count ->
    [one] { $count } directory verified: every block matches
   *[other] { $count } directories verified: every block matches
}
desk-verify-damaged = Damage was found
desk-cancelled = Stopped
desk-cancelled-detail = Stopped at a safe point. Everything is as it was before the step that was running.
desk-docker-cleaned = { $count ->
    [one] { $count } Docker resource removed, { $size } freed (measured)
   *[other] { $count } Docker resources removed, { $size } freed (measured)
}
desk-docker-refused = { $count ->
    [one] { $count } was kept: Docker refused or it came into use.
   *[other] { $count } were kept: Docker refused or they came into use.
}
desk-docker-cache-pruned = Build cache pruned: { $size } freed (measured)
desk-notice-scanned = Scan complete: about { $size } could be saved without deleting anything.
desk-notice-update = Slimmy { $version } is available.

desk-scan = Scan
desk-scan-detail = Look again at your folders. Only reads; changes nothing.
desk-scan-my-computer = Scan my computer
desk-review-title = Review the plan
desk-tune-title = Stop the waste at the source
desk-tune-detail = Settings of your tools that keep space from being used in the first place. Each one changes a single line of the tool's own file and can be undone.
desk-tune-apply = Apply
desk-tune-undo = Undo
desk-tune-applied = Setting applied.
desk-tune-undone = Setting put back as it was.
desk-tune-is-applied = Applied by Slimmy.
desk-review-detail = Nothing has changed yet. Choose what Slimmy may do, check the list, then optimize.
desk-review-and-optimize = Review and optimize
desk-ready-title =
    { $count ->
    [one] ≈ { $size } can be saved in { $count } folder
    *[other] ≈ { $size } can be saved in { $count } folders
    }
desk-review-step-allow = What Slimmy may do
desk-review-step-allow-detail = Nothing changes before the last step.
desk-review-step-folders = Folders
desk-review-step-folders-detail = Compressed or shared, every file stays where it is, and each can be undone.
desk-review-step-deletions = Deletions
desk-review-step-deletions-detail = Only what you tick is deleted. It can be rebuilt, not undone.
desk-review-step-confirm = Confirm
desk-review-step-confirm-detail = How folders move, and what each disk should get back.
desk-plan-preparing = The plan is being prepared from the last scan.
desk-last-scan = Last scan { $time }
desk-no-scan-yet = No scan yet
desk-first-scan = Find out what can be saved
desk-first-scan-detail = A scan only reads: it measures dependencies, build output and caches and estimates what compression and sharing would save.
desk-rule-warnings = { $count ->
    [0] All rules loaded
    [one] { $count } rule file could not be read; see “slimmy config rules”.
   *[other] { $count } rule files could not be read; see “slimmy config rules”.
}

desk-stat-storage = Storage
desk-stat-free = { $size } free
desk-stat-managed = Managed by Slimmy
desk-stat-managed-detail = { $count ->
    [one] { $count } directory holding { $size }
   *[other] { $count } directories holding { $size }
}
desk-stat-saved = Added up over time
desk-stat-gain = Saved right now
desk-stat-loss = Lost right now
desk-stat-gain-detail = up to { $size } can be given back
desk-stat-saved-detail = compression { $compression }, sharing { $dedup }, measured
desk-stat-freed = Freed by deleting
desk-stat-freed-detail = regenerable content you chose to delete
desk-stat-remaining = Could still be saved
desk-stat-remaining-detail = estimated from the last scan
desk-stat-sizes = Size on disk
desk-stat-sizes-detail = { $logical } of file contents
desk-stat-projects = Projects
desk-stat-projects-detail = { $count } optimized

desk-chart-title = Space over time
desk-chart-label = Space saved and freed over time, measured: { $size } in total
desk-chart-empty = The curve appears after the first optimizations.
desk-ecosystems-title = By ecosystem
desk-ecosystems-legend = On disk · could be saved (estimate)
desk-ecosystems-empty = Scan to see where the space goes.
desk-health-title = Storage health
desk-health-nothing = Nothing managed yet
desk-health-ok = { $count ->
    [one] { $count } directory served normally
   *[other] { $count } directories served normally
}
desk-health-problems = { $count ->
    [one] { $count } directory needs attention
   *[other] { $count } directories need attention
}
desk-native-compression = Filesystem compression
desk-repair = Repair
desk-repair-detail = Finish or roll back interrupted operations and serve every managed directory again.
desk-recent-title = Recent activity

desk-allow-compression = Compress
desk-allow-compression-detail = Files stay where they are and read the same; they take less space. Reversible.
desk-allow-dedup = Share identical files
desk-allow-dedup-detail = Identical files share their storage and stay independent. Reversible.
desk-allow-cleanup = Delete regenerable content
desk-allow-cleanup-detail = Only what your tools rebuild (dependencies, build output). Cannot be undone; chosen one by one.
desk-category-compression = { $count ->
    [one] Compression · { $count } directory
   *[other] Compression · { $count } directories
}
desk-category-dedup = { $count ->
    [one] Sharing · { $count } group
   *[other] Sharing · { $count } groups
}
desk-category-cleanup = { $count ->
    [one] Deletion · { $count } directory
   *[other] Deletion · { $count } directories
}
desk-category-docker = { $count ->
    [one] Docker · { $count } action
   *[other] Docker · { $count } actions
}
desk-category-not-allowed = Not allowed above: these stay untouched.
desk-allow-docker = Remove unused Docker data
desk-allow-docker-detail = Images, stopped containers and build cache nothing uses. Volumes are never touched. Chosen one by one.
desk-category-access = { $count ->
    [one] Access · { $count } directory
   *[other] Access · { $count } directories
}
desk-cleanup-summary = { $count ->
    [one] { $count } directory ({ $size }) will be deleted.
   *[other] { $count } directories ({ $size }) will be deleted.
}
desk-nothing-selected = Nothing is selected: tick what should be done in the plan below.
desk-undo = Undo: { $value }
desk-irreversible = Cannot be undone
desk-no-plan = No plan yet
desk-no-plan-detail = Scan, or prepare a preview from the last scan.
desk-plan-empty-detail = Everything found is already optimized, in use, protected or too small to be worth it.
desk-plan-total = { $count ->
    [one] { $count } action, about { $size }
   *[other] { $count } actions, about { $size }
}
desk-optimize-now = Optimize now
desk-optimize-amount = Optimize ≈ { $size }
desk-optimize-project = Optimize now
desk-optimize-project-detail = Selects what saves space in this project without deleting anything, for you to confirm on the dashboard. The automatic check would do it once the project is quiet.
desk-fix-access-hint = Part of this folder belongs to another user, usually root because a Docker container created it. To keep it from happening, run the container with your user (user: "$UID:$GID" in Compose).
desk-fix-access-detail = Makes you the owner of this folder again. The system asks for the administrator's password; Slimmy never sees it.
desk-fix-all = Give all back ({ $count })
desk-fix-all-detail = Gives every folder that could not be moved back to you at once. The system asks for the administrator's password at most once, and only when another user owns part of one.
desk-fixed =
    { $count ->
    [one] { $count } folder is yours again
    *[other] { $count } folders are yours again
    }
desk-fixed-password =
    { $count ->
    [one] { $count } needed the administrator's password; the others only had to be opened again.
    *[other] { $count } needed the administrator's password; the others only had to be opened again.
    }
desk-optimize-them = Optimize them now

desk-projects-empty = No projects yet
desk-projects-subtitle = { $count ->
    [one] { $count } project found by the scan of { $time }
   *[other] { $count } projects found by the scan of { $time }
}
desk-filter-all = All
desk-filter-optimized = Optimized
desk-filter-savable = Can save
desk-filter-protected = Protected
desk-sort-size = Size
desk-sort-savings = Savings
desk-sort-name = Name
desk-sort-activity = Activity
desk-state-protected = protected
desk-state-optimized = optimized
desk-state-approved = not optimized yet
desk-no-match = No project matches
desk-no-match-detail = Change the search or the filter.
desk-logical = { $size } of contents
desk-before-after = Before → after
desk-saved-measured = { $size } saved, measured
desk-directories = Directories
desk-approve = Approve for automation
desk-unapprove = Remove from automation
desk-approve-detail = The background service may compress and share files here, never delete.
desk-protect = Never touch
desk-unprotect = Allow again
desk-protect-detail = Slimmy will never change anything under this folder.
desk-restore-confirm-title = Restore { $path }?
desk-restore-confirm-body = It becomes an ordinary directory again, with exactly the same files. It is briefly unavailable while it is moved back and needs its full size free on disk.
desk-tech-target = Rule { $rule } · { $ecosystem } · regenerable: { $regenerable } · contents { $logical } · shared { $shared } · { $files } files · evidence { $evidence }
desk-tech-project = Git: { $git } · worktree: { $worktree } · monorepo: { $monorepo } · manifests: { $manifests }
desk-tech-managed = Stored in { $location } · { $codec } level { $level } · { $files } files · since { $created }

desk-docker-off = Docker support is off
desk-docker-subtitle = Images, containers, volumes and build cache, read-only until you clean up.
desk-docker-analyze = Analyze Docker
desk-docker-analyze-title = Analyze Docker's disk use
desk-docker-analyze-detail = Slimmy reads what Docker holds and what uses it. Nothing is removed without your confirmation, and volumes never are.
desk-docker-failed = Docker could not be read
desk-docker-header = Docker { $version } · context { $context } · read { $time }
desk-docker-tab-overview = Overview
desk-docker-tab-images = Images
desk-docker-tab-containers = Containers
desk-docker-tab-volumes = Volumes
desk-docker-tab-build-cache = Build cache
desk-docker-tab-builders = Builders
desk-docker-tab-policies = Retention
desk-docker-tab-protected = Protected
desk-docker-tab-cleanup = Cleanup preview
desk-docker-images-detail = { $count } images, { $unused } only in unused ones
desk-docker-containers-detail = { $count } containers, { $stopped } stopped
desk-docker-volumes-detail = { $count } volumes, { $unused } unused
desk-docker-cache-detail = { $size } in use
desk-docker-engine = Engine
desk-docker-kind = Kind
desk-docker-desktop = Docker Desktop
desk-docker-rootless = Rootless Docker
desk-docker-engine-kind = Docker Engine
desk-storage-driver = Storage driver
desk-root-dir = Data directory
desk-log-driver = Log driver
desk-endpoint = Endpoint
desk-exclusive = Only its own
desk-writable = Written
desk-compose = Compose project
desk-current = Current
desk-configured = configured
desk-not-configured = none
desk-buildx-missing = Docker Buildx is not installed: builders cannot be listed.
desk-docker-cache-prune = Prune the build cache
desk-docker-clean = Clean up
desk-docker-opt-images = Unused images
desk-docker-opt-containers = Stopped containers
desk-docker-opt-networks = Unused networks
desk-docker-opt-build-cache = Build cache over the budget or older than the limit
desk-cfg-docker-image-min-age-hours = Keep images younger than
desk-cfg-docker-keep-versions-per-repository = Versions kept per repository
desk-cfg-docker-build-cache-budget-bytes = Build cache budget
desk-cfg-docker-build-cache-min-age-hours = Keep build cache younger than
desk-cfg-docker-prune-stopped-containers = Remove stopped containers
desk-cfg-docker-prune-unused-networks = Remove unused networks

desk-storage-subtitle = Disks, what their filesystems can do, and every directory Slimmy manages.
desk-volume-usage = { $used } used of { $total } · { $free } free
desk-read-only = read-only
desk-removable = removable
desk-network = network
desk-cap-compression = compression
desk-cap-reflink = copy-on-write
desk-cap-fuse = FUSE
desk-cap-sparse = sparse files
desk-cap-dedupe-range = extent sharing
desk-cap-hardlinks = hard links
desk-cap-per-directory = per-folder compression
desk-backends = Methods
desk-stability-validated = ready
desk-stability-experimental = experimental
desk-stability-unavailable = not here
desk-backend-reason-not-btrfs = not a Btrfs filesystem
desk-backend-reason-volume-not-writable = read-only or remote
desk-backend-reason-dataset-wide-setting = a dataset-wide setting, left to you
desk-backend-reason-not-ntfs = not an NTFS volume on Windows
desk-backend-reason-linux-only = Linux only
desk-backend-reason-fuse-not-available = FUSE is not available
desk-backend-reason-native-compression-preferred = the filesystem compresses itself
desk-backend-reason-no-atomic-extent-sharing = no safe extent sharing
desk-backend-reason-no-copy-on-write = no copy-on-write
desk-no-volumes = No disk found
desk-no-volumes-detail = Slimmy could not list the mounted filesystems.
desk-managed-title = Managed directories
desk-disks-title = Disk health
desk-trim-now = Run TRIM now
desk-content = Contents
desk-verify = Verify
desk-compact = Compact
desk-compact-detail = Gives back the space that deleted and rewritten files still take in the stores. No file changes, and folders stay usable.
desk-compact-done = { $size } given back
desk-compact-nothing = Nothing worth giving back
desk-rewritten-detail = Compression gains little there and wears the disk. Restored, it becomes an ordinary folder that automatic optimization leaves alone.
desk-left-alone = Folders left alone
desk-restore-all = Restore everything
desk-restore-all-body = Every managed directory becomes an ordinary directory again. Each needs its full size free on disk, and directories in use are skipped.
desk-fuse-missing = FUSE is not available: compressed directories cannot be served on this computer.

desk-activity-subtitle = What runs, what is planned, and every result, measured.
desk-export-csv = Export CSV
desk-now-title = Now
desk-no-job = Nothing is running in this application.
desk-scheduled = Planned
desk-last-cycle = Last automatic check
desk-interrupted-title = Interrupted operations
desk-interrupted-detail = These directories were being moved when something stopped. Their data is safe; repair finishes or rolls back each operation.
desk-history-all = All
desk-history-done = Done
desk-history-failed = Failed
desk-history-cancelled = Stopped
desk-failures = { $count } failed out of { $total } operations
desk-diagnostics = Diagnostics
desk-config-file = Configuration file
desk-data-dir = Data
desk-rules-dir = Rules
desk-rules = Rules
desk-fuse = FUSE
desk-open-logs = Open the logs folder
desk-open-data = Open the data folder
desk-logs-journal = When the background service is started by your session, its log is in the system journal (journalctl --user -u slimmy).
desk-log-tail = Latest log lines

desk-settings-subtitle = Changes apply at once and reach the background service.
desk-settings-general = General
desk-settings-automation = Automation
desk-settings-locations = Scan locations
desk-settings-exclusions = Exclusions
desk-settings-backends = Storage methods
desk-settings-compression = Compression
desk-settings-dedup = Deduplication
desk-settings-docker = Docker
desk-settings-performance = Performance
desk-settings-notifications = Notifications
desk-settings-appearance = Appearance
desk-settings-language = Language
desk-settings-privacy = Privacy
desk-settings-updates = Updates
desk-settings-advanced = Advanced
desk-settings-recovery = Recovery
desk-settings-general-detail = The background service does the automatic work; this application only shows it and gives it orders. Closing the application never stops it.
desk-settings-automation-detail = Automatic work only compresses and shares files, only in approved folders, and never deletes anything.
desk-settings-locations-detail = Where scans look for projects and caches.
desk-settings-exclusions-detail = Protected folders are never changed. Patterns hide paths from scans altogether.
desk-settings-backends-detail = How Slimmy compresses depends on the filesystem. Ready methods are covered by end-to-end tests; experimental ones are opt-in.
desk-settings-compression-detail = Higher levels save more and cost more CPU when writing. Reading stays fast at every level.
desk-settings-performance-detail = Automatic work steps aside when the computer is busy, on battery or short of memory.
desk-settings-language-detail = The interface changes at once. “Automatic” follows the system.
desk-settings-advanced-detail = Everything here is also in the configuration file and available with “slimmy config”.
desk-settings-recovery-detail = If something went wrong (a crash, a full disk), these bring every managed directory back to a known state.
desk-show-onboarding = Show the welcome guide again
desk-scan-roots = Folders to scan
desk-exclude-patterns = Patterns excluded from scans
desk-experimental-warning = Experimental methods are not yet proven on real workloads. Keep backups of what matters.
desk-see-storage = See the methods on each disk
desk-codec-zstd = Zstandard (balanced)
desk-codec-lz4 = LZ4 (fastest)
desk-codec-none = None
desk-theme-auto = Like the system
desk-theme-light = Light
desk-theme-dark = Dark
desk-language-auto = Automatic
desk-privacy-title = No telemetry
desk-privacy-detail = Slimmy collects nothing and sends nothing about you. Its only network request is the update check, when you ask for it or turn it on.
desk-settings-updates-detail = Slimmy looks for new versions only when you ask, or once a day if you turn it on below. It asks GitHub for the list of releases and sends nothing about this computer.
desk-cfg-updates-check-automatically = Check for new versions automatically
desk-cfg-updates-check-automatically-detail = Once a day, while the application is open.
desk-cfg-updates-channel = Versions offered
desk-update-channel-auto = Recommended
desk-update-channel-stable = Stable only
desk-update-channel-pre-release = Pre-releases too
desk-update-installed-version = Installed version
desk-update-check = Check now
desk-update-checking = Checking…
desk-update-last-checked = Last checked { $date }
desk-update-install = Install { $version }
desk-update-installing = Installing { $version }…
desk-update-restart = Slimmy { $version } is installed. Restart the application to use it.
desk-update-open-page = Open the download page
desk-update-copy-command = Copy the command
desk-update-copied = Command copied.
desk-update-failed = The update failed: { $reason }
desk-clear-history = Clear the history
desk-open-config = Open the configuration file
desk-open-rules = Open the rules folder
desk-cli-hint = Every setting here is also available from the command line: “slimmy config set key value”.
desk-rescue-title = If Slimmy itself cannot start
desk-rescue-detail = The standalone “slimmy-rescue” tool reads a store directly and extracts its files, without the daemon, the database or FUSE.
desk-tray-unavailable = No tray icon in this session
desk-tray-unavailable-detail = This desktop does not show tray icons. On GNOME, the AppIndicator extension adds them; Slimmy never installs it for you. Closing the window quits the application; the background service keeps running.

desk-cfg-automation-enabled = Automatic optimization
desk-cfg-automation-enabled-detail = Compress and share files in approved folders when the computer is idle.
desk-cfg-automation-compress = Compress
desk-cfg-automation-dedup = Share identical files
desk-cfg-automation-adopt-cold = Only move long-idle directories
desk-cfg-automation-adopt-cold-detail = When on, only directories untouched for a long time (30 days by default) are moved into a compressed store. When off, those untouched for a couple of hours are moved too. A directory in use is never moved, and every directory stays at the same place.
desk-cfg-automation-scan-interval-minutes = Check every
desk-cfg-automation-disk-pressure-percent = Warn when free space falls below
desk-cfg-automation-act-on-disk-pressure = Act sooner when a disk is nearly full
desk-cfg-automation-act-on-disk-pressure-detail = Below the threshold above, folders left alone for 15 minutes are compressed without waiting, and the service checks every half hour. Folders in use are never touched.
desk-cfg-automation-compact = Give space back on its own
desk-cfg-automation-compact-detail = Deleted and rewritten files still take space in the compressed stores. Slimmy gives it back when there is enough of it, even with automatic optimization off. Folders stay usable.
desk-cfg-automation-managed-quota-bytes = Most space Slimmy may manage
desk-cfg-scan-estimate-compression = Estimate compression during scans
desk-cfg-scan-estimate-compression-detail = Reads samples of files to estimate savings. Slower scans, better estimates.
desk-cfg-scan-hot-window-secs = Treat as in use when changed within
desk-cfg-scan-cold-after-secs = Treat as idle after
desk-cfg-compression-experimental-backends = Allow experimental methods
desk-cfg-compression-experimental-backends-detail = For example Btrfs compression and copy-on-write sharing.
desk-cfg-compression-codec = Method
desk-cfg-compression-level-hot = Level for active projects
desk-cfg-compression-level-warm = Level for recent projects
desk-cfg-compression-level-cold = Level for idle projects
desk-cfg-compression-min-gain-percent = Skip when the gain is below
desk-cfg-compression-block-size-kib = Block size
desk-cfg-compression-cache-mib = Read cache
desk-cfg-dedup-enabled = Share identical files
desk-cfg-dedup-min-file-size = Ignore files smaller than
desk-cfg-docker-enabled = Docker support
desk-cfg-docker-enabled-detail = Analyze Docker and propose cleanups. Turned off, Slimmy never contacts Docker.
desk-cfg-performance-workers = Parallel workers
desk-cfg-performance-pause-above-load-percent = Pause when the processor is busier than
desk-cfg-performance-pause-on-battery = Pause on battery
desk-cfg-performance-min-available-memory-mib = Pause when free memory is below
desk-cfg-notifications-enabled = Notifications
desk-cfg-notifications-on-completion = When an operation finishes
desk-cfg-notifications-on-error = When something fails
desk-cfg-notifications-on-disk-pressure = When a disk is almost full
desk-cfg-notifications-on-disk-wear = When a disk wears out too fast
desk-cfg-notifications-on-cycle-start = When an automatic check starts
desk-cfg-appearance-theme = Theme
desk-cfg-appearance-text-scale = Text size
desk-cfg-appearance-reduce-motion = Reduce motion
desk-cfg-appearance-reduce-motion-detail = No animations.
desk-cfg-appearance-tray-icon = Tray icon
desk-cfg-appearance-tray-icon-detail = Quick access to Slimmy from the system tray. Takes effect at the next start.
desk-cfg-appearance-show-technical-details = Show technical details
desk-cfg-appearance-show-technical-details-detail = Rules, codecs, identifiers and paths that help to understand or report a problem.

desk-onb-step = Step { $step } of { $total }
desk-onb-0-title = Welcome to Slimmy
desk-onb-0-body = Slimmy gives you back disk space taken by dependencies, build output and caches, without breaking your projects.
desk-onb-point-compress-title = Compress where things are
desk-onb-point-compress-body = Folders stay at the same place and read the same; they just take less space.
desk-onb-point-dedup-title = Store identical files once
desk-onb-point-dedup-body = Copies of the same file share their storage and stay independent.
desk-onb-point-undo-title = Everything can be undone
desk-onb-point-undo-body = Restore any folder to an ordinary one at any time. Deleting is never automatic.
desk-onb-point-safe-title = Nothing changes without you
desk-onb-point-safe-body = You see the plan first. Slimmy only acts in the folders you approve.
desk-onb-1-title = Choose your language
desk-onb-1-body = You can change it later in Settings.
desk-onb-2-title = Your disks
desk-onb-2-body = Slimmy checked what each filesystem can do. You do not need to understand the details.
desk-onb-volume-ok = Can compress ({ $method })
desk-onb-volume-native = The filesystem can compress
desk-onb-volume-none = Analysis only
desk-onb-3-title = Look for space to save
desk-onb-3-body = The scan only reads. It takes from a few seconds to a few minutes.
desk-onb-scan-note = Nothing is changed by a scan. You can stop it at any time.
desk-onb-4-title = Scanning…
desk-onb-4-body = These figures come straight from the scan as it runs.
desk-onb-5-title = What could be saved
desk-onb-5-body = Estimated from samples of your files. Real savings are measured afterwards.
desk-onb-found = Found
desk-onb-regenerable = Regenerable
desk-onb-regenerable-detail = could be deleted and rebuilt by your tools, only if you ask
desk-onb-docker = Docker
desk-onb-docker-detail = images, containers and build cache that nothing uses
desk-onb-6-title = What was found
desk-onb-6-body = The kinds of content and the ecosystems behind them.
desk-onb-kinds = Kinds of content
desk-onb-7-title = What may Slimmy do?
desk-onb-7-body = Compression and sharing are reversible. Deletion is off unless you turn it on.
desk-onb-allowed-note = You can change these choices at any time.
desk-onb-8-title = The plan
desk-onb-8-body = Each line says what would happen, why, how much it should save and whether it can be undone. Untick anything you want to keep as it is.
desk-onb-9-title = Ready
desk-onb-9-body = Slimmy will now carry out the selected actions, one folder at a time.
desk-onb-optimize-note = Folders in use are skipped and left for later. You can pause or stop at a safe point.
desk-onb-10-title = Optimizing…
desk-onb-10-body = Each folder moves into its store, and every file is verified there before its original is removed. Your files are never at risk.
desk-onb-11-title = Results
desk-onb-11-body = Measured on disk, before and after each action.
desk-onb-12-title = Keep it slim automatically
desk-onb-12-body = The background service can do this for you when the computer is idle, only in the folders you approve.
desk-onb-automation = Automatic optimization
desk-onb-automation-detail = Runs when the computer is idle, pauses on battery or when it is busy.
desk-onb-compress = Compress
desk-onb-compress-detail = Reversible.
desk-onb-dedup = Share identical files
desk-onb-dedup-detail = Reversible.
desk-onb-no-folders = No project folder was found. Add folders later in Settings.
desk-onb-cleanup-never = Automatic work never deletes anything.

desk-tray-open = Open Slimmy
desk-tray-saved = Saved: { $size }
desk-tray-scan = Scan now
desk-tray-pause-job = Pause the operation
desk-tray-resume-job = Resume the operation
desk-tray-quit = Quit Slimmy (the background service keeps running)

## Window, selection, moving folders, closing

desk-window-minimize = Minimize
desk-window-maximize = Maximize
desk-window-restore = Restore
desk-window-close = Close
desk-onb-scan-roots-note = Only these folders are examined. Keep the ones where your projects live for a faster scan.
desk-select-all = Select all ({ $count })
desk-select-all-detail = { $selected } selected. Deletions are chosen in their own list below.
desk-category-selected = { $selected } selected · ≈ { $size }
desk-recommended = Recommended
desk-migration-title = How should folders be moved into their stores?
desk-migration-copy = Copy first
desk-migration-copy-detail = Each folder is copied whole and verified, then switched over. It stays usable until the switch.
desk-migration-copy-needs = Needs up to { $needs } of free space; { $free } is free now.
desk-migration-copy-impossible = Not possible here: it would need { $needs } of free space, and only { $free } is free.
desk-migration-in-place = Space-saving
desk-migration-in-place-detail = Files move in small batches, each verified before its originals are deleted, so space is freed as it goes. Each folder is unavailable while it moves.
desk-migration-in-place-needs = Needs about { $needs } of free space. Cancelling takes effect once the current folder is done.
desk-migration-reserve = Whatever the mode, Slimmy always leaves { $reserve } free on the disk.
desk-migration-choice-auto = Automatic
desk-migration-choice-copy = Copy first
desk-migration-choice-in-place = Space-saving
desk-cfg-compression-migration = Moving folders into stores
desk-cfg-compression-migration-detail = Automatic saves space: files move in small verified batches, so the disk never fills up. A copy first needs free space for the whole store but keeps each folder usable while it moves.
desk-cfg-appearance-keep-running = Keep running when the window is closed
desk-cfg-appearance-keep-running-detail = A job started here goes on, and the tray icon stays. Quit from the tray menu. Off: closing the window quits.
desk-quit-busy = Quit Slimmy while it is working?
desk-quit-busy-detail = The job stops at its next safe point, then Slimmy quits. What it finished stays done, and nothing is left halfway.
desk-quit = Quit
desk-notice-continuing = Slimmy finishes the job in the background, then quits. Open it again to follow it.

## Disk rings

desk-disk-effect-title = Disk { $disk }
desk-disk-effect-usage = Used: { $before } → { $after }
desk-disk-effect-estimated = ≈ { $size } of { $total } to give back (estimate)
desk-disk-effect-measured = { $size } of { $total } given back (measured)
desk-disk-effect-share = of the disk
desk-disk-effect-label = { $disk }: { $share } of the disk, in use from { $before } to { $after }

## Updates offered

desk-onb-updates = Tell me when a new version is out
desk-onb-updates-detail = Once a day, Slimmy asks GitHub for the latest version number. Nothing about you is sent, and nothing is installed without you.
desk-restart = Restart now
desk-update-how = How to update
desk-update-later = Later

detached-none = No detached stores.
detached-entry = { $path } — { $state } · { $size } (store: { $store })
detached-member = Store member for slimmy-rescue: { $member }
detached-identity = Original mount point found at { $path }.
detached-candidate = Possible mount point at { $path }. Check the path before relocating.
detached-trash-path = Found in the trash at { $path }.
detached-discard-hint = Delete it for good: slimmy projects discard { $path }
detached-restore-hint = Bring its files back in another folder: slimmy projects restore { $path } --to <NEW>
detached-aside-hint = Rename what is there and serve the stored files again: slimmy repair { $path }
detached-recreated = { $path } was made again since. What Slimmy keeps is an old copy of it, which takes { $size }.
detached-unfinished = Taking this folder in was interrupted and never finished: the copy may hold only a part of its files.
detached-original = The rest of the original folder is kept at { $path }.
detached-relocate-confirm = Attach the store of { $from } at { $to }?
detached-relocated = Store available at { $path }.
detached-discard-confirm = Permanently delete the copy that Slimmy keeps of { $path } ({ $size })? This cannot be undone.
detached-discard-kept = The folder now at { $path } is not touched.
detached-discarded = Discarded the store of { $path }.
detached-repair-hint = Run “slimmy projects detached” to inspect blocked stores and recovery options.
detached-stale = mount helper stopped responding
detached-interrupted = operation interrupted
detached-trashed = in the trash
detached-missing = path missing
detached-unavailable = path unavailable
detached-offline = unmounted
detached-occupied = recreated since
help-projects-detached = Find detached stores and possible new mount points
help-projects-relocate = Attach a detached store to a new mount point
help-projects-discard = Permanently delete the old copy of a folder that is gone or was recreated
detached-discard-terminal = Confirm this deletion in an interactive terminal.

guided-search = Folder to search for moved mount points (Enter to skip):
guided-review = Review the remaining stores individually?
guided-actions = Action for { $path } (number, Enter to skip):
guided-relocate-bulk = Relocate the stores to the paths shown above?
guided-title = Detached stores
guided-find = Search another folder
guided-relocate = Relocate
guided-relocate-many = Relocate suggestions
guided-choose = Choose destination
guided-restore-elsewhere = Restore to another folder
guided-set-aside = Rename what is there and serve the stored files again
guided-set-aside-confirm = What is now at { $path } is renamed, next to it, with “.set-aside” added. Nothing is deleted.
guided-set-aside-done = { $path } is served again. What was there is now at { $aside }.
guided-new-path = Destination path
guided-discard = Permanently discard
guided-discard-selected = Discard selected
guided-select-discard = Select for permanent deletion
guided-discard-preview = Permanently delete the stored files for the paths below? This cannot be undone.
    { $paths }
guided-export = Export a copy
guided-exported = Exported a copy to { $path }.
