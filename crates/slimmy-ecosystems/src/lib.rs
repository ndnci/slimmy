//! Ecosystem adapters: recognizing projects, their dependencies, build artifacts and caches.
//!
//! Adapters are declarative. The built-in ones live in `builtin.toml` and users add their own
//! in the same format. A directory is never classified by its name alone: every match rests on
//! a manifest, a marker file, or the tool's own configuration, and says which one.

pub mod env;
pub mod matcher;
pub mod rules;
pub mod vcs;

pub use env::{Env, Os};
pub use matcher::{EntryKind, Listing};

use matcher::Condition;
use rules::{AdapterDef, GlobalDef, RuleFile, TargetDef};
pub use rules::{TuningDef, TuningFormat, TuningValue};
use slimmy_core::model::{Ecosystem, TargetKind};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// A directory an adapter recognized, with the evidence for it. Sizes, activity and estimates
/// are the scanner's business.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub path: PathBuf,
    pub ecosystem: Ecosystem,
    pub kind: TargetKind,
    /// `<adapter>.<rule>`, e.g. `rust.target`.
    pub rule: String,
    /// The file or directory that proves what this is.
    pub evidence: Option<PathBuf>,
    pub regenerable: bool,
    pub link_source: bool,
}

/// What the adapters make of one directory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirFindings {
    /// Ecosystems with a manifest here, in adapter order.
    pub ecosystems: Vec<Ecosystem>,
    pub manifests: Vec<PathBuf>,
    /// A workspace or monorepo root is declared here.
    pub workspace: bool,
    pub targets: Vec<Candidate>,
}

impl DirFindings {
    pub fn is_project(&self) -> bool {
        !self.ecosystems.is_empty()
    }
}

/// A rule file that could not be used, and why. Other files keep working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleWarning {
    pub file: PathBuf,
    pub message: String,
}

/// Summary of a rule for listings (`slimmy config rules`, documentation).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RuleInfo {
    pub rule: String,
    pub ecosystem: String,
    pub kind: TargetKind,
    /// Relative path for project rules, location templates for global ones.
    pub locations: Vec<String>,
    pub global: bool,
    pub regenerable: bool,
    pub builtin: bool,
    pub enabled: bool,
}

struct Adapter {
    ecosystem: Ecosystem,
    manifests: Vec<Condition>,
    workspace: Vec<Condition>,
    targets: Vec<TargetRule>,
    globals: Vec<GlobalDef>,
    tunings: Vec<TuningDef>,
    builtin: bool,
}

struct TargetRule {
    def: TargetDef,
    when: Vec<Condition>,
}

pub struct Registry {
    adapters: Vec<Adapter>,
    disabled: BTreeSet<String>,
}

fn conditions(specs: &[String]) -> Vec<Condition> {
    // Validation already parsed these once; anything unparsable was rejected there.
    specs.iter().filter_map(|s| Condition::parse(s).ok()).collect()
}

impl Adapter {
    fn new(def: AdapterDef, builtin: bool) -> Adapter {
        Adapter {
            ecosystem: Ecosystem::from_id(&def.id),
            manifests: conditions(&def.manifests),
            workspace: conditions(&def.workspace),
            targets: def.target.into_iter().map(|def| TargetRule { when: conditions(&def.when), def }).collect(),
            globals: def.global,
            tunings: def.tuning,
            builtin,
        }
    }

    fn rule_id(&self, id: &str) -> String {
        format!("{}.{id}", self.ecosystem.id())
    }
}

impl Default for Registry {
    fn default() -> Self {
        Registry::builtin()
    }
}

impl Registry {
    /// The built-in adapters only.
    pub fn builtin() -> Registry {
        // The embedded file is checked by this crate's tests; a broken build cannot ship.
        let file = RuleFile::parse(rules::BUILTIN).unwrap_or_default();
        Registry { adapters: file.adapter.into_iter().map(|def| Adapter::new(def, true)).collect(), disabled: BTreeSet::new() }
    }

    /// Built-in adapters plus every `*.toml` rule file of `dir`, in file name order. User
    /// adapters are consulted first, so they can claim a directory before a built-in rule.
    /// A file that does not parse or validate is reported and skipped as a whole.
    pub fn with_user_rules(dir: &Path) -> (Registry, Vec<RuleWarning>) {
        let mut registry = Registry::builtin();
        let mut warnings = Vec::new();
        let mut files: Vec<PathBuf> = match std::fs::read_dir(dir) {
            Ok(entries) => {
                entries.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml") && p.is_file()).collect()
            }
            Err(_) => Vec::new(),
        };
        files.sort();
        let mut user = Vec::new();
        for file in files {
            let parsed = env::read_small(&file).ok_or_else(|| "the file cannot be read".to_string()).and_then(|text| RuleFile::parse(&text));
            match parsed {
                Ok(rules) => {
                    registry.disabled.extend(rules.disable);
                    user.extend(rules.adapter.into_iter().map(|def| Adapter::new(def, false)));
                }
                Err(message) => warnings.push(RuleWarning { file, message }),
            }
        }
        user.append(&mut registry.adapters);
        registry.adapters = user;
        (registry, warnings)
    }

    /// Add rules from text (tests, embedding).
    pub fn add_rules(&mut self, text: &str) -> Result<(), String> {
        let rules = RuleFile::parse(text)?;
        self.disabled.extend(rules.disable);
        let mut user: Vec<Adapter> = rules.adapter.into_iter().map(|def| Adapter::new(def, false)).collect();
        user.append(&mut self.adapters);
        self.adapters = user;
        Ok(())
    }

    fn enabled(&self, rule: &str) -> bool {
        !self.disabled.contains(rule)
    }

    /// Every tool setting the adapters offer, as `(<adapter>.<id>, ecosystem, definition)`.
    pub fn tunings(&self) -> Vec<(String, Ecosystem, &TuningDef)> {
        let mut out: Vec<(String, Ecosystem, &TuningDef)> = Vec::new();
        for adapter in &self.adapters {
            for tuning in &adapter.tunings {
                let id = adapter.rule_id(&tuning.id);
                if self.enabled(&id) && !out.iter().any(|(known, _, _)| known == &id) {
                    out.push((id, adapter.ecosystem.clone(), tuning));
                }
            }
        }
        out
    }

    /// The command a global rule (`javascript.pnpm-store`) declares to prune its location with
    /// the tool itself, if any.
    pub fn prune(&self, rule: &str) -> Option<&[String]> {
        self.adapters
            .iter()
            .find_map(|adapter| adapter.globals.iter().find(|g| adapter.rule_id(&g.id) == rule))
            .map(|global| global.prune.as_slice())
            .filter(|command| !command.is_empty())
    }

    /// The tool caches a rule (`rust.target`) declares inside what it matches; empty when none.
    pub fn caches(&self, rule: &str) -> &[String] {
        for adapter in &self.adapters {
            if let Some(target) = adapter.targets.iter().find(|t| adapter.rule_id(&t.def.id) == rule) {
                return &target.def.caches;
            }
            if let Some(global) = adapter.globals.iter().find(|g| adapter.rule_id(&g.id) == rule) {
                return &global.caches;
            }
        }
        &[]
    }

    /// The variant directories a target rule (`rust.target`) declares; empty when none.
    pub fn variants(&self, rule: &str) -> &[String] {
        self.adapters
            .iter()
            .find_map(|adapter| adapter.targets.iter().find(|t| adapter.rule_id(&t.def.id) == rule))
            .map(|target| target.def.variants.as_slice())
            .unwrap_or(&[])
    }

    /// Inspect one directory: is it a project, and which of its children are proven targets.
    pub fn inspect(&self, dir: &Path, listing: &Listing) -> DirFindings {
        let mut findings = DirFindings::default();
        let mut claimed: BTreeSet<PathBuf> = BTreeSet::new();
        for adapter in &self.adapters {
            let Some(manifest) = matcher::any_holds(&adapter.manifests, dir, listing) else { continue };
            if !findings.ecosystems.contains(&adapter.ecosystem) {
                findings.ecosystems.push(adapter.ecosystem.clone());
            }
            if !findings.manifests.contains(&manifest) {
                findings.manifests.push(manifest.clone());
            }
            findings.workspace |= matcher::any_holds(&adapter.workspace, dir, listing).is_some();
            for rule in adapter.targets.iter().filter(|r| !r.def.recursive) {
                let id = adapter.rule_id(&rule.def.id);
                if !self.enabled(&id) {
                    continue;
                }
                let proof = if rule.when.is_empty() { Some(manifest.clone()) } else { matcher::any_holds(&rule.when, dir, listing) };
                let Some(proof) = proof else { continue };
                for path in resolve_target_paths(dir, listing, &rule.def.path) {
                    if claimed.contains(&path) {
                        continue;
                    }
                    let Some(evidence) = marker_in(&path, &rule.def.requires, proof.clone()) else { continue };
                    claimed.insert(path.clone());
                    findings.targets.push(candidate(adapter, &id, path, rule.def.kind, evidence, rule.def.regenerable, false));
                }
            }
            for extra in self.configured_targets(adapter, dir, listing) {
                if claimed.insert(extra.path.clone()) {
                    findings.targets.push(extra);
                }
            }
        }
        findings
    }

    /// Targets whose location the project's own configuration moved somewhere else.
    fn configured_targets(&self, adapter: &Adapter, dir: &Path, listing: &Listing) -> Vec<Candidate> {
        let mut out = Vec::new();
        match adapter.ecosystem {
            Ecosystem::Rust if adapter.builtin && self.enabled("rust.target") => {
                // `[build] target-dir` in the project's `.cargo/config.toml`.
                if listing.get(".cargo") == Some(EntryKind::Dir) {
                    let config = dir.join(".cargo");
                    if let Some(path) = env::cargo_target_dir(&config).filter(|p| is_real_dir(p)) {
                        let markers = ["CACHEDIR.TAG".to_string(), ".rustc_info.json".to_string()];
                        if let Some(evidence) = markers.iter().find_map(|m| matcher::find(&path, m)) {
                            out.push(candidate(adapter, "rust.target", path, TargetKind::BuildArtifacts, evidence, true, false));
                        }
                    }
                }
            }
            Ecosystem::Php if adapter.builtin && self.enabled("php.vendor") => {
                // `config.vendor-dir` in composer.json.
                let configured = env::read_small(&dir.join("composer.json"))
                    .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
                    .and_then(|json| json.get("config")?.get("vendor-dir")?.as_str().map(str::to_string));
                if let Some(relative) = configured.filter(|r| !Path::new(r).is_absolute()) {
                    let path = slimmy_core::paths::normalize(&dir.join(relative));
                    // Stay inside the project: a vendor directory elsewhere is not ours to claim.
                    if path.starts_with(dir)
                        && path != dir
                        && is_real_dir(&path)
                        && let Some(evidence) = matcher::find(&path, "autoload.php")
                    {
                        out.push(candidate(adapter, "php.vendor", path, TargetKind::Dependencies, evidence, true, false));
                    }
                }
            }
            _ => {}
        }
        out
    }

    /// For a directory found at any depth inside a project of the given ecosystems: is it the
    /// target of a recursive rule (`__pycache__`)?
    pub fn recursive_match(&self, ecosystems: &[Ecosystem], dir: &Path, name: &str) -> Option<Candidate> {
        for adapter in self.adapters.iter().filter(|a| ecosystems.contains(&a.ecosystem)) {
            for rule in adapter.targets.iter().filter(|r| r.def.recursive && r.def.path == name) {
                let id = adapter.rule_id(&rule.def.id);
                if !self.enabled(&id) {
                    continue;
                }
                if let Some(evidence) = rule.def.requires.iter().find_map(|m| matcher::find(dir, m)) {
                    return Some(candidate(adapter, &id, dir.to_path_buf(), rule.def.kind, evidence, rule.def.regenerable, false));
                }
            }
        }
        None
    }

    /// True when some enabled recursive rule could match inside a project of these ecosystems;
    /// lets the scanner skip the per-directory check entirely otherwise.
    pub fn has_recursive_rules(&self, ecosystems: &[Ecosystem]) -> bool {
        self.adapters
            .iter()
            .filter(|a| ecosystems.contains(&a.ecosystem))
            .any(|a| a.targets.iter().any(|r| r.def.recursive && self.enabled(&a.rule_id(&r.def.id))))
    }

    /// Caches, shared build directories and toolchains outside projects, located through the
    /// tools' documented defaults, environment variables and configuration files.
    pub fn global(&self, env: &Env) -> Vec<Candidate> {
        let mut out: Vec<Candidate> = Vec::new();
        for adapter in &self.adapters {
            for global in &adapter.globals {
                let id = adapter.rule_id(&global.id);
                if !self.enabled(&id) {
                    continue;
                }
                for template in &global.paths {
                    let Some(path) = env.expand(template) else { continue };
                    // A location may legitimately be a link to another disk: resolve it once,
                    // then work on the real directory.
                    let Ok(path) = slimmy_core::paths::canonical(&path) else { continue };
                    if !is_real_dir(&path) || is_too_broad(&path, env) || out.iter().any(|c| c.path == path) {
                        continue;
                    }
                    let Some(evidence) = global.markers.iter().find_map(|m| matcher::find(&path, m)) else { continue };
                    out.push(candidate(adapter, &id, path, global.kind, evidence, global.regenerable, global.link_source));
                }
            }
        }
        out
    }

    /// Every rule known to this registry.
    pub fn rules(&self) -> Vec<RuleInfo> {
        let mut out = Vec::new();
        for adapter in &self.adapters {
            let ecosystem = adapter.ecosystem.id().to_string();
            for rule in &adapter.targets {
                let id = adapter.rule_id(&rule.def.id);
                out.push(RuleInfo {
                    enabled: self.enabled(&id),
                    rule: id,
                    ecosystem: ecosystem.clone(),
                    kind: rule.def.kind,
                    locations: vec![rule.def.path.clone()],
                    global: false,
                    regenerable: rule.def.regenerable,
                    builtin: adapter.builtin,
                });
            }
            for global in &adapter.globals {
                let id = adapter.rule_id(&global.id);
                out.push(RuleInfo {
                    enabled: self.enabled(&id),
                    rule: id,
                    ecosystem: ecosystem.clone(),
                    kind: global.kind,
                    locations: global.paths.clone(),
                    global: true,
                    regenerable: global.regenerable,
                    builtin: adapter.builtin,
                });
            }
        }
        out
    }

    /// Ecosystems that have at least one adapter.
    pub fn ecosystems(&self) -> Vec<Ecosystem> {
        let mut out: Vec<Ecosystem> = Vec::new();
        for adapter in &self.adapters {
            if !out.contains(&adapter.ecosystem) {
                out.push(adapter.ecosystem.clone());
            }
        }
        out
    }
}

/// Is `relative`, a path below a target, one of the cache directories `patterns` describe?
/// Each pattern component is a literal name or `*`, which matches any name.
pub fn is_cache(patterns: &[String], relative: &Path) -> bool {
    let components: Vec<&std::ffi::OsStr> = relative.iter().collect();
    patterns.iter().any(|pattern| {
        let parts: Vec<&str> = pattern.split('/').collect();
        parts.len() == components.len() && parts.iter().zip(&components).all(|(part, name)| *part == "*" || std::ffi::OsStr::new(part) == *name)
    })
}

fn candidate(adapter: &Adapter, rule: &str, path: PathBuf, kind: TargetKind, evidence: PathBuf, regenerable: bool, link_source: bool) -> Candidate {
    Candidate { path, ecosystem: adapter.ecosystem.clone(), kind, rule: rule.to_string(), evidence: Some(evidence), regenerable, link_source }
}

fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).map(|md| md.is_dir()).unwrap_or(false)
}

/// A "cache" that is the home directory, one of its ancestors, or a filesystem root is a
/// misconfiguration (or a hostile rule), never something to optimize as a unit.
fn is_too_broad(path: &Path, env: &Env) -> bool {
    path.parent().is_none() || env.home.starts_with(path)
}

/// Directories a target path designates below `dir`: real directories only, never links.
fn resolve_target_paths(dir: &Path, listing: &Listing, pattern: &str) -> Vec<PathBuf> {
    if pattern.contains('/') {
        let path = dir.join(pattern);
        // Every component must be a real directory, so the target cannot escape through a link.
        let mut current = dir.to_path_buf();
        for component in pattern.split('/') {
            current.push(component);
            if !is_real_dir(&current) {
                return Vec::new();
            }
        }
        return vec![path];
    }
    listing.matching(pattern).filter(|(_, kind)| *kind == EntryKind::Dir).map(|(name, _)| dir.join(name)).collect()
}

/// The marker proving a target, or `fallback` (the manifest) when the rule asks for none.
fn marker_in(target: &Path, requires: &[String], fallback: PathBuf) -> Option<PathBuf> {
    if requires.is_empty() {
        return Some(fallback);
    }
    requires.iter().find_map(|m| matcher::find(target, m))
}
