//! The scanner: finds volumes, projects, their targets and the user's global caches, measures
//! them, and estimates what optimizing them would save.
//!
//! A scan is strictly read-only. It needs no privileges, follows no symbolic link, counts each
//! inode once, stays off network shares, removable media, virtual filesystems and other users'
//! files, and can be paused or cancelled at any directory boundary.

mod estimate;
mod measure;
mod options;
mod shared;
pub mod variants;
mod walk;

pub use estimate::{Backend, backend_for};
pub use options::ScanOptions;

use measure::{Measure, Measured};
use shared::{Shared, WorkQueue};
use slimmy_core::model::{DuplicateGroup, Estimate, Project, ScanMode, ScanReport, StaleVariants, Target, Tier, Volume};
use slimmy_core::progress::{CancelToken, ProgressSink};
use slimmy_core::{Error, Result};
use slimmy_ecosystems::{Candidate, Env, Registry};
use slimmy_platform::activity::Snapshot;
use slimmy_platform::fsmeta::FileId;
use slimmy_platform::volumes;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::time::Instant;
use walk::{Boundaries, Discovery, FoundProject};

/// System locations a full scan never starts from, even when they are separate volumes.
const SYSTEM_MOUNTS: &[&str] =
    &["/boot", "/efi", "/var", "/usr", "/snap", "/nix", "/run", "/sys", "/proc", "/dev", "/tmp", "/System", "/private", "/Library"];

/// Volumes a full scan may walk: local, fixed, writable data disks.
fn permitted_volume(volume: &Volume) -> bool {
    let mount = &volume.mount_point;
    !volume.removable
        && !volume.network
        && volume.fs_type != volumes::SLIMMY_FUSE_TYPE
        && mount.parent().is_some()
        && !SYSTEM_MOUNTS.iter().any(|system| mount.starts_with(system))
}

fn roots_for(options: &ScanOptions, env: &Env, volumes: &[Volume]) -> Result<Vec<PathBuf>> {
    let mut roots: Vec<PathBuf> = match (options.mode, options.roots.is_empty()) {
        (_, false) => options.roots.clone(),
        (ScanMode::Quick, true) => vec![env.home.clone()],
        (ScanMode::Full, true) => {
            let mut roots = vec![env.home.clone()];
            roots.extend(volumes.iter().filter(|v| permitted_volume(v)).map(|v| v.mount_point.clone()));
            roots
        }
        (ScanMode::Custom, true) => return Err(Error::Invalid("no directory to scan was given".into())),
    };
    // Roots are named by the user: resolve them once, links included. Nothing below is followed.
    roots = roots.into_iter().filter_map(|root| slimmy_core::paths::canonical(&slimmy_core::paths::expand_tilde(&root)).ok()).collect();
    roots.sort();
    roots.dedup();
    let all = roots.clone();
    roots.retain(|root| !all.iter().any(|other| other != root && root.starts_with(other)));
    if roots.is_empty() {
        return Err(Error::NotFound("none of the directories to scan exists".into()));
    }
    Ok(roots)
}

/// Keep the outermost of nested paths, and one of each.
fn outermost<T>(mut items: Vec<T>, path: impl Fn(&T) -> &Path) -> Vec<T> {
    items.sort_by(|a, b| path(a).cmp(path(b)));
    let mut kept: Vec<T> = Vec::new();
    for item in items {
        if !kept.last().is_some_and(|last| path(&item).starts_with(path(last))) {
            kept.push(item);
        }
    }
    kept
}

fn tier(active: bool, newest: Option<i64>, now: i64, options: &ScanOptions) -> Tier {
    let age = newest.map(|t| now.saturating_sub(t));
    match age {
        _ if active => Tier::Hot,
        Some(age) if age <= options.hot_window_secs as i64 => Tier::Hot,
        Some(age) if age >= options.cold_after_secs as i64 => Tier::Cold,
        // Never modified as far as we can tell, and nobody is using it.
        None => Tier::Cold,
        _ => Tier::Warm,
    }
}

fn mtime(path: &Path) -> Option<i64> {
    slimmy_platform::fsmeta::FileMeta::of(path).ok().map(|md| md.mtime)
}

struct Task {
    candidate: Candidate,
    /// Index of the owning project; `None` for a global location.
    project: Option<usize>,
    measured: Measured,
    estimate: Estimate,
    active: bool,
    managed: bool,
}

/// Scan the machine as `options` describe.
///
/// When the scan is cancelled the report gathered so far is returned with `completed: false`:
/// what it lists was really measured, it is merely not everything.
pub fn scan(options: &ScanOptions, registry: &Registry, env: &Env, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<ScanReport> {
    let started = Instant::now();
    let started_at = slimmy_platform::now();
    let uid = slimmy_platform::current_uid();
    let shared = Shared::new(sink, cancel);

    shared.phase("scan.volumes", None);
    let all_volumes = volumes::list_volumes();
    let roots = roots_for(options, env, &all_volumes)?;
    let boundaries = Boundaries::new(all_volumes);
    let excluded = |path: &Path| options.exclude.is_match(path) || options.skip.iter().any(|skip| path.starts_with(skip));

    // Global locations first: the walk must not wander into them looking for projects.
    let globals: Vec<Candidate> = if options.include_global {
        let found = registry.global(env).into_iter().filter(|c| !excluded(&c.path)).collect();
        outermost(found, |c| c.path.as_path())
    } else {
        Vec::new()
    };
    let handled: Vec<PathBuf> = globals.iter().map(|c| c.path.clone()).collect();

    let mut completed = true;
    shared.phase("scan.discover", None);
    let discovery = Discovery { registry, options, shared: &shared, boundaries: &boundaries, home: Some(env.home.as_path()), handled: &handled, uid };
    let mut found: Vec<FoundProject> = match discovery.run(&roots) {
        Ok(found) => found,
        Err(Error::Cancelled) => {
            completed = false;
            Vec::new()
        }
        Err(e) => return Err(e),
    };
    found.sort_by(|a, b| a.root.cmp(&b.root));

    // One task per directory to measure. A directory claimed twice (a Cargo target shared by
    // several projects) or lying inside another target is measured once, with its first owner.
    let mut tasks: Vec<Task> = Vec::new();
    let new_task = |candidate: Candidate, project: Option<usize>| Task {
        candidate,
        project,
        measured: Measured::default(),
        estimate: Estimate::default(),
        active: false,
        managed: false,
    };
    for candidate in globals {
        tasks.push(new_task(candidate, None));
    }
    for (index, project) in found.iter_mut().enumerate() {
        for candidate in std::mem::take(&mut project.targets) {
            if !handled.iter().any(|global| candidate.path.starts_with(global)) && !excluded(&candidate.path) {
                tasks.push(new_task(candidate, Some(index)));
            }
        }
    }
    let tasks = outermost(tasks, |t| t.candidate.path.as_path());

    let mounts = volumes::all_mount_points();
    let snapshot = Snapshot::take();
    let tasks: Vec<Mutex<Task>> = tasks.into_iter().map(Mutex::new).collect();

    if completed {
        shared.phase("scan.measure", None);
        let queue: WorkQueue<usize> = WorkQueue::new();
        (0..tasks.len()).for_each(|index| queue.push(index));
        let outcome = queue.run(options.workers, cancel, |index, _| {
            let (path, rule) = {
                let task = tasks[index].lock().unwrap_or_else(|e| e.into_inner());
                (task.candidate.path.clone(), task.candidate.rule.clone())
            };
            let volume = volumes::volume_for(boundaries.volumes(), &path);
            let measure = Measure {
                shared: &shared,
                boundaries: &boundaries,
                probe_extents: volume.is_some_and(|v| v.capabilities.reflink),
                sample_budget: if options.estimate_compression { options.sample_blocks } else { 0 },
                block_size: options.block_size as u64,
                duplicate_min_size: options.find_duplicates.then_some(options.duplicate_min_size),
                uid,
                caches: registry.caches(&rule),
            };
            let measured = measure.run(&path).unwrap_or_default();
            let mut task = tasks[index].lock().unwrap_or_else(|e| e.into_inner());
            task.managed = mounts.iter().any(|(mount, fs_type)| mount == &path && fs_type == volumes::SLIMMY_FUSE_TYPE);
            task.active = slimmy_core::paths::canonical(&path).is_ok_and(|real| snapshot.is_held(&real));
            task.measured = measured;
        });
        completed &= outcome.is_ok();
    }

    if completed && options.estimate_compression {
        let planned: u64 =
            tasks.iter().map(|t| t.lock().unwrap_or_else(|e| e.into_inner()).measured.samples.len() as u64 * options.block_size as u64).sum();
        shared.phase("scan.estimate", Some(planned));
        let queue: WorkQueue<usize> = WorkQueue::new();
        (0..tasks.len()).for_each(|index| queue.push(index));
        let outcome = queue.run(options.workers, cancel, |index, _| {
            let (points, size, link_source, path, managed) = {
                let mut task = tasks[index].lock().unwrap_or_else(|e| e.into_inner());
                (
                    std::mem::take(&mut task.measured.samples),
                    task.measured.size,
                    task.candidate.link_source,
                    task.candidate.path.clone(),
                    task.managed,
                )
            };
            if managed {
                return; // already optimized: nothing more to promise
            }
            let sample = estimate::sample(&points, options.block_size, &options.compression, |_| {
                shared.done.fetch_add(options.block_size as u64, Ordering::Relaxed);
                shared.report(None, false);
                !cancel.is_cancelled()
            });
            let backend = backend_for(volumes::volume_for(boundaries.volumes(), &path), link_source, options.native_compression);
            let mut task = tasks[index].lock().unwrap_or_else(|e| e.into_inner());
            task.estimate.sampled = sample.sampled;
            task.estimate.compression = estimate::compression_savings(&size, sample, backend, link_source, options.block_size as u64);
        });
        completed &= outcome.is_ok() && !cancel.is_cancelled();
    }

    let mut tasks: Vec<Task> = tasks.into_iter().map(|t| t.into_inner().unwrap_or_else(|e| e.into_inner())).collect();
    completed &= tasks.iter().all(|t| !t.measured.partial);

    // Data that several targets hold through hard links is reported by each of them; count
    // how much of it the totals would otherwise include more than once.
    let mut holders: HashMap<FileId, (u64, u32)> = HashMap::new();
    for task in &tasks {
        for (id, physical) in &task.measured.linked_outside {
            let entry = holders.entry(*id).or_insert((*physical, 0));
            entry.1 += 1;
        }
    }
    let overlap: u64 = holders.values().map(|(physical, count)| physical * (*count as u64 - 1)).sum();
    drop(holders);

    let (duplicates, duplicate_savings) = if completed && options.find_duplicates {
        match find_duplicates(&mut tasks, &boundaries, options, sink, cancel) {
            Ok(found) => found,
            Err(Error::Cancelled) => {
                completed = false;
                (Vec::new(), 0)
            }
            Err(e) => return Err(e),
        }
    } else {
        (Vec::new(), 0)
    };

    // Assemble.
    let now = slimmy_platform::now();
    let mut projects: Vec<Project> = found
        .iter()
        .map(|p| {
            let mut activity: Vec<PathBuf> = p.manifests.clone();
            activity.extend([p.root.join(".git/HEAD"), p.root.join(".git/index")]);
            Project {
                name: p.root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.root.display().to_string()),
                ecosystems: p.ecosystems.clone(),
                manifests: p.manifests.clone(),
                monorepo: p.workspace || p.members >= 2,
                vcs: p.vcs.clone(),
                targets: Vec::new(),
                last_activity: activity.iter().filter_map(|path| mtime(path)).max(),
                tier: Tier::Warm,
                protected: options.protected.iter().any(|protected| p.root.starts_with(protected)),
                root: p.root.clone(),
            }
        })
        .collect();
    let mut global_caches = Vec::new();
    for task in tasks {
        let newest = task.measured.newest_mtime;
        // A target is as recent as the project it serves: a build directory untouched for
        // months inside a project edited yesterday is not cold.
        let project_activity = task.project.and_then(|index| projects[index].last_activity);
        let freshest = match (newest, project_activity) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        let mut target_estimate = task.estimate;
        // Irreversible cleanup frees exactly what the tree owns alone, and only makes sense
        // for something the project's tools can produce again.
        target_estimate.cleanup = if task.candidate.regenerable { task.measured.size.exclusive() } else { 0 };
        let prunable = registry.prune(&task.candidate.rule).and_then(|command| command.first()).is_some_and(|program| on_path(program));
        // A directory served from a store is read through it: not worth the second pass.
        let stale_variants = (task.candidate.regenerable && !task.managed && !task.active)
            .then(|| variants::stale(&task.candidate.path, registry.variants(&task.candidate.rule), now))
            .filter(|found| !found.is_empty())
            .map(|found| StaleVariants { count: found.len() as u64, reclaimable: found.iter().map(|v| v.reclaimable).sum() });
        let target = Target {
            path: task.candidate.path,
            ecosystem: task.candidate.ecosystem,
            kind: task.candidate.kind,
            rule: task.candidate.rule,
            evidence: task.candidate.evidence,
            regenerable: task.candidate.regenerable,
            size: task.measured.size,
            estimate: target_estimate,
            active: task.active,
            tier: tier(task.active, freshest, now, options),
            newest_mtime: newest,
            managed: task.managed,
            link_source: task.candidate.link_source,
            caches: task.measured.caches,
            prunable,
            blocked: task.measured.blocked,
            stale_variants,
        };
        match task.project {
            Some(index) => projects[index].targets.push(target),
            None => global_caches.push(target),
        }
    }
    for project in &mut projects {
        project.targets.sort_by(|a, b| b.size.physical.cmp(&a.size.physical).then(a.path.cmp(&b.path)));
        let hottest = project.targets.iter().map(|t| t.tier).min();
        let own = tier(false, project.last_activity, now, options);
        project.tier = hottest.map_or(own, |t| t.min(own));
    }
    projects.sort_by(|a, b| b.size().physical.cmp(&a.size().physical).then(a.root.cmp(&b.root)));
    global_caches.sort_by(|a, b| b.size.physical.cmp(&a.size.physical).then(a.path.cmp(&b.path)));

    let mut report = ScanReport {
        version: slimmy_core::VERSION.to_string(),
        mode: options.mode,
        roots,
        started_at,
        duration_ms: started.elapsed().as_millis() as u64,
        completed,
        volumes: boundaries.volumes().to_vec(),
        projects,
        global_caches,
        duplicates,
        duplicate_savings,
        overlap,
        files_scanned: shared.files.load(Ordering::Relaxed),
        warnings: shared.take_warnings(),
        totals: Default::default(),
        estimate: Default::default(),
        by_ecosystem: Vec::new(),
    };
    report.summarize();
    report.duration_ms = started.elapsed().as_millis() as u64;
    shared.phase("scan.done", None);
    Ok(report)
}

/// Group identical files and work out how much of each group could really be shared.
///
/// Storage can only be shared inside a domain: a volume whose filesystem shares extents on
/// request, or one target that would become one compressed store (which keeps a single copy of
/// identical blocks). Copies in different domains are reported, with no saving attached.
fn find_duplicates(
    tasks: &mut [Task],
    boundaries: &Boundaries,
    options: &ScanOptions,
    sink: &dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<(Vec<DuplicateGroup>, u64)> {
    const NO_DOMAIN: u32 = u32::MAX;
    let volumes = boundaries.volumes();
    let mut candidates = Vec::new();
    for (index, task) in tasks.iter_mut().enumerate() {
        let volume = volumes.iter().position(|v| Some(v) == volumes::volume_for(volumes, &task.candidate.path));
        let domain = match volume.map(|v| (v, &volumes[v])) {
            _ if task.managed => NO_DOMAIN,
            Some((v, volume)) if volume.capabilities.dedupe_range && !volume.read_only => v as u32,
            Some((_, volume)) if backend_for(Some(volume), task.candidate.link_source, options.native_compression) == Backend::Store => {
                (volumes.len() + index) as u32
            }
            _ => NO_DOMAIN,
        };
        for mut candidate in std::mem::take(&mut task.measured.duplicates) {
            candidate.domain = domain;
            candidates.push(candidate);
        }
    }
    let find_options = slimmy_dedup::FindOptions { min_size: options.duplicate_min_size, workers: options.workers, ..Default::default() };
    let found = slimmy_dedup::find(candidates, &find_options, sink, cancel)?;
    let mut total = 0u64;
    let mut groups: Vec<DuplicateGroup> = Vec::new();
    for group in &found.groups {
        let mut reclaimable = 0u64;
        for files in group.by_domain() {
            if files[0].domain == NO_DOMAIN {
                continue;
            }
            // Clones of one another already share their storage: one class, nothing to gain.
            let classes = if (files[0].domain as usize) < volumes.len() { slimmy_dedup::storage_classes(&files).len() } else { files.len() };
            let physical = files.iter().map(|f| f.physical).min().unwrap_or(0);
            reclaimable += physical * (classes as u64).saturating_sub(1);
        }
        total += reclaimable;
        groups.push(DuplicateGroup {
            hash: group.hash_hex(),
            size: group.size,
            paths: group.files.iter().map(|f| f.path.clone()).collect(),
            reclaimable,
        });
    }
    groups.sort_by(|a, b| b.reclaimable.cmp(&a.reclaimable).then(b.size.cmp(&a.size)).then(a.hash.cmp(&b.hash)));
    groups.truncate(options.max_duplicate_groups);
    Ok((groups, total))
}

/// Is `program` an executable file in one of the `PATH` directories?
fn on_path(program: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else { return false };
    let names: Vec<String> =
        if cfg!(windows) { ["exe", "cmd", "bat"].iter().map(|ext| format!("{program}.{ext}")).collect() } else { vec![program.to_string()] };
    std::env::split_paths(&path).any(|dir| names.iter().any(|name| dir.join(name).is_file()))
}
