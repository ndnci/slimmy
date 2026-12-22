//! From a scan report to a plan: what could be done, why, for how much, at what risk, and
//! whether it can be undone. Building a plan touches nothing.

use slimmy_core::config::Config;
use slimmy_core::model::{Abandoned, ScanReport, Target, TargetKind, Tier};
use slimmy_core::plan::{Action, ActionKind, Plan, Reversibility, Risk, Skipped};
use slimmy_platform::volumes;
use slimmy_storage::backend::{self, BackendId};
use std::collections::HashMap;
use std::path::Path;

/// Below this, moving a directory into a store is not worth the disruption.
pub const MIN_WORTHWHILE_SAVINGS: u64 = 16 << 20;

/// On a volume short of space, how long a folder must have been left alone before the daemon
/// moves it (instead of `scan.hot_window_secs`).
pub const PRESSURE_QUIET_SECS: i64 = 15 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PlanOptions {
    /// Offer (never pre-select) the deletion of regenerable directories.
    pub include_cleanup: bool,
    /// Built for the daemon: only what the user approved in advance, nothing that needs a
    /// directory to be taken away from a project in active use, never any deletion.
    pub automatic: bool,
    pub min_savings: u64,
}

impl Default for PlanOptions {
    fn default() -> Self {
        PlanOptions { include_cleanup: false, automatic: false, min_savings: MIN_WORTHWHILE_SAVINGS }
    }
}

fn level_for(tier: Tier, config: &Config) -> i32 {
    match tier {
        Tier::Hot => config.compression.level_hot,
        Tier::Warm => config.compression.level_warm,
        Tier::Cold => config.compression.level_cold,
    }
}

/// Compression level a directory of this tier is stored with.
pub fn compression_level(tier: Tier, config: &Config) -> i32 {
    level_for(tier, config)
}

fn plan_id(report: &ScanReport, created_at: i64) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&created_at.to_le_bytes());
    hasher.update(&report.started_at.to_le_bytes());
    hasher.update(&std::process::id().to_le_bytes());
    for target in report.targets() {
        hasher.update(target.path.as_os_str().as_encoded_bytes());
    }
    hasher.finalize().to_hex()[..12].to_string()
}

/// Build the plan for `report` under `config`.
pub fn build(report: &ScanReport, config: &Config, options: &PlanOptions) -> Plan {
    let created_at = slimmy_platform::now();
    let mut plan = Plan { id: plan_id(report, created_at), created_at, actions: Vec::new(), skipped: Vec::new(), migration: None };
    let mut next_id = 1u32;
    let mut push = |plan: &mut Plan,
                    kind: ActionKind,
                    reason: &str,
                    target: Option<&Target>,
                    savings: u64,
                    risk: Risk,
                    reversibility: Reversibility,
                    selected: bool| {
        plan.actions.push(Action {
            id: next_id,
            kind,
            reason: reason.to_string(),
            ecosystem: target.map(|t| t.ecosystem.id().to_string()),
            estimated_savings: savings,
            risk,
            reversibility,
            selected,
        });
        next_id += 1;
    };
    let skip = |plan: &mut Plan, path: &Path, reason: &str| plan.skipped.push(Skipped { path: path.to_path_buf(), reason: reason.to_string() });

    let protected_projects: Vec<&Path> = report.projects.iter().filter(|p| p.protected).map(|p| p.root.as_path()).collect();
    // What abandoned worktrees hold: nothing will build them again.
    let abandoned: HashMap<&Path, Abandoned> = report
        .projects
        .iter()
        .filter_map(|p| Some((p, p.vcs.abandoned?)))
        .flat_map(|(p, why)| p.targets.iter().map(move |t| (t.path.as_path(), why)))
        .collect();
    let mut targets: Vec<&Target> = report.targets().collect();
    targets.sort_by(|a, b| b.estimate.compression.cmp(&a.estimate.compression).then(a.path.cmp(&b.path)));

    for target in targets {
        let path = target.path.as_path();
        let first = plan.actions.len();
        if target.managed {
            continue; // already done; listed by `status`, not by a plan
        }
        if config.is_protected(path) || protected_projects.iter().any(|root| path.starts_with(root)) {
            skip(&mut plan, path, "protected");
            continue;
        }
        if options.automatic && (!config.automation.enabled || !config.is_approved(path)) {
            skip(&mut plan, path, "not-approved");
            continue;
        }
        if options.automatic && config.is_skipped(path) {
            skip(&mut plan, path, "left-alone");
            continue;
        }
        // Something inside cannot be moved or deleted by this user: either would stop halfway.
        // Unattended, the directory waits. On request, the fix comes first (giving the files
        // back to the user, with the system's password dialog when another user owns them),
        // and what follows it is offered unticked: it only runs once the fix has.
        let blocked = target.blocked.is_some();
        if blocked {
            if options.automatic {
                skip(&mut plan, path, "unmovable");
                continue;
            }
            push(
                &mut plan,
                ActionKind::FixAccess { path: path.to_path_buf() },
                "unmovable",
                Some(target),
                0,
                Risk::Low,
                Reversibility::Reversible,
                false,
            );
        }
        let volume = volumes::volume_for(&report.volumes, path);
        let backend = volume.and_then(|v| backend::compression_backend(v, config.compression.experimental_backends));

        // Irreversible cleanup is offered on request only, for what tools can rebuild; never
        // selected on the user's behalf, never automatic.
        let offer_cleanup = options.include_cleanup && !options.automatic && target.regenerable && !target.active && !target.link_source;
        // A whole directory once nobody touched it for a long time; build output at any time,
        // since the next build makes it again (what `cargo clean` does).
        // In an abandoned worktree, anything tools regenerate, however recently it was used.
        let abandoned = abandoned.get(path).copied();
        let cleanable = offer_cleanup
            && target.kind != TargetKind::Toolchain
            && (target.tier == Tier::Cold || target.kind == TargetKind::BuildArtifacts || abandoned.is_some())
            && target.estimate.cleanup > 0;
        if offer_cleanup && (!cleanable || (target.tier != Tier::Cold && abandoned.is_none())) {
            // In a target still in use, the tool's own cache alone: the build starts it again
            // by itself, a little slower once. Listed first, so it goes before any move.
            for part in target.caches.iter().filter(|part| part.reclaimable >= MIN_WORTHWHILE_SAVINGS) {
                push(
                    &mut plan,
                    ActionKind::CleanDirectory { path: part.path.clone() },
                    "rebuildable-cache",
                    Some(target),
                    part.reclaimable,
                    Risk::Low,
                    Reversibility::Irreversible,
                    false,
                );
            }
            // Old builds that newer ones replaced: what stays is what is in use.
            if let Some(stale) = target.stale_variants.filter(|stale| stale.reclaimable >= MIN_WORTHWHILE_SAVINGS) {
                push(
                    &mut plan,
                    ActionKind::CleanVariants { path: path.to_path_buf() },
                    "superseded-builds",
                    Some(target),
                    stale.reclaimable,
                    Risk::Low,
                    Reversibility::Irreversible,
                    false,
                );
            }
        }
        // A cache whose own tool can drop what nothing uses any more: often the better first
        // step, since what is still used stays. How much it frees is only known afterwards.
        if options.include_cleanup && !options.automatic && target.prunable && !target.active && target.size.physical >= MIN_WORTHWHILE_SAVINGS {
            push(
                &mut plan,
                ActionKind::PruneCache { path: path.to_path_buf() },
                "tool-prune",
                Some(target),
                0,
                Risk::Low,
                Reversibility::Irreversible,
                false,
            );
        }

        // Transparent compression.
        let compress_allowed = !options.automatic || config.automation.compress;
        match backend {
            _ if !compress_allowed => {}
            // Implemented for this filesystem, but not validated yet: opt-in only.
            None if volume.is_some_and(|v| backend::compression_backend(v, true).is_some()) => skip(&mut plan, path, "experimental-backend"),
            None => skip(&mut plan, path, "unsupported"),
            Some(_) if target.estimate.compression < options.min_savings => skip(&mut plan, path, "not-worth-it"),
            Some(BackendId::SlimstoreFuse) if target.link_source => skip(&mut plan, path, "link-source"),
            Some(BackendId::SlimstoreFuse) if target.active => skip(&mut plan, path, "active"),
            Some(BackendId::SlimstoreFuse) => {
                // Unattended, a directory is only moved once its project has gone quiet; sooner
                // when its volume is short of space and the user lets Slimmy act on it.
                let pressed = config.automation.act_on_disk_pressure
                    && volume.is_some_and(|v| v.short_of_space(config.automation.disk_pressure_percent))
                    && target.newest_mtime.is_some_and(|newest| report.started_at - newest >= PRESSURE_QUIET_SECS);
                let quiet = pressed || target.tier == Tier::Cold || (target.tier == Tier::Warm && !config.automation.adopt_cold);
                if options.automatic && !quiet {
                    skip(&mut plan, path, "recently-used");
                } else {
                    push(
                        &mut plan,
                        ActionKind::AdoptIntoStore { path: path.to_path_buf() },
                        "compressible-content",
                        Some(target),
                        target.estimate.compression,
                        Risk::Low,
                        Reversibility::RequiresDowntime,
                        true,
                    );
                }
            }
            Some(_) => {
                push(
                    &mut plan,
                    ActionKind::CompressNative { path: path.to_path_buf(), algorithm: "zstd".into() },
                    "compressible-content",
                    Some(target),
                    target.estimate.compression,
                    Risk::Low,
                    Reversibility::Reversible,
                    true,
                );
            }
        }

        // The whole directory.
        if cleanable {
            // Dependencies need the network and a lock file to come back; build output does not.
            let risk = if target.kind == TargetKind::Dependencies || target.kind == TargetKind::GlobalCache { Risk::Medium } else { Risk::Low };
            push(
                &mut plan,
                ActionKind::CleanDirectory { path: path.to_path_buf() },
                match abandoned {
                    Some(why) => why.reason(),
                    None if target.tier == Tier::Cold => "unused-regenerable",
                    None => "rebuilt-on-next-build",
                },
                Some(target),
                target.estimate.cleanup,
                risk,
                Reversibility::Irreversible,
                false,
            );
        }
        if blocked {
            for action in &mut plan.actions[first..] {
                action.selected = false;
            }
        }
    }

    if !options.automatic || config.automation.dedup {
        for group in report.duplicates.iter().filter(|g| g.reclaimable > 0) {
            // Only where the filesystem itself can share extents; duplicates inside a store
            // are shared by the store when the directory is adopted.
            let shareable =
                group.paths.iter().filter(|p| volumes::volume_for(&report.volumes, p).is_some_and(|v| v.capabilities.dedupe_range)).count() >= 2;
            let allowed = group.paths.iter().all(|p| !config.is_protected(p) && (!options.automatic || config.is_approved(p)));
            // Kernel-verified extent sharing is implemented but not validated on real
            // workloads yet, so it follows the same opt-in as the other experimental backends.
            if shareable && allowed && config.dedup.enabled && config.compression.experimental_backends {
                push(
                    &mut plan,
                    ActionKind::DedupFiles { hash: group.hash.clone(), paths: group.paths.clone() },
                    "duplicate-content",
                    None,
                    group.reclaimable,
                    Risk::Low,
                    Reversibility::ContentPreserving,
                    true,
                );
            }
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use slimmy_core::model::{Capabilities, DuplicateGroup, Ecosystem, Estimate, Project, ScanMode, SizeInfo, VcsInfo, Volume};
    use std::path::PathBuf;

    fn volume(mount: &str, caps: Capabilities) -> Volume {
        Volume {
            mount_point: mount.into(),
            device: "d".into(),
            fs_type: "ext4".into(),
            total: 1 << 40,
            available: 1 << 39,
            read_only: false,
            removable: false,
            network: false,
            capabilities: caps,
        }
    }

    fn target(path: &str, compression: u64, tier: Tier) -> Target {
        Target {
            path: path.into(),
            ecosystem: Ecosystem::Rust,
            kind: TargetKind::BuildArtifacts,
            rule: "rust.target".into(),
            evidence: None,
            regenerable: true,
            size: SizeInfo { logical: compression * 2, physical: compression * 2, ..Default::default() },
            estimate: Estimate { compression, cleanup: compression * 2, ..Default::default() },
            active: false,
            tier,
            newest_mtime: None,
            managed: false,
            link_source: false,
            caches: Vec::new(),
            prunable: false,
            blocked: None,
            stale_variants: None,
        }
    }

    fn report(targets: Vec<Target>) -> ScanReport {
        let project = Project {
            root: "/home/dev/code/app".into(),
            name: "app".into(),
            ecosystems: vec![Ecosystem::Rust],
            manifests: vec![],
            monorepo: false,
            vcs: VcsInfo::default(),
            targets,
            last_activity: None,
            tier: Tier::Warm,
            protected: false,
        };
        let fuse = Capabilities { fuse: true, hardlinks: true, sparse: true, ..Default::default() };
        ScanReport {
            version: "0".into(),
            mode: ScanMode::Quick,
            roots: vec![],
            started_at: 0,
            duration_ms: 0,
            completed: true,
            volumes: vec![volume("/", fuse)],
            projects: vec![project],
            global_caches: vec![],
            duplicates: vec![],
            duplicate_savings: 0,
            overlap: 0,
            files_scanned: 0,
            warnings: vec![],
            totals: Default::default(),
            estimate: Default::default(),
            by_ecosystem: vec![],
        }
    }

    #[test]
    #[cfg(not(target_os = "linux"))]
    fn the_store_is_not_offered_where_it_does_not_run() {
        let report = report(vec![target("/home/dev/code/app/target", 1 << 30, Tier::Cold)]);
        let plan = build(&report, &Config::default(), &PlanOptions::default());
        assert!(plan.actions.is_empty());
        assert_eq!(skipped(&plan), [("/home/dev/code/app/target".to_string(), "unsupported")]);
    }

    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn kinds(plan: &Plan) -> Vec<(&str, bool)> {
        plan.actions.iter().map(|a| (a.kind.id(), a.selected)).collect()
    }

    fn skipped(plan: &Plan) -> Vec<(String, &str)> {
        plan.skipped.iter().map(|s| (s.path.display().to_string(), s.reason.as_str())).collect()
    }

    // The store runs on Linux only: elsewhere a plan leaves the directory out as unsupported,
    // which `the_store_is_not_offered_where_it_does_not_run` checks.
    #[test]
    #[cfg(target_os = "linux")]
    fn a_default_plan_is_non_destructive() {
        let mut active = target("/home/dev/code/app/node_modules", 1 << 30, Tier::Hot);
        active.active = true;
        let mut linked = target("/home/dev/.local/share/pnpm/store", 1 << 30, Tier::Warm);
        linked.link_source = true;
        let mut managed = target("/home/dev/code/app/.next", 1 << 30, Tier::Warm);
        managed.managed = true;
        let report = report(vec![
            target("/home/dev/code/app/target", 1 << 30, Tier::Cold),
            target("/home/dev/code/app/small", 1 << 20, Tier::Cold),
            active,
            linked,
            managed,
        ]);
        let plan = build(&report, &Config::default(), &PlanOptions::default());
        assert_eq!(kinds(&plan), [("adopt-into-store", true)]);
        assert!(!plan.has_irreversible());
        assert_eq!(plan.estimated_savings(), 1 << 30);
        assert_eq!(plan.actions[0].reversibility, Reversibility::RequiresDowntime);
        assert_eq!(
            skipped(&plan),
            [
                ("/home/dev/.local/share/pnpm/store".to_string(), "link-source"),
                ("/home/dev/code/app/node_modules".to_string(), "active"),
                ("/home/dev/code/app/small".to_string(), "not-worth-it"),
            ]
        );
    }

    #[test]
    fn cleanup_is_only_offered_on_request_and_never_selected() {
        let mut toolchain = target("/home/dev/.rustup/toolchains", 1 << 30, Tier::Cold);
        toolchain.kind = TargetKind::Toolchain;
        toolchain.regenerable = false;
        let mut deps = target("/home/dev/code/app/node_modules", 1 << 30, Tier::Cold);
        deps.kind = TargetKind::Dependencies;
        let mut fresh_deps = target("/home/dev/code/web/node_modules", 1 << 30, Tier::Hot);
        fresh_deps.kind = TargetKind::Dependencies;
        let mut held = target("/home/dev/code/held/target", 1 << 30, Tier::Hot);
        held.active = true;
        let report = report(vec![
            target("/home/dev/code/app/target", 1 << 30, Tier::Cold),
            target("/home/dev/code/app/fresh", 1 << 30, Tier::Hot),
            deps,
            fresh_deps,
            held,
            toolchain,
        ]);
        let plan = build(&report, &Config::default(), &PlanOptions { include_cleanup: true, ..Default::default() });
        let cleanups: Vec<&Action> = plan.actions.iter().filter(|a| a.kind.id() == "clean-directory").collect();
        assert_eq!(
            cleanups.iter().map(|a| (subject(a), a.reason.as_str())).collect::<Vec<_>>(),
            [
                ("/home/dev/code/app/fresh", "rebuilt-on-next-build"),
                ("/home/dev/code/app/node_modules", "unused-regenerable"),
                ("/home/dev/code/app/target", "unused-regenerable"),
            ],
            "cold regenerable directories, and build output at any time; never dependencies in use, a held directory or a toolchain"
        );
        assert!(cleanups.iter().all(|a| !a.selected && a.reversibility == Reversibility::Irreversible));
        assert_eq!(
            cleanups.iter().map(|a| a.risk).collect::<Vec<_>>(),
            [Risk::Low, Risk::Medium, Risk::Low],
            "dependencies are riskier to delete than build output"
        );
        assert!(!plan.has_irreversible(), "nothing irreversible is selected by default");
    }

    #[test]
    fn what_an_abandoned_worktree_holds_is_offered_whatever_its_age() {
        let mut deps = target("/home/dev/code/app-feature/node_modules", 1 << 30, Tier::Hot);
        deps.kind = TargetKind::Dependencies;
        deps.caches = vec![slimmy_core::model::CachePart {
            path: "/home/dev/code/app-feature/node_modules/.cache".into(),
            reclaimable: 1 << 30,
            ..Default::default()
        }];
        let mut report = report(vec![deps, target("/home/dev/code/app-feature/target", 1 << 30, Tier::Hot)]);
        report.projects[0].vcs = VcsInfo { is_git: true, is_worktree: true, abandoned: Some(Abandoned::BranchDeleted), ..Default::default() };
        let plan = build(&report, &Config::default(), &PlanOptions { include_cleanup: true, ..Default::default() });
        let cleanups: Vec<(&str, &str)> =
            plan.actions.iter().filter(|a| a.kind.id() == "clean-directory").map(|a| (subject(a), a.reason.as_str())).collect();
        assert_eq!(
            cleanups,
            [
                ("/home/dev/code/app-feature/node_modules", "worktree-branch-deleted"),
                ("/home/dev/code/app-feature/target", "worktree-branch-deleted")
            ],
            "the whole directories, not their caches alone"
        );
        assert!(plan.actions.iter().filter(|a| a.kind.id() == "clean-directory").all(|a| !a.selected));
        let automatic = build(&report, &Config::default(), &PlanOptions { include_cleanup: true, automatic: true, ..Default::default() });
        assert!(automatic.actions.iter().all(|a| a.kind.id() != "clean-directory"), "never on its own");
    }

    #[test]
    fn superseded_builds_are_offered_on_request_only() {
        let mut used = target("/home/dev/code/app/target", 1 << 30, Tier::Hot);
        used.stale_variants = Some(slimmy_core::model::StaleVariants { count: 40, reclaimable: 300 << 20 });
        let report = report(vec![used]);
        let plan = build(&report, &Config::default(), &PlanOptions { include_cleanup: true, ..Default::default() });
        let offered: Vec<&Action> = plan.actions.iter().filter(|a| a.kind.id() == "clean-variants").collect();
        assert_eq!(offered.len(), 1);
        assert_eq!((offered[0].reason.as_str(), offered[0].estimated_savings, offered[0].selected), ("superseded-builds", 300 << 20, false));
        for options in [PlanOptions::default(), PlanOptions { include_cleanup: true, automatic: true, ..Default::default() }] {
            assert!(build(&report, &Config::default(), &options).actions.iter().all(|a| a.kind.id() != "clean-variants"));
        }
    }

    fn subject(action: &Action) -> &str {
        match &action.kind {
            ActionKind::CleanDirectory { path } | ActionKind::AdoptIntoStore { path } | ActionKind::FixAccess { path } => path.to_str().unwrap_or(""),
            _ => "",
        }
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn a_directory_that_cannot_be_moved_waits_for_its_fix() {
        let mut blocked = target("/home/dev/code/app/target", 1 << 30, Tier::Cold);
        blocked.blocked = Some(slimmy_core::model::Blocked { path: "/home/dev/code/app/target/docker".into(), owner: Some(0) });
        let report = report(vec![blocked]);
        let plan = build(&report, &Config::default(), &PlanOptions { include_cleanup: true, ..Default::default() });
        assert_eq!(kinds(&plan), [("fix-access", false), ("adopt-into-store", false), ("clean-directory", false)]);
        let mut config = Config::default();
        config.automation.enabled = true;
        config.automation.approved_paths = vec!["/home/dev".into()];
        let automatic = build(&report, &config, &PlanOptions { automatic: true, ..Default::default() });
        assert!(automatic.actions.is_empty());
        assert_eq!(skipped(&automatic), [("/home/dev/code/app/target".to_string(), "unmovable")]);
    }

    #[test]
    fn protected_and_unsupported_locations_are_left_out_with_the_reason() {
        let mut config = Config::default();
        config.scan.protected = vec![PathBuf::from("/home/dev/code/app/vault")];
        let mut report = report(vec![target("/home/dev/code/app/vault/target", 1 << 30, Tier::Cold), target("/mnt/usb/target", 1 << 30, Tier::Cold)]);
        report.volumes.push(volume("/mnt/usb", Capabilities::default()));
        let plan = build(&report, &config, &PlanOptions::default());
        assert!(plan.actions.is_empty());
        assert_eq!(skipped(&plan), [("/home/dev/code/app/vault/target".to_string(), "protected"), ("/mnt/usb/target".to_string(), "unsupported")]);
        // A project marked protected by the scan protects all its targets.
        report.projects[0].protected = true;
        report.projects[0].targets = vec![target("/home/dev/code/app/target", 1 << 30, Tier::Cold)];
        assert_eq!(skipped(&build(&report, &Config::default(), &PlanOptions::default())), [("/home/dev/code/app/target".to_string(), "protected")]);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn automation_stays_inside_what_was_approved() {
        let report = report(vec![
            target("/home/dev/code/app/target", 1 << 30, Tier::Cold),
            target("/home/dev/code/app/warm", 1 << 30, Tier::Warm),
            target("/home/dev/code/app/hot", 1 << 30, Tier::Hot),
            target("/home/dev/other/target", 1 << 30, Tier::Cold),
        ]);
        let options = PlanOptions { automatic: true, include_cleanup: true, ..Default::default() };
        let mut config = Config::default();
        // Automation off: nothing at all, whatever was approved.
        config.automation.approved_paths = vec![PathBuf::from("/home/dev/code")];
        assert!(build(&report, &config, &options).actions.is_empty());
        config.automation.enabled = true;
        config.automation.compress = true;
        config.automation.adopt_cold = true;
        let plan = build(&report, &config, &options);
        assert_eq!(plan.actions.len(), 1, "{:?}", kinds(&plan));
        assert!(matches!(&plan.actions[0].kind, ActionKind::AdoptIntoStore { path } if path.ends_with("app/target")));
        assert!(!plan.actions.iter().any(|a| a.reversibility == Reversibility::Irreversible), "automation never deletes");
        let reasons = skipped(&plan);
        assert!(reasons.contains(&("/home/dev/other/target".to_string(), "not-approved")));
        assert!(reasons.contains(&("/home/dev/code/app/hot".to_string(), "recently-used")));
        assert!(reasons.contains(&("/home/dev/code/app/warm".to_string(), "recently-used")));
        // With "cold only" off, warm directories are adopted too; hot ones never unattended.
        config.automation.adopt_cold = false;
        assert_eq!(build(&report, &config, &options).actions.len(), 2);
    }

    #[test]
    #[cfg(target_os = "linux")] // the store backend the folders move into
    fn a_volume_short_of_space_has_quiet_folders_moved_sooner_unless_turned_off() {
        let now = 1_000_000;
        let mut quiet = target("/home/dev/code/app/target", 1 << 30, Tier::Hot);
        quiet.newest_mtime = Some(now - PRESSURE_QUIET_SECS - 1);
        let mut building = target("/home/dev/code/app/fresh", 1 << 30, Tier::Hot);
        building.newest_mtime = Some(now - 60);
        let mut busy = target("/home/dev/code/app/busy", 1 << 30, Tier::Hot);
        busy.newest_mtime = Some(now - PRESSURE_QUIET_SECS - 1);
        busy.active = true;
        let mut report = report(vec![quiet, building, busy]);
        report.started_at = now;
        let options = PlanOptions { automatic: true, ..Default::default() };
        let mut config = Config::default();
        config.automation.enabled = true;
        config.automation.approved_paths = vec![PathBuf::from("/home/dev/code")];
        // Plenty of room: a folder used within the last hours waits.
        assert!(build(&report, &config, &options).actions.is_empty());
        // 5 % free, below the 10 % threshold: what has been quiet for a quarter of an hour moves;
        // what was written a minute ago and what is in use still wait.
        report.volumes[0].available = report.volumes[0].total / 20;
        let plan = build(&report, &config, &options);
        assert_eq!(plan.actions.len(), 1, "{:?}", kinds(&plan));
        assert!(matches!(&plan.actions[0].kind, ActionKind::AdoptIntoStore { path } if path.ends_with("app/target")));
        let reasons = skipped(&plan);
        assert!(reasons.contains(&("/home/dev/code/app/fresh".to_string(), "recently-used")));
        assert!(reasons.contains(&("/home/dev/code/app/busy".to_string(), "active")));
        // Turned off in the settings: the usual window again.
        config.automation.act_on_disk_pressure = false;
        assert!(build(&report, &config, &options).actions.is_empty());
    }

    #[test]
    fn duplicates_are_merged_only_where_the_filesystem_shares_extents() {
        let group = DuplicateGroup { hash: "ab".into(), size: 1 << 20, paths: vec!["/data/a".into(), "/data/b".into()], reclaimable: 1 << 20 };
        let mut report = report(vec![]);
        report.duplicates = vec![group.clone(), DuplicateGroup { paths: vec!["/home/dev/a".into(), "/home/dev/b".into()], ..group }];
        report.volumes.push(volume("/data", Capabilities { reflink: true, dedupe_range: true, ..Default::default() }));
        assert!(build(&report, &Config::default(), &PlanOptions::default()).actions.is_empty(), "experimental: opt-in");
        let mut config = Config::default();
        config.compression.experimental_backends = true;
        let plan = build(&report, &config, &PlanOptions::default());
        assert_eq!(kinds(&plan), [("dedup-files", true)]);
        assert_eq!(plan.actions[0].reversibility, Reversibility::ContentPreserving);
        let mut off = config.clone();
        off.dedup.enabled = false;
        assert!(build(&report, &off, &PlanOptions::default()).actions.is_empty());
    }

    #[test]
    fn unvalidated_backends_are_opt_in() {
        let mut report = report(vec![target("/pool/app/target", 1 << 30, Tier::Cold)]);
        let mut btrfs = volume(
            "/pool",
            Capabilities {
                native_compression: true,
                per_directory_compression: true,
                fuse: true,
                reflink: true,
                dedupe_range: true,
                ..Default::default()
            },
        );
        btrfs.fs_type = "btrfs".into();
        report.volumes.push(btrfs);
        let plan = build(&report, &Config::default(), &PlanOptions::default());
        assert!(plan.actions.is_empty());
        assert_eq!(skipped(&plan), [("/pool/app/target".to_string(), "experimental-backend")]);
        let mut config = Config::default();
        config.compression.experimental_backends = true;
        let plan = build(&report, &config, &PlanOptions::default());
        assert_eq!(kinds(&plan), [("compress-native", true)]);
        assert_eq!(plan.actions[0].reversibility, Reversibility::Reversible);
    }

    #[test]
    fn levels_follow_the_tier() {
        let config = Config::default();
        assert!(compression_level(Tier::Hot, &config) <= compression_level(Tier::Warm, &config));
        assert!(compression_level(Tier::Warm, &config) <= compression_level(Tier::Cold, &config));
    }
}
