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
notice-action-failed = An automatic optimization failed. Nothing was lost; see the activity log.
notice-mount-failed = { $path } could not be mounted. Its data is safe; run “slimmy repair”.
notice-disk-pressure = { $path } is almost full: { $size } left.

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

status-saved = Saved so far: { $size }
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
action-docker-remove = Remove Docker resources
action-docker-build-cache-prune = Prune the Docker build cache
action-restore = Restore
risk-low = low
risk-medium = medium
risk-high = high
reversibility-reversible = yes
reversibility-content-preserving = yes, content untouched
reversibility-requires-downtime = yes, brief pause
reversibility-irreversible = no

reason-active = in use right now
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
reason-unsupported = not supported on this filesystem
reason-compressible-content = compressible content
reason-unused-regenerable = regenerable and unused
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
phase-optimize-verify = Verifying
phase-optimize-switch = Switching over
phase-optimize-cleanup = Finishing
phase-restore-prepare = Preparing
phase-restore-export = Restoring
phase-restore-verify = Verifying
phase-restore-switch = Switching over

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
repair-rolled-back = interrupted operation undone
repair-completed = interrupted operation finished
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
help-repair = Finish or undo interrupted operations and bring managed directories back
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
rescue-verify-ok = Every block of { $files } was read and matched its checksum ({ $size }).
