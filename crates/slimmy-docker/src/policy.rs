//! What may be removed, decided from a report alone (no I/O), so that every rule can be
//! tested. The rules only ever narrow: a resource is proposed when nothing protects it.
//! Volumes are never proposed.

use crate::model::*;
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};
use slimmy_core::config::Docker as DockerConfig;
use slimmy_core::plan::{Action, ActionKind, DockerRef, Reversibility, Risk};
use std::collections::HashMap;

const COMPOSE_PROJECT: &str = "com.docker.compose.project";
const BUILTIN_NETWORKS: [&str; 3] = ["bridge", "host", "none"];

/// Which kinds of resources a cleanup looks at. Volumes are not among them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupOptions {
    pub images: bool,
    pub stopped_containers: bool,
    pub unused_networks: bool,
    pub build_cache: bool,
}

impl CleanupOptions {
    pub fn from_config(config: &DockerConfig) -> CleanupOptions {
        CleanupOptions {
            images: true,
            stopped_containers: config.prune_stopped_containers,
            unused_networks: config.prune_unused_networks,
            build_cache: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachePrune {
    /// Cache BuildKit may keep; `None` prunes by age only.
    pub keep_bytes: Option<u64>,
    pub older_than_hours: Option<u64>,
    pub estimated_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub resource: DockerRef,
    pub protection: Protection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupPlan {
    pub context: String,
    pub remove: Vec<DockerRef>,
    pub build_cache: Option<CachePrune>,
    /// Unused resources that stay, and the rule that keeps each.
    pub kept: Vec<Kept>,
    /// An upper bound: layers shared with images that stay are not given back.
    pub estimated_bytes: u64,
}

impl CleanupPlan {
    pub fn is_empty(&self) -> bool {
        self.remove.is_empty() && self.build_cache.is_none()
    }

    /// The plan as engine actions. They delete data, so none is selected by default.
    pub fn actions(&self, first_id: u32) -> Vec<Action> {
        let mut actions = Vec::new();
        let mut push = |kind: ActionKind, reason: &str, estimated_savings: u64, risk: Risk| {
            let id = first_id + actions.len() as u32;
            actions.push(Action {
                id,
                kind,
                reason: reason.to_string(),
                ecosystem: Some("docker".into()),
                estimated_savings,
                risk,
                reversibility: Reversibility::Irreversible,
                selected: false,
            });
        };
        if !self.remove.is_empty() {
            push(
                ActionKind::DockerRemove { context: self.context.clone(), resources: self.remove.clone() },
                "docker-unused-resources",
                self.remove.iter().map(|r| r.size).sum(),
                Risk::Medium,
            );
        }
        if let Some(cache) = &self.build_cache {
            push(
                ActionKind::DockerBuildCachePrune {
                    context: self.context.clone(),
                    builder: None,
                    keep_bytes: cache.keep_bytes,
                    older_than_hours: cache.older_than_hours,
                },
                "docker-build-cache",
                cache.estimated_bytes,
                Risk::Low,
            );
        }
        actions
    }
}

/// Seconds since the epoch of an RFC 3339 timestamp as Docker writes them.
pub fn parse_timestamp(text: &str) -> Option<i64> {
    let (date, rest) = text.split_once(['T', ' '])?;
    let mut ymd = date.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (ymd.next()??, ymd.next()??, ymd.next()??);
    let zone_at = rest.find(['Z', '+']).or_else(|| rest.rfind('-')).unwrap_or(rest.len());
    let (clock, zone) = rest.split_at(zone_at);
    let mut hms = clock.split(':');
    let hour: i64 = hms.next()?.parse().ok()?;
    let minute: i64 = hms.next()?.parse().ok()?;
    let second: i64 = hms.next().and_then(|s| s.split('.').next()).and_then(|s| s.parse().ok()).unwrap_or(0);
    let offset = match zone.trim() {
        "" | "Z" => 0,
        zone => {
            let sign = if zone.starts_with('-') { -1 } else { 1 };
            let (h, m) = zone[1..].split_once(':')?;
            sign * (h.parse::<i64>().ok()? * 3600 + m.parse::<i64>().ok()? * 60)
        }
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    // Days from the civil date (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

fn label_rule(labels: &Labels, rules: &[String]) -> Option<String> {
    rules
        .iter()
        .find(|rule| match rule.split_once('=') {
            Some((key, value)) => labels.get(key).is_some_and(|v| v == value),
            None => labels.contains_key(rule.as_str()),
        })
        .cloned()
}

/// The patterns as a matcher. A pattern that does not parse protects everything: a typo
/// must not turn a protection off.
fn image_patterns(patterns: &[String]) -> Result<GlobSet, String> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(Glob::new(pattern).map_err(|_| pattern.clone())?);
    }
    builder.build().map_err(|e| e.to_string())
}

/// Containers that are Coolify itself.
pub(crate) fn is_coolify_infrastructure(container: &ContainerInfo) -> bool {
    container.name == "coolify" || container.name.starts_with("coolify-") || container.image.contains("coollabsio/")
}

fn has_coolify_label(labels: &Labels) -> bool {
    labels.keys().any(|key| key == "coolify" || key.starts_with("coolify."))
}

fn compose_rule(labels: &Labels, config: &DockerConfig) -> Option<Protection> {
    let project = labels.get(COMPOSE_PROJECT)?;
    config.protect_compose_projects.contains(project).then(|| Protection::new("compose-project", project.clone()))
}

fn protect_image(image: &ImageInfo, config: &DockerConfig, patterns: &Result<GlobSet, String>, coolify: bool, now: i64) -> Option<Protection> {
    if !image.used_by.is_empty() {
        return Some(Protection::new("in-use", image.used_by.join(", ")));
    }
    if let Some(rule) = label_rule(&image.labels, &config.protect_labels) {
        return Some(Protection::new("label", rule));
    }
    match patterns {
        Err(pattern) => return Some(Protection::new("pinned", format!("invalid pattern {pattern}"))),
        Ok(set) => {
            if let Some(name) = image.tags.iter().chain(&image.digests).find(|name| set.is_match(name.as_str())) {
                return Some(Protection::new("pinned", name.clone()));
            }
        }
    }
    if let Some(protection) = compose_rule(&image.labels, config) {
        return Some(protection);
    }
    if has_coolify_label(&image.labels) || image.tags.iter().any(|tag| tag.contains("coollabsio/")) {
        return Some(Protection::new("coolify", image.display_name()));
    }
    // Coolify rolls back to earlier images of an application and prunes them itself.
    if coolify && !image.tags.is_empty() {
        return Some(Protection::new("coolify", "tagged images are left to Coolify"));
    }
    let age_hours = (now - image.created).max(0) / 3600;
    if (age_hours as u64) < config.image_min_age_hours {
        return Some(Protection::new("recent", format!("{age_hours}h")));
    }
    None
}

/// Fill in `protection` on every resource of the report.
pub fn protect(report: &mut DockerReport, config: &DockerConfig) {
    let now = report.scanned_at;
    let coolify = report.coolify.detected;
    let patterns = image_patterns(&config.protect_images);
    for image in &mut report.images {
        image.protection = protect_image(image, config, &patterns, coolify, now);
    }
    // The newest versions of each repository stay as rollback images.
    let mut by_repository: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, image) in report.images.iter().enumerate() {
        if image.protection.is_none() && !image.tags.is_empty() {
            by_repository.entry(image.repository().to_string()).or_default().push(index);
        }
    }
    for (repository, mut indexes) in by_repository {
        indexes.sort_by_key(|&index| std::cmp::Reverse(report.images[index].created));
        for &index in indexes.iter().take(config.keep_versions_per_repository as usize) {
            report.images[index].protection = Some(Protection::new("rollback", repository.clone()));
        }
    }
    for container in &mut report.containers {
        container.protection = if !container.is_stopped() {
            Some(Protection::new("in-use", container.state.clone()))
        } else if let Some(rule) = label_rule(&container.labels, &config.protect_labels) {
            Some(Protection::new("label", rule))
        } else if let Some(protection) = compose_rule(&container.labels, config) {
            Some(protection)
        } else if is_coolify_infrastructure(container) || has_coolify_label(&container.labels) || coolify {
            Some(Protection::new("coolify", container.name.clone()))
        } else {
            let age_hours = (now - container.created).max(0) / 3600;
            ((age_hours as u64) < config.image_min_age_hours).then(|| Protection::new("recent", format!("{age_hours}h")))
        };
    }
    for network in &mut report.networks {
        network.protection = if BUILTIN_NETWORKS.contains(&network.name.as_str()) {
            Some(Protection::new("builtin", network.name.clone()))
        } else if !network.used_by.is_empty() {
            Some(Protection::new("in-use", network.used_by.join(", ")))
        } else if let Some(rule) = label_rule(&network.labels, &config.protect_labels) {
            Some(Protection::new("label", rule))
        } else if let Some(protection) = compose_rule(&network.labels, config) {
            Some(protection)
        } else if coolify || network.name.starts_with("coolify") || has_coolify_label(&network.labels) {
            Some(Protection::new("coolify", network.name.clone()))
        } else {
            None
        };
    }
    for volume in &mut report.volumes {
        volume.protection = if !volume.used_by.is_empty() {
            Some(Protection::new("in-use", volume.used_by.join(", ")))
        } else if let Some(rule) = label_rule(&volume.labels, &config.protect_labels) {
            Some(Protection::new("label", rule))
        } else if let Some(protection) = compose_rule(&volume.labels, config) {
            Some(protection)
        } else if coolify || has_coolify_label(&volume.labels) {
            Some(Protection::new("coolify", volume.name.clone()))
        } else {
            None
        };
    }
}

pub(crate) fn image_ref(image: &ImageInfo) -> DockerRef {
    DockerRef { kind: "image".into(), id: image.id.clone(), name: image.display_name(), size: image.exclusive_size() }
}

pub(crate) fn container_ref(container: &ContainerInfo) -> DockerRef {
    DockerRef { kind: "container".into(), id: container.id.clone(), name: container.name.clone(), size: container.size_rw.unwrap_or(0) }
}

pub(crate) fn network_ref(network: &NetworkInfo) -> DockerRef {
    DockerRef { kind: "network".into(), id: network.id.clone(), name: network.name.clone(), size: 0 }
}

fn cache_prune(report: &DockerReport, config: &DockerConfig) -> Option<CachePrune> {
    let cutoff = report.scanned_at - config.build_cache_min_age_hours as i64 * 3600;
    let old_enough = |record: &CacheRecord| {
        let last = record.last_used_at.as_deref().and_then(parse_timestamp).or_else(|| parse_timestamp(&record.created_at));
        // A record whose age cannot be read is not counted: BuildKit applies the filter itself.
        last.is_some_and(|at| at <= cutoff)
    };
    let eligible: u64 = report.build_cache.iter().filter(|r| !r.in_use && !r.shared && old_enough(r)).map(|r| r.size).sum();
    let total = report.totals.build_cache_bytes;
    let budget = config.build_cache_budget_bytes;
    let older_than_hours = (config.build_cache_min_age_hours > 0).then_some(config.build_cache_min_age_hours);
    if budget > 0 {
        (total > budget && eligible > 0).then(|| CachePrune {
            keep_bytes: Some(budget),
            older_than_hours,
            estimated_bytes: eligible.min(total - budget),
        })
    } else {
        (eligible > 0).then_some(CachePrune { keep_bytes: None, older_than_hours, estimated_bytes: eligible })
    }
}

/// What a cleanup of this daemon would remove. `report` must have been through [`protect`]
/// with the same configuration (as [`crate::analyze`] does).
pub fn plan_cleanup(report: &DockerReport, config: &DockerConfig, options: CleanupOptions) -> CleanupPlan {
    let mut plan = CleanupPlan { context: report.context.name.clone(), remove: Vec::new(), build_cache: None, kept: Vec::new(), estimated_bytes: 0 };
    let mut sort = |resource: DockerRef, protection: &Option<Protection>, wanted: bool| match protection {
        Some(protection) if protection.reason != "in-use" && protection.reason != "builtin" => {
            plan.kept.push(Kept { resource, protection: protection.clone() })
        }
        None if wanted => plan.remove.push(resource),
        _ => {}
    };
    for image in &report.images {
        sort(image_ref(image), &image.protection, options.images);
    }
    for container in &report.containers {
        sort(container_ref(container), &container.protection, options.stopped_containers);
    }
    for network in &report.networks {
        sort(network_ref(network), &network.protection, options.unused_networks);
    }
    if options.build_cache && config.enabled {
        plan.build_cache = cache_prune(report, config);
    }
    if !config.enabled {
        plan.remove.clear();
    }
    plan.estimated_bytes = plan.remove.iter().map(|r| r.size).sum::<u64>() + plan.build_cache.as_ref().map_or(0, |c| c.estimated_bytes);
    plan
}

#[cfg(test)]
pub(crate) mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::contexts::Context;

    pub(crate) const NOW: i64 = 1_800_000_000;
    const DAY: i64 = 86_400;

    pub(crate) fn image(id: &str, tag: Option<&str>, age_days: i64, size: u64) -> ImageInfo {
        ImageInfo {
            id: format!("sha256:{id}"),
            tags: tag.map(str::to_string).into_iter().collect(),
            created: NOW - age_days * DAY,
            size,
            shared_size: Some(0),
            ..ImageInfo::default()
        }
    }

    pub(crate) fn container(name: &str, state: &str, age_days: i64) -> ContainerInfo {
        ContainerInfo {
            id: format!("c-{name}"),
            name: name.into(),
            image: "x".into(),
            state: state.into(),
            created: NOW - age_days * DAY,
            size_rw: Some(10),
            ..ContainerInfo::default()
        }
    }

    pub(crate) fn report(images: Vec<ImageInfo>, containers: Vec<ContainerInfo>) -> DockerReport {
        DockerReport {
            context: Context {
                name: "default".into(),
                host: "unix:///var/run/docker.sock".into(),
                socket: Some("/var/run/docker.sock".into()),
                remote: false,
                current: true,
                flavor: "engine".into(),
            },
            scanned_at: NOW,
            engine: EngineInfo::default(),
            images,
            containers,
            volumes: Vec::new(),
            networks: Vec::new(),
            build_cache: Vec::new(),
            builders: Vec::new(),
            compose_available: false,
            buildx_available: false,
            coolify: Coolify::default(),
            totals: Totals::default(),
            advice: Vec::new(),
        }
    }

    fn planned(mut report: DockerReport, config: &DockerConfig, options: CleanupOptions) -> CleanupPlan {
        report.coolify = crate::analyze::coolify(&report.containers);
        protect(&mut report, config);
        plan_cleanup(&report, config, options)
    }

    fn all() -> CleanupOptions {
        CleanupOptions { images: true, stopped_containers: true, unused_networks: true, build_cache: true }
    }

    fn names(refs: &[DockerRef]) -> Vec<&str> {
        refs.iter().map(|r| r.name.as_str()).collect()
    }

    #[test]
    fn timestamps_are_read_with_fractions_and_offsets() {
        assert_eq!(parse_timestamp("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_timestamp("2027-01-15T08:00:00.123456789Z"), Some(1_800_000_000));
        assert_eq!(parse_timestamp("2027-01-15T10:00:00+02:00"), Some(1_800_000_000));
        assert_eq!(parse_timestamp("2027-01-15T03:00:00.5-05:00"), Some(1_800_000_000));
        assert_eq!(parse_timestamp("2024-02-29 00:00:00Z"), Some(1_709_164_800));
        assert_eq!(parse_timestamp("yesterday"), None);
        assert_eq!(parse_timestamp("2027-13-01T00:00:00Z"), None);
    }

    #[test]
    fn only_old_unused_images_beyond_the_rollback_versions_are_proposed() {
        let mut used = image("a", Some("app:5"), 90, 100);
        used.used_by = vec!["web".into()];
        let images = vec![
            used,
            image("b", Some("app:4"), 60, 100),
            image("c", Some("app:3"), 50, 100),
            image("d", Some("app:2"), 40, 70),
            image("e", Some("app:1"), 30, 30),
            image("f", Some("tool:1"), 2, 100),
            image("g", None, 30, 5),
        ];
        let plan = planned(report(images, Vec::new()), &DockerConfig::default(), all());
        // app:1 and app:2 are the two newest unused versions; tool:1 is two days old.
        assert_eq!(names(&plan.remove), ["app:4", "app:3", "g"]);
        assert_eq!(plan.estimated_bytes, 205);
        let kept: Vec<(&str, &str)> = plan.kept.iter().map(|k| (k.resource.name.as_str(), k.protection.reason.as_str())).collect();
        assert!(kept.contains(&("app:2", "rollback")) && kept.contains(&("app:1", "rollback")) && kept.contains(&("tool:1", "recent")));
        assert!(!kept.iter().any(|(name, _)| *name == "app:5"), "an image in use is not even listed as kept");
    }

    #[test]
    fn labels_patterns_and_compose_projects_protect() {
        let config = DockerConfig {
            keep_versions_per_repository: 0,
            protect_images: vec!["registry.example.com/base/*".into()],
            protect_compose_projects: vec!["shop".into()],
            protect_labels: vec!["slimmy.protect".into(), "tier=prod".into()],
            ..DockerConfig::default()
        };
        let mut labelled = image("a", Some("one:1"), 90, 1);
        labelled.labels.insert("slimmy.protect".into(), "".into());
        let mut prod = image("b", Some("two:1"), 90, 1);
        prod.labels.insert("tier".into(), "prod".into());
        let mut staging = image("c", Some("three:1"), 90, 1);
        staging.labels.insert("tier".into(), "staging".into());
        let pinned = image("d", Some("registry.example.com/base/node:22"), 90, 1);
        let mut composed = image("e", Some("shop-web:latest"), 90, 1);
        composed.labels.insert(COMPOSE_PROJECT.into(), "shop".into());
        let plan = planned(report(vec![labelled, prod, staging, pinned, composed], Vec::new()), &config, all());
        assert_eq!(names(&plan.remove), ["three:1"]);
        let reasons: Vec<&str> = plan.kept.iter().map(|k| k.protection.reason.as_str()).collect();
        assert_eq!(reasons, ["label", "label", "pinned", "compose-project"]);
    }

    #[test]
    fn a_pattern_that_does_not_parse_protects_every_image() {
        let config = DockerConfig { keep_versions_per_repository: 0, protect_images: vec!["base/[".into()], ..DockerConfig::default() };
        let plan = planned(report(vec![image("a", Some("one:1"), 90, 1)], Vec::new()), &config, all());
        assert!(plan.remove.is_empty());
        assert_eq!(plan.kept[0].protection.reason, "pinned");
    }

    #[test]
    fn stopped_containers_and_networks_are_proposed_only_when_asked() {
        let config = DockerConfig { keep_versions_per_repository: 0, ..DockerConfig::default() };
        let mut base = report(Vec::new(), vec![container("old", "exited", 30), container("fresh", "exited", 1), container("web", "running", 30)]);
        base.networks = vec![
            NetworkInfo { id: "n1".into(), name: "bridge".into(), ..NetworkInfo::default() },
            NetworkInfo { id: "n2".into(), name: "orphan".into(), ..NetworkInfo::default() },
            NetworkInfo { id: "n3".into(), name: "busy".into(), used_by: vec!["web".into()], ..NetworkInfo::default() },
        ];
        base.volumes = vec![VolumeInfo { name: "pgdata".into(), size: Some(1 << 30), ..VolumeInfo::default() }];
        let quiet = planned(base.clone(), &config, CleanupOptions::from_config(&config));
        assert!(quiet.remove.is_empty(), "{:?}", quiet.remove);
        let plan = planned(base, &config, all());
        assert_eq!(names(&plan.remove), ["old", "orphan"]);
        assert!(plan.remove.iter().all(|r| r.kind != "volume"), "volumes are never proposed");
    }

    #[test]
    fn with_coolify_only_dangling_images_are_proposed() {
        let config = DockerConfig { keep_versions_per_repository: 0, ..DockerConfig::default() };
        let mut app = container("app-x1", "exited", 30);
        app.labels.insert("coolify.managed".into(), "true".into());
        let containers = vec![container("coolify", "running", 30), container("coolify-db", "running", 30), app, container("unrelated", "exited", 30)];
        let mut base = report(vec![image("a", Some("x1:abc123"), 90, 10), image("b", None, 90, 4)], containers);
        base.networks = vec![NetworkInfo { id: "n".into(), name: "coolify".into(), ..NetworkInfo::default() }];
        let plan = planned(base, &config, all());
        assert_eq!(plan.remove.len(), 1);
        assert_eq!(plan.remove[0].id, "sha256:b");
        assert!(plan.kept.iter().all(|k| k.protection.reason == "coolify"));
        assert_eq!(plan.kept.len(), 4, "{:?}", plan.kept);
    }

    #[test]
    fn build_cache_is_pruned_by_age_and_down_to_the_budget() {
        let record = |id: &str, size: u64, age_hours: i64, in_use: bool| CacheRecord {
            id: id.into(),
            size,
            in_use,
            created_at: "2026-01-01T00:00:00Z".into(),
            last_used_at: Some(format!("2027-01-{:02}T08:00:00Z", 15 - age_hours / 24)),
            ..CacheRecord::default()
        };
        let mut base = report(Vec::new(), Vec::new());
        base.build_cache = vec![record("old", 600, 240, false), record("busy", 300, 240, true), record("new", 100, 24, false)];
        base.totals.build_cache_bytes = 1000;
        let by_age = planned(base.clone(), &DockerConfig::default(), all());
        assert_eq!(by_age.build_cache, Some(CachePrune { keep_bytes: None, older_than_hours: Some(72), estimated_bytes: 600 }));
        let config = DockerConfig { build_cache_budget_bytes: 800, ..DockerConfig::default() };
        assert_eq!(
            planned(base.clone(), &config, all()).build_cache,
            Some(CachePrune { keep_bytes: Some(800), older_than_hours: Some(72), estimated_bytes: 200 })
        );
        let roomy = DockerConfig { build_cache_budget_bytes: 5000, ..DockerConfig::default() };
        assert_eq!(planned(base.clone(), &roomy, all()).build_cache, None);
        let actions = by_age.actions(7);
        assert_eq!(actions.len(), 1);
        assert_eq!((actions[0].id, actions[0].selected, actions[0].kind.id()), (7, false, "docker-build-cache-prune"));
    }

    #[test]
    fn nothing_is_planned_when_docker_support_is_off() {
        let config = DockerConfig { enabled: false, keep_versions_per_repository: 0, ..DockerConfig::default() };
        let plan = planned(report(vec![image("a", Some("one:1"), 90, 1)], Vec::new()), &config, all());
        assert!(plan.is_empty());
    }
}
