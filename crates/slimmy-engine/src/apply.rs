//! Executing a plan. Each action is re-validated against the machine as it is now, run, and
//! its real effect measured and recorded. One failed action never stops the others.

use crate::fingerprint::fingerprint;
use crate::managed::{self, Origin};
use crate::migrate::{self, AdoptOptions};
use crate::{Engine, access, plan};
use slimmy_core::model::{ScanReport, TargetKind, Tier};
use slimmy_core::plan::{Action, ActionKind, ActionResult, ApplyReport, Outcome, Plan};
use slimmy_core::progress::{CancelToken, ProgressSink};
use slimmy_core::{Error, Result};
use slimmy_dedup::{Candidate as Duplicate, Group};
use slimmy_fuse::mount::{self, MountState};
use slimmy_platform::fsmeta::FileMeta;
use slimmy_platform::{safefs, volumes};
use slimmy_storage::backend::{self, BackendId};
use std::path::Path;
use std::time::Instant;

/// Actions the engine does not carry out itself (Docker). The executor returns the bytes it
/// measured before and after, or `None` when the action is not one of its own.
pub trait External {
    fn execute(&self, action: &Action, cancel: &CancelToken) -> Option<Result<(u64, u64)>>;
}

/// What became of one action: measured sizes, or the reason nothing was done.
enum Done {
    Measured(u64, u64),
    /// Given back to the user; whether the administrator was needed.
    Fixed(bool),
    Skipped(&'static str),
}

fn subject(kind: &ActionKind) -> std::path::PathBuf {
    match kind {
        ActionKind::CompressNative { path, .. }
        | ActionKind::AdoptIntoStore { path }
        | ActionKind::CleanDirectory { path }
        | ActionKind::PruneCache { path }
        | ActionKind::CleanVariants { path }
        | ActionKind::FixAccess { path } => path.clone(),
        ActionKind::DedupFiles { paths, .. } => paths.first().cloned().unwrap_or_default(),
        ActionKind::DockerRemove { context, .. } | ActionKind::DockerBuildCachePrune { context, .. } => format!("docker:{context}").into(),
    }
}

impl Engine {
    /// Apply the selected actions of `plan`. `report` is the scan the plan was built from; it
    /// only supplies the activity tier used to pick a compression level.
    pub fn apply(
        &self,
        plan: &Plan,
        report: Option<&ScanReport>,
        external: Option<&dyn External>,
        sink: &dyn ProgressSink,
        cancel: &CancelToken,
    ) -> ApplyReport {
        let started = Instant::now();
        let mut out = ApplyReport { plan: plan.id.clone(), ..Default::default() };
        // A directory the user chose to delete is neither compressed first nor cleaned in
        // parts: the deletion covers it all.
        let deleted: Vec<&Path> = plan
            .selected()
            .filter_map(|a| match &a.kind {
                ActionKind::CleanDirectory { path } => Some(path.as_path()),
                _ => None,
            })
            .collect();
        // Directories whose content must first be given back to the user: what else is done
        // to them waits for that, and is skipped when it did not happen.
        let needs_fix: Vec<&Path> = plan
            .actions
            .iter()
            .filter_map(|a| match &a.kind {
                ActionKind::FixAccess { path } => Some(path.as_path()),
                _ => None,
            })
            .collect();
        let mut fixed: Vec<std::path::PathBuf> = Vec::new();
        // Every selected directory is given back first and together: one password for all.
        let to_fix: Vec<&Path> = plan
            .selected()
            .filter_map(|a| match &a.kind {
                ActionKind::FixAccess { path } => Some(path.as_path()),
                _ => None,
            })
            .collect();
        let mut fix_results: Vec<(std::path::PathBuf, Result<access::Fixed>)> = if to_fix.is_empty() || cancel.is_cancelled() {
            Vec::new()
        } else {
            to_fix.iter().map(|p| p.to_path_buf()).zip(self.fix_access(&to_fix, cancel)).collect()
        };
        for action in plan.selected() {
            let action_started = Instant::now();
            let path = subject(&action.kind);
            let waiting = !matches!(action.kind, ActionKind::FixAccess { .. })
                && !matches!(action.kind, ActionKind::DedupFiles { .. } | ActionKind::DockerRemove { .. } | ActionKind::DockerBuildCachePrune { .. })
                && needs_fix.iter().any(|p| path.starts_with(p) && !fixed.iter().any(|f| f == p));
            let superseded = match &action.kind {
                ActionKind::CleanDirectory { path } => deleted.iter().any(|d| path != d && path.starts_with(d)),
                ActionKind::AdoptIntoStore { path }
                | ActionKind::CompressNative { path, .. }
                | ActionKind::PruneCache { path }
                | ActionKind::CleanVariants { path } => deleted.iter().any(|d| path.starts_with(d)),
                _ => false,
            };
            let (outcome, before, after) = if cancel.is_cancelled() {
                (Outcome::Cancelled, 0, 0)
            } else if superseded {
                (Outcome::Skipped { reason: "deleted-instead".into() }, 0, 0)
            } else if waiting {
                (Outcome::Skipped { reason: "unmovable".into() }, 0, 0)
            } else {
                let result = match &action.kind {
                    ActionKind::FixAccess { path } => match fix_results.iter().position(|(p, _)| p == path) {
                        Some(i) => fix_results.swap_remove(i).1.map(|fixed| match fixed {
                            access::Fixed::Opened => Done::Fixed(false),
                            access::Fixed::WithPassword => Done::Fixed(true),
                        }),
                        None => Ok(Done::Skipped("changed")),
                    },
                    _ => self.run(action, plan.migration.as_deref(), report, external, sink, cancel),
                };
                match result {
                    Ok(Done::Measured(before, after)) => (Outcome::Done, before, after),
                    Ok(Done::Fixed(password)) => {
                        out.fixed_with_password += u32::from(password);
                        (Outcome::Done, 0, 0)
                    }
                    Ok(Done::Skipped(reason)) => (Outcome::Skipped { reason: reason.to_string() }, 0, 0),
                    Err(Error::Cancelled) => (Outcome::Cancelled, 0, 0),
                    Err(error) => (Outcome::Failed { error: (&error).into() }, 0, 0),
                }
            };
            let (label, detail) = match &outcome {
                Outcome::Done => ("done", String::new()),
                Outcome::Skipped { reason } => ("skipped", reason.clone()),
                Outcome::Failed { error } => ("failed", format!("{}: {}", error.code, error.message)),
                Outcome::Cancelled => ("cancelled", String::new()),
            };
            // Adoption and restoration record themselves, with the same figures.
            if !matches!(action.kind, ActionKind::AdoptIntoStore { .. }) || label == "skipped" {
                self.record(action.kind.id(), &path, label, (before, after), action_started, &detail);
            }
            if matches!(action.kind, ActionKind::FixAccess { .. }) && matches!(outcome, Outcome::Done) {
                fixed.push(path.clone());
            }
            out.record(ActionResult {
                action: action.id,
                kind: action.kind.id().to_string(),
                outcome,
                physical_before: before,
                physical_after: after,
            });
        }
        out.duration_ms = started.elapsed().as_millis() as u64;
        out
    }

    fn run(
        &self,
        action: &Action,
        migration: Option<&str>,
        report: Option<&ScanReport>,
        external: Option<&dyn External>,
        sink: &dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<Done> {
        match &action.kind {
            ActionKind::AdoptIntoStore { path } => {
                // The directory must still be what the plan said it was.
                let Some(candidate) = self.recognize(path) else { return Ok(Done::Skipped("changed")) };
                if candidate.link_source {
                    return Ok(Done::Skipped("link-source"));
                }
                let target = report.and_then(|r| r.targets().find(|t| &t.path == path));
                let tier = target.map_or(Tier::Warm, |t| t.tier);
                let options = AdoptOptions {
                    rule: Some(candidate.rule),
                    ecosystem: Some(candidate.ecosystem.id().to_string()),
                    level: Some(plan::compression_level(tier, &self.config)),
                    assume_idle: false,
                    migration: migration.and_then(migrate::Migration::parse),
                    // The store is what the scan expects to remain of the directory.
                    expected_store: target.map(|t| t.size.logical.saturating_sub(action.estimated_savings)),
                };
                let report = self.adopt(path, &options, sink, cancel)?;
                Ok(Done::Measured(report.physical_before, report.physical_after))
            }
            ActionKind::CompressNative { path, algorithm } => self.compress_native(path, algorithm, cancel),
            ActionKind::DedupFiles { hash, paths } => self.dedup(hash, paths, cancel),
            ActionKind::CleanDirectory { path } => self.clean(path, cancel).map(|freed| Done::Measured(freed, 0)),
            ActionKind::PruneCache { path } => self.prune(path, cancel),
            ActionKind::CleanVariants { path } => self.clean_variants(path, cancel),
            ActionKind::FixAccess { path } => match self.fix_access(&[path.as_path()], cancel).pop() {
                Some(result) => result.map(|fixed| Done::Fixed(fixed == access::Fixed::WithPassword)),
                None => Ok(Done::Skipped("changed")),
            },
            ActionKind::DockerRemove { .. } | ActionKind::DockerBuildCachePrune { .. } => match external.and_then(|e| e.execute(action, cancel)) {
                Some(result) => result.map(|(before, after)| Done::Measured(before, after)),
                None => Ok(Done::Skipped("no-executor")),
            },
        }
    }

    fn compress_native(&self, path: &Path, algorithm: &str, cancel: &CancelToken) -> Result<Done> {
        let Some(candidate) = self.recognize(path) else { return Ok(Done::Skipped("changed")) };
        let all = self.volumes();
        let volume = volumes::volume_for(&all, path).ok_or_else(|| Error::Unsupported(format!("no known volume holds {}", path.display())))?;
        let native = matches!(
            backend::compression_backend(volume, self.config.compression.experimental_backends),
            Some(BackendId::BtrfsCompression | BackendId::NtfsCompression)
        );
        if !native {
            return Ok(Done::Skipped("experimental-backend"));
        }
        if self.config.is_protected(path) {
            return Ok(Done::Skipped("protected"));
        }
        if managed::find(&self.layout, &all, self.uid, path).is_some() {
            return Ok(Done::Skipped("already-managed"));
        }
        let backend = if volume.fs_type == "btrfs" { BackendId::BtrfsCompression } else { BackendId::NtfsCompression };
        let before = fingerprint(path, cancel)?;
        // Allocation figures of a compressing filesystem are not per file: the honest measure
        // is what the volume itself reports as freed.
        let free_before = safefs::free_space(path)?;
        slimmy_storage::native::enable(path, algorithm, &mut |_, _| cancel.checkpoint())?;
        let freed = safefs::free_space(path)?.saturating_sub(free_before).min(before.physical);
        let id = managed::new_id(path);
        let mut origin = Origin::new(&id, path, backend, Some(candidate.rule), Some(candidate.ecosystem.id().to_string()), algorithm, 0);
        origin.files = before.files;
        origin.logical_bytes = before.logical;
        origin.physical_before = before.physical;
        origin.physical_after = before.physical - freed;
        safefs::create_private_dir(&self.layout.native_dir())?;
        managed::write_json(&self.layout.native_dir().join(format!("{id}.json")), &origin)?;
        Ok(Done::Measured(origin.physical_before, origin.physical_after))
    }

    fn dedup(&self, hash: &str, paths: &[std::path::PathBuf], cancel: &CancelToken) -> Result<Done> {
        if !self.config.dedup.enabled {
            return Ok(Done::Skipped("disabled"));
        }
        let all = self.volumes();
        let mut files = Vec::new();
        for path in paths {
            if self.config.is_protected(path) {
                continue;
            }
            let Ok(md) = FileMeta::of(path) else { continue };
            // Only on volumes whose filesystem shares extents on request, one domain each.
            let Some(volume) = all.iter().position(|v| Some(v) == volumes::volume_for(&all, path)) else { continue };
            if md.is_file && md.uid == self.uid && all[volume].capabilities.dedupe_range {
                files.push(Duplicate {
                    path: path.clone(),
                    id: md.id,
                    size: md.logical,
                    physical: md.physical,
                    uid: md.uid,
                    mtime: md.mtime,
                    domain: volume as u32,
                });
            }
        }
        let Some(size) = files.first().map(|f| f.size) else { return Ok(Done::Skipped("changed")) };
        files.retain(|f| f.size == size);
        if files.len() < 2 {
            return Ok(Done::Skipped("changed"));
        }
        let mut digest = [0u8; 32];
        for (index, byte) in digest.iter_mut().enumerate() {
            *byte = hash.get(index * 2..index * 2 + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()).unwrap_or(0);
        }
        // The hash recorded in the plan is informative: the kernel compares the bytes itself
        // before it shares anything.
        let outcome = slimmy_dedup::merge(&Group { hash: digest, size, files }, cancel)?;
        if outcome.merged == 0 {
            let reason = outcome.skipped.first().map_or("changed", |s| s.reason.id());
            return Ok(Done::Skipped(reason));
        }
        Ok(Done::Measured(outcome.bytes_shared, 0))
    }

    /// Delete a regenerable directory. The irreversible action of this engine, hence the most
    /// guarded: the directory must, at this very moment, still be recognized by an adapter on
    /// evidence, be regenerable, belong to the user, be idle, and be neither protected nor a
    /// repository. Returns the bytes freed.
    pub fn clean(&self, path: &Path, cancel: &CancelToken) -> Result<u64> {
        let refuse = |why: &str| Err(Error::Refused(format!("{}: {why}", path.display())));
        if !path.is_absolute() || path.parent().is_none() {
            return refuse("not an absolute path below a directory");
        }
        if self.config.is_protected(path) {
            return refuse("protected by the configuration");
        }
        if path.components().any(|c| c.as_os_str() == ".git") {
            return refuse("inside a Git directory");
        }
        let all = self.volumes();
        if let Some(m) = managed::find(&self.layout, &all, self.uid, path) {
            // A managed directory is deleted by deleting its store; the path disappears with it.
            // Never in the middle of a move: the container then holds the only copy of part of
            // the files, and the journal decides what happens to them.
            if managed::Journal::load(&m.location).is_some() {
                return Err(Error::Busy(format!("an interrupted operation on {} must be repaired first", path.display())));
            }
            if std::fs::symlink_metadata(m.location.join("original")).is_ok() {
                return refuse("the original directory is still kept beside its store; repair it first");
            }
            if m.origin.rule.is_none() {
                return refuse("it was adopted by hand, not recognized as regenerable");
            }
            let context = migrate::Context {
                layout: &self.layout,
                config: &self.config,
                volumes: &all,
                uid: self.uid,
                helper: self.helper.clone(),
                home: Some(self.env.home.clone()),
            };
            match mount::state(path) {
                MountState::Mounted => {
                    if self.recognize(path).is_none_or(|c| !c.regenerable) {
                        return refuse("no longer recognized as a regenerable directory");
                    }
                    migrate::ensure_idle(path, false)?;
                    context.unmount(&m)?;
                }
                MountState::Stale => mount::detach_stale(path)?,
                MountState::NotMounted => {}
            }
            let freed = fingerprint(&m.location, cancel)?.physical;
            mount::wait_store_released(&m.store_dir(), std::time::Duration::from_secs(60));
            let md = FileMeta::of(&m.location).map_err(|e| Error::io(m.location.display().to_string(), e))?;
            safefs::remove_tree(&m.location, md.id)?;
            if mount::is_placeholder(path) {
                mount::remove_placeholder(path)?;
            }
            return Ok(freed);
        }
        if slimmy_core::paths::canonical(path).map_err(|e| Error::io(path.display().to_string(), e))? != path {
            return refuse("give the real path (no symbolic link on the way)");
        }
        let Some(candidate) = self.recognize(path).or_else(|| self.recognize_cache(path)) else {
            return refuse("not recognized by any adapter as a cache, dependency or build directory");
        };
        if !candidate.regenerable || candidate.kind == TargetKind::Toolchain {
            return refuse("its content cannot be regenerated by the project's tools");
        }
        if candidate.link_source {
            return refuse("other directories link into it; clean it with its own tool");
        }
        let md = FileMeta::of(path).map_err(|e| Error::io(path.display().to_string(), e))?;
        if !md.is_dir || md.uid != self.uid {
            return refuse("not a directory of this user");
        }
        if path.join(".git").exists() {
            return refuse("it holds a Git repository");
        }
        if volumes::all_mount_points().iter().any(|(mount, _)| mount.starts_with(path)) {
            return refuse("it is, or contains, a mount point");
        }
        if volumes::all_mount_points().iter().any(|(mount, fs_type)| fs_type == volumes::SLIMMY_FUSE_TYPE && path.starts_with(mount)) {
            return refuse("it lies in a directory Slimmy serves from a store; clean the whole directory instead");
        }
        migrate::ensure_idle(path, false)?;
        // A deletion that stops halfway leaves a broken directory: refused up front instead.
        #[cfg(unix)]
        slimmy_storage::transfer::check_movable(path)?;
        let before = fingerprint(path, cancel)?;
        cancel.checkpoint()?;
        // Removal is tied to the inode that was just examined: a directory swapped in at the
        // last moment is refused, and nothing outside the tree can be reached through a link.
        safefs::remove_tree(path, md.id)?;
        if let Some(parent) = path.parent() {
            safefs::fsync_dir(parent)?;
        }
        Ok(before.physical.saturating_sub(before.linked_outside))
    }

    /// Delete the superseded builds inside the target at `path`, chosen again from the disk
    /// now by the rule that recognizes it, and measure what that gave back.
    fn clean_variants(&self, path: &Path, cancel: &CancelToken) -> Result<Done> {
        let refuse = |why: &str| Err(Error::Refused(format!("{}: {why}", path.display())));
        let Some(candidate) = self.recognize(path) else { return Ok(Done::Skipped("changed")) };
        let patterns = self.registry.variants(&candidate.rule);
        if patterns.is_empty() || !candidate.regenerable || candidate.link_source {
            return Ok(Done::Skipped("changed"));
        }
        if self.config.is_protected(path) {
            return refuse("protected by the configuration");
        }
        if slimmy_core::paths::canonical(path).map_err(|e| Error::io(path.display().to_string(), e))? != path {
            return refuse("give the real path (no symbolic link on the way)");
        }
        if volumes::all_mount_points().iter().any(|(mount, fs_type)| fs_type == volumes::SLIMMY_FUSE_TYPE && path.starts_with(mount)) {
            return refuse("it is served from a store; clean the whole directory instead");
        }
        // A build running now could be using one of them.
        migrate::ensure_idle(path, false)?;
        let mut freed = 0;
        for variant in slimmy_scanner::variants::stale(path, patterns, slimmy_platform::now()) {
            cancel.checkpoint()?;
            let md = FileMeta::of(&variant.path).map_err(|e| Error::io(variant.path.display().to_string(), e))?;
            if !md.is_dir || md.uid != self.uid {
                continue;
            }
            // Tied to the inode just examined: nothing swapped in at the last moment is removed.
            safefs::remove_tree(&variant.path, md.id)?;
            freed += variant.reclaimable;
        }
        safefs::fsync_dir(path)?;
        Ok(Done::Measured(freed, 0))
    }

    /// Have the tool that owns the cache at `path` remove what nothing uses any more, with
    /// the command its adapter rule declares, and measure what that gave back.
    fn prune(&self, path: &Path, cancel: &CancelToken) -> Result<Done> {
        // Plans can be old and are plain files: the command comes from the rules, now.
        let Some(candidate) = self.recognize(path) else { return Ok(Done::Skipped("changed")) };
        let Some(command) = self.registry.prune(&candidate.rule) else { return Ok(Done::Skipped("changed")) };
        if self.config.is_protected(path) {
            return Err(Error::Refused(format!("{}: protected by the configuration", path.display())));
        }
        let before = fingerprint(path, cancel)?.physical;
        let line = command.join(" ");
        let mut child = std::process::Command::new(&command[0])
            .args(&command[1..])
            .current_dir(&self.env.home)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| Error::io(line.clone(), e))?;
        let stderr = child.stderr.take();
        let reader = std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(mut stderr) = stderr {
                let _ = std::io::Read::read_to_string(&mut stderr, &mut text);
            }
            text
        });
        let status = loop {
            if cancel.is_cancelled() {
                // The tools named in the rules stop safely when interrupted.
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::Cancelled);
            }
            match child.try_wait().map_err(|e| Error::io(line.clone(), e))? {
                Some(status) => break status,
                None => std::thread::sleep(std::time::Duration::from_millis(200)),
            }
        };
        let errors = reader.join().unwrap_or_default();
        if !status.success() {
            let last = errors.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
            return Err(Error::io(line, std::io::Error::other(format!("{status}: {last}"))));
        }
        let after = fingerprint(path, cancel).map(|f| f.physical).unwrap_or(0);
        Ok(Done::Measured(before, after.min(before)))
    }
}
