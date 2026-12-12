//! The declarative rule format shared by the built-in adapters and by user rule files.

use crate::matcher::Condition;
use serde::Deserialize;
use slimmy_core::model::TargetKind;

/// The built-in adapters, in the same format users write.
pub const BUILTIN: &str = include_str!("builtin.toml");

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleFile {
    /// Rule identifiers (`python.pycache`) to switch off, built-in or not.
    #[serde(default)]
    pub disable: Vec<String>,
    #[serde(default)]
    pub adapter: Vec<AdapterDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdapterDef {
    /// Ecosystem identifier. Reusing a built-in identifier extends that ecosystem.
    pub id: String,
    /// Files whose presence makes a directory a project of this ecosystem.
    #[serde(default)]
    pub manifests: Vec<String>,
    /// Conditions that make the project a monorepo root.
    #[serde(default)]
    pub workspace: Vec<String>,
    #[serde(default)]
    pub target: Vec<TargetDef>,
    #[serde(default)]
    pub global: Vec<GlobalDef>,
    #[serde(default)]
    pub tuning: Vec<TuningDef>,
}

/// A setting of the ecosystem's tool, in the user's own configuration file, that keeps space
/// from being used in the first place. Applied only when the user asks, and undone exactly.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TuningDef {
    pub id: String,
    /// [Location template](../../docs/reference/rules.md) of the configuration file.
    pub file: String,
    /// `toml` (a dotted key, tables created as needed) or `yaml` (a top-level key).
    pub format: TuningFormat,
    pub key: String,
    pub value: TuningValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TuningFormat {
    Toml,
    Yaml,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum TuningValue {
    Bool(bool),
    Integer(i64),
    Text(String),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetDef {
    pub id: String,
    /// Path relative to the project directory. A single component may be a `*` pattern.
    pub path: String,
    pub kind: TargetKind,
    /// The target must contain at least one of these (relative patterns). Empty: no condition.
    #[serde(default)]
    pub requires: Vec<String>,
    /// At least one of these conditions must hold in the project directory. Empty: the
    /// adapter's manifests are condition enough.
    #[serde(default)]
    pub when: Vec<String>,
    #[serde(default = "yes")]
    pub regenerable: bool,
    /// Match at any depth below the project, not only next to the manifest.
    #[serde(default)]
    pub recursive: bool,
    /// Directories inside this one that only hold a tool's own cache (`*/incremental`): the
    /// tool rebuilds them without help, so each can be offered for removal on its own while
    /// the rest stays. Relative paths; a component may be `*`.
    #[serde(default)]
    pub caches: Vec<String>,
    /// Directories inside this one, each holding the builds of one thing side by side in
    /// subdirectories named by a hash (`*/build/*`, Cargo's `<profile>/build/<package>`). A
    /// build that a newer one of the same thing replaced, and that nothing used for a while,
    /// can be offered for removal. Relative paths; a component may be `*`.
    #[serde(default)]
    pub variants: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalDef {
    pub id: String,
    /// Location templates, tried in order; every one that exists is reported.
    pub paths: Vec<String>,
    /// The location must contain at least one of these (relative patterns).
    pub markers: Vec<String>,
    #[serde(default = "global_cache")]
    pub kind: TargetKind,
    #[serde(default = "yes")]
    pub regenerable: bool,
    #[serde(default)]
    pub link_source: bool,
    /// The tool's own command that removes from this location only what nothing uses any
    /// more (`["pnpm", "store", "prune"]`): a program name and its arguments, run without a
    /// shell. Offered on request, never automatically.
    #[serde(default)]
    pub prune: Vec<String>,
    /// Directories inside this one that only hold a tool's own cache (`*/incremental`): the
    /// tool rebuilds them without help, so each can be offered for removal on its own while
    /// the rest stays. Relative paths; a component may be `*`.
    #[serde(default)]
    pub caches: Vec<String>,
}

fn yes() -> bool {
    true
}

fn global_cache() -> TargetKind {
    TargetKind::GlobalCache
}

fn check_id(what: &str, id: &str) -> Result<(), String> {
    let ok = !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && !id.starts_with('-');
    if ok { Ok(()) } else { Err(format!("{what} id `{id}` must be made of lowercase letters, digits and dashes")) }
}

fn check_pattern(owner: &str, pattern: &str) -> Result<(), String> {
    let bad = pattern.is_empty()
        || pattern.starts_with(['/', '~'])
        || pattern.contains('\\')
        || pattern.split('/').any(|c| c.is_empty() || c == "." || c == "..");
    if bad { Err(format!("{owner}: `{pattern}` must be a relative path without `.` or `..`")) } else { Ok(()) }
}

fn check_prune(owner: &str, command: &[String]) -> Result<(), String> {
    let Some(program) = command.first() else { return Ok(()) };
    // A bare program name, found on the user's `PATH`: never a path, never a shell line.
    let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if !plain(program) || program.starts_with('.') {
        return Err(format!("{owner}: `prune` must start with a program name, not `{program}`"));
    }
    if command[1..].iter().any(|arg| arg.is_empty() || arg.contains(['\0', '\n'])) {
        return Err(format!("{owner}: `prune` arguments must be plain words"));
    }
    Ok(())
}

fn check_caches(owner: &str, caches: &[String], regenerable: bool) -> Result<(), String> {
    if !caches.is_empty() && !regenerable {
        return Err(format!("{owner}: `caches` only make sense in something its tools can rebuild"));
    }
    for pattern in caches {
        check_pattern(owner, pattern)?;
        let components: Vec<&str> = pattern.split('/').collect();
        // Deep enough for `<triple>/<profile>/incremental`; a bare `*` would be anything at all.
        if components.len() > 3 || components.last().is_some_and(|last| last.contains('*')) {
            return Err(format!("{owner}: cache `{pattern}` must end with a literal name, at most three levels down"));
        }
    }
    Ok(())
}

fn check_variants(owner: &str, variants: &[String], regenerable: bool) -> Result<(), String> {
    if !variants.is_empty() && !regenerable {
        return Err(format!("{owner}: `variants` only make sense in something its tools can rebuild"));
    }
    for pattern in variants {
        check_pattern(owner, pattern)?;
        // `<triple>/<profile>/build/<package>` at most; a bare `*` would be the whole target.
        let components = pattern.split('/').count();
        if !(2..=4).contains(&components) || pattern.split('/').all(|c| c.contains('*')) {
            return Err(format!("{owner}: variants `{pattern}` must be two to four levels down, with at least one literal name"));
        }
    }
    Ok(())
}

impl RuleFile {
    pub fn parse(text: &str) -> Result<RuleFile, String> {
        let file: RuleFile = toml::from_str(text).map_err(|e| e.to_string())?;
        for adapter in &file.adapter {
            adapter.validate()?;
        }
        Ok(file)
    }
}

impl AdapterDef {
    /// Reject rules that would match on a name alone or reach outside what they describe.
    pub fn validate(&self) -> Result<(), String> {
        check_id("adapter", &self.id)?;
        for spec in self.manifests.iter().chain(&self.workspace) {
            Condition::parse(spec).map_err(|e| format!("adapter `{}`: {e}", self.id))?;
        }
        if !self.target.is_empty() && self.manifests.is_empty() {
            return Err(format!("adapter `{}` declares targets but no manifest to prove a project", self.id));
        }
        for target in &self.target {
            let owner = format!("rule `{}.{}`", self.id, target.id);
            check_id("target", &target.id)?;
            check_pattern(&owner, &target.path)?;
            if matches!(target.kind, TargetKind::GlobalCache | TargetKind::Toolchain) {
                return Err(format!("{owner}: kind `{}` is reserved for global locations", target.kind.id()));
            }
            let components: Vec<&str> = target.path.split('/').collect();
            if target.path.contains('*') {
                if components.len() != 1 {
                    return Err(format!("{owner}: a `*` pattern must be a single path component"));
                }
                if target.requires.is_empty() {
                    return Err(format!("{owner}: a `*` pattern needs `requires` markers, a name alone proves nothing"));
                }
            }
            if target.recursive && (components.len() != 1 || target.path.contains('*') || target.requires.is_empty()) {
                return Err(format!("{owner}: a recursive rule needs one literal directory name and `requires` markers"));
            }
            for pattern in &target.requires {
                check_pattern(&owner, pattern)?;
            }
            for spec in &target.when {
                Condition::parse(spec).map_err(|e| format!("{owner}: {e}"))?;
            }
            check_caches(&owner, &target.caches, target.regenerable)?;
            check_variants(&owner, &target.variants, target.regenerable)?;
        }
        for tuning in &self.tuning {
            let owner = format!("tuning `{}.{}`", self.id, tuning.id);
            check_id("tuning", &tuning.id)?;
            if !tuning.file.starts_with(['~', '/', '{', '$']) {
                return Err(format!("{owner}: `{}` must be absolute, or start with `~`, a `{{directory}}` or a `${{VARIABLE}}`", tuning.file));
            }
            let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
            let parts: Vec<&str> = tuning.key.split('.').collect();
            if !parts.iter().all(|p| word(p)) || (tuning.format == TuningFormat::Yaml && parts.len() != 1) {
                return Err(format!("{owner}: key `{}` must be plain words joined by dots (one word in YAML)", tuning.key));
            }
            if let TuningValue::Text(text) = &tuning.value
                && !text.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            {
                return Err(format!("{owner}: value `{text}` must be a plain word"));
            }
        }
        for global in &self.global {
            let owner = format!("rule `{}.{}`", self.id, global.id);
            check_id("global", &global.id)?;
            if global.paths.is_empty() {
                return Err(format!("{owner}: no location given"));
            }
            if global.markers.is_empty() {
                return Err(format!("{owner}: `markers` is required, a location alone proves nothing"));
            }
            for template in &global.paths {
                if !template.starts_with(['~', '/', '{', '$']) {
                    return Err(format!("{owner}: `{template}` must be absolute, or start with `~`, a `{{directory}}` or a `${{VARIABLE}}`"));
                }
            }
            for pattern in &global.markers {
                check_pattern(&owner, pattern)?;
            }
            check_caches(&owner, &global.caches, global.regenerable)?;
            check_prune(&owner, &global.prune)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn the_builtin_rules_are_valid() {
        let file = RuleFile::parse(BUILTIN).unwrap();
        let ids: Vec<&str> = file.adapter.iter().map(|a| a.id.as_str()).collect();
        for ecosystem in slimmy_core::model::Ecosystem::BUILTIN {
            assert!(ids.contains(&ecosystem.id()), "no built-in adapter for {}", ecosystem.id());
        }
        // Rule identifiers are part of the public interface (history, configuration): unique.
        let mut rules: Vec<String> = file
            .adapter
            .iter()
            .flat_map(|a| a.target.iter().map(|t| &t.id).chain(a.global.iter().map(|g| &g.id)).map(move |id| format!("{}.{id}", a.id)))
            .collect();
        let total = rules.len();
        rules.sort();
        rules.dedup();
        assert_eq!(rules.len(), total, "duplicate rule identifier");
    }

    fn rejected(text: &str) -> String {
        RuleFile::parse(text).unwrap_err()
    }

    #[test]
    fn rules_that_match_on_a_name_alone_are_rejected() {
        assert!(rejected("[[adapter]]\nid='x'\n[[adapter.target]]\nid='out'\npath='out'\nkind='build-artifacts'\n").contains("no manifest"));
        assert!(
            rejected("[[adapter]]\nid='x'\nmanifests=['X']\n[[adapter.target]]\nid='any'\npath='*'\nkind='build-artifacts'\n").contains("requires")
        );
        assert!(rejected("[[adapter]]\nid='x'\n[[adapter.global]]\nid='c'\npaths=['~/.x']\nmarkers=[]\n").contains("markers"));
        assert!(
            rejected("[[adapter]]\nid='x'\nmanifests=['X']\n[[adapter.target]]\nid='r'\npath='cache'\nkind='project-cache'\nrecursive=true\n")
                .contains("recursive")
        );
    }

    #[test]
    fn rules_cannot_reach_outside_what_they_describe() {
        let target =
            |path: &str| format!("[[adapter]]\nid='x'\nmanifests=['X']\n[[adapter.target]]\nid='t'\npath='{path}'\nkind='build-artifacts'\n");
        assert!(RuleFile::parse(&target("out")).is_ok());
        assert!(RuleFile::parse(&target("vendor/bundle")).is_ok());
        for bad in ["../out", "/out", "~/out", "a//b", "./out", "a/*/b"] {
            assert!(RuleFile::parse(&target(bad)).is_err(), "{bad}");
        }
        assert!(rejected("[[adapter]]\nid='x'\n[[adapter.global]]\nid='c'\npaths=['cache/x']\nmarkers=['a']\n").contains("absolute"));
        assert!(rejected("[[adapter]]\nid='x'\nmanifests=['X']\n[[adapter.target]]\nid='t'\npath='out'\nkind='global-cache'\n").contains("reserved"));
        assert!(rejected("[[adapter]]\nid='Bad Id'\n").contains("lowercase"));
        assert!(rejected("[[adapter]]\nid='x'\nsurprise=1\n").contains("surprise"));
    }

    #[test]
    fn caches_are_named_directories_a_few_levels_down_in_something_rebuildable() {
        let rule = |caches: &str, regenerable: bool| {
            format!(
                "[[adapter]]\nid='x'\nmanifests=['X']\n[[adapter.target]]\nid='t'\npath='out'\nkind='build-artifacts'\nregenerable={regenerable}\ncaches=[{caches}]\n"
            )
        };
        assert!(RuleFile::parse(&rule("'cache', '*/incremental', '*/*/incremental'", true)).is_ok());
        for bad in ["'*'", "'a/*'", "'a/b/c/d'", "'../up'", "'/abs'", "''"] {
            assert!(RuleFile::parse(&rule(bad, true)).is_err(), "{bad}");
        }
        assert!(rejected(&rule("'cache'", false)).contains("rebuild"));

        let prune = |command: &str| format!("[[adapter]]\nid='x'\n[[adapter.global]]\nid='c'\npaths=['~/c']\nmarkers=['m']\nprune=[{command}]\n");
        assert!(RuleFile::parse(&prune("'pnpm', 'store', 'prune'")).is_ok());
        for bad in ["'/usr/bin/rm', '-rf'", "'./tool'", "'sh -c'", "'a\\\\b'", "''"] {
            assert!(RuleFile::parse(&prune(bad)).is_err(), "{bad}");
        }

        let patterns = vec!["*/incremental".to_string(), ".cache".to_string()];
        assert!(crate::is_cache(&patterns, Path::new("debug/incremental")));
        assert!(crate::is_cache(&patterns, Path::new(".cache")));
        assert!(!crate::is_cache(&patterns, Path::new("incremental")));
        assert!(!crate::is_cache(&patterns, Path::new("a/b/incremental")));
        assert!(!crate::is_cache(&patterns, Path::new("pkg/.cache")));
        assert!(!crate::is_cache(&[], Path::new(".cache")));
    }

    #[test]
    fn variants_are_a_few_levels_down_with_a_name_in_something_rebuildable() {
        let rule = |variants: &str, regenerable: bool| {
            format!(
                "[[adapter]]\nid='x'\nmanifests=['X']\n[[adapter.target]]\nid='t'\npath='out'\nkind='build-artifacts'\nregenerable={regenerable}\nvariants=[{variants}]\n"
            )
        };
        assert!(RuleFile::parse(&rule("'*/build/*', '*/*/build/*'", true)).is_ok());
        for bad in ["'*'", "'*/*'", "'build'", "'a/b/c/d/e'", "'../up'", "''"] {
            assert!(RuleFile::parse(&rule(bad, true)).is_err(), "{bad}");
        }
        assert!(rejected(&rule("'*/build/*'", false)).contains("rebuild"));
        assert_eq!(crate::Registry::builtin().variants("rust.target"), ["*/build/*", "*/*/build/*"]);
    }
}
