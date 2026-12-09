//! Workload definitions and their preparation. A workload is a real project at a pinned
//! version, the directory of it that Slimmy would manage, and the commands to measure.

use crate::measure;
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The definitions shipped with this build (`benchmarks/workloads.toml`).
pub const BUILTIN: &str = include_str!("../../../benchmarks/workloads.toml");

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkloadFile {
    #[serde(default)]
    pub workload: Vec<Workload>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workload {
    pub name: String,
    pub title: String,
    pub ecosystem: String,
    /// Programs that must be in `PATH`; the workload is skipped, and reported as such, otherwise.
    #[serde(default)]
    pub requires: Vec<String>,
    /// A Git repository and the tag or branch to check out.
    pub git: Option<String>,
    pub rev: Option<String>,
    /// Files written into the project directory (relative path to content).
    #[serde(default)]
    pub files: BTreeMap<String, String>,
    /// Commands run once, after the checkout, on the original filesystem.
    #[serde(default)]
    pub prepare: Vec<String>,
    /// The directory, relative to the project, that is placed on the backend under test.
    pub managed: String,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Name under which the managed directory is used as a storage corpus, if it is one.
    pub corpus: Option<String>,
    /// A directory (relative to the project) used as corpus instead of the managed one.
    pub corpus_dir: Option<String>,
    #[serde(default)]
    pub step: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub name: String,
    /// Empty the managed directory first.
    #[serde(default)]
    pub clean: bool,
    /// A source file whose modification time is bumped first.
    pub touch: Option<String>,
    pub run: String,
}

pub fn parse(text: &str) -> Result<Vec<Workload>> {
    let file: WorkloadFile = toml::from_str(text).map_err(|e| Error::Config(format!("workloads: {e}")))?;
    let mut seen = std::collections::BTreeSet::new();
    for workload in &file.workload {
        let safe = |path: &str| {
            !path.is_empty() && Path::new(path).is_relative() && !Path::new(path).components().any(|c| matches!(c, std::path::Component::ParentDir))
        };
        if workload.name.is_empty() || !workload.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(Error::Config(format!("workload name {:?} must be alphanumeric with dashes", workload.name)));
        }
        if !seen.insert(&workload.name) {
            return Err(Error::Config(format!("workload {} is defined twice", workload.name)));
        }
        if !safe(&workload.managed) || workload.files.keys().any(|f| !safe(f)) || workload.corpus_dir.as_deref().is_some_and(|d| !safe(d)) {
            return Err(Error::Config(format!("workload {}: paths must be relative and stay inside the project", workload.name)));
        }
        if workload.git.is_some() != workload.rev.is_some() {
            return Err(Error::Config(format!("workload {}: git and rev go together", workload.name)));
        }
    }
    Ok(file.workload)
}

impl Workload {
    pub fn dir(&self, fixtures: &Path) -> PathBuf {
        fixtures.join(&self.name)
    }

    pub fn managed_dir(&self, fixtures: &Path) -> PathBuf {
        self.dir(fixtures).join(&self.managed)
    }

    pub fn corpus_path(&self, fixtures: &Path) -> PathBuf {
        self.dir(fixtures).join(self.corpus_dir.as_deref().unwrap_or(&self.managed))
    }

    /// The first required program that is not installed.
    pub fn missing_tool(&self) -> Option<&str> {
        self.requires.iter().map(String::as_str).find(|tool| slimmy_platform::which(tool).is_none())
    }

    pub fn environment(&self) -> Vec<(String, String)> {
        self.env.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    fn marker(&self, fixtures: &Path) -> PathBuf {
        self.dir(fixtures).join(".slimmy-bench-ready")
    }

    fn definition(&self) -> String {
        format!("{:?}{:?}{:?}{:?}", self.git, self.rev, self.files, self.prepare)
    }

    pub fn is_ready(&self, fixtures: &Path) -> bool {
        std::fs::read_to_string(self.marker(fixtures)).is_ok_and(|text| text == self.definition())
    }

    /// Check out the project and run its preparation. Idempotent.
    pub fn prepare(&self, fixtures: &Path, log: &Path) -> Result<()> {
        if self.is_ready(fixtures) {
            return Ok(());
        }
        let dir = self.dir(fixtures);
        let io = |path: &Path, e| Error::io(path.display().to_string(), e);
        std::fs::create_dir_all(fixtures).map_err(|e| io(fixtures, e))?;
        let run = |line: &str, cwd: &Path| -> Result<()> {
            let cost = measure::shell(line, cwd, &self.environment(), log).map_err(|e| Error::io(line.to_string(), e))?;
            if cost.success { Ok(()) } else { Err(Error::Invalid(format!("`{line}` failed for {}; see {}", self.name, log.display()))) }
        };
        if let (Some(git), Some(rev)) = (&self.git, &self.rev) {
            if !dir.join(".git").exists() {
                run(&format!("git clone --quiet --depth 1 --branch '{rev}' '{git}' '{}'", self.name), fixtures)?;
            }
        } else {
            std::fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
        }
        for (name, content) in &self.files {
            let path = dir.join(name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
            }
            std::fs::write(&path, content).map_err(|e| io(&path, e))?;
        }
        for line in &self.prepare {
            run(line, &dir)?;
        }
        std::fs::write(self.marker(fixtures), self.definition()).map_err(|e| io(&dir, e))
    }
}

/// Remove everything inside `dir`, keeping the directory itself (it may be a mount point).
pub fn empty_dir(dir: &Path) -> Result<()> {
    let io = |path: &Path, e| Error::io(path.display().to_string(), e);
    for entry in std::fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let entry = entry.map_err(|e| io(dir, e))?;
        let path = entry.path();
        if entry.file_type().map_err(|e| io(&path, e))?.is_dir() {
            std::fs::remove_dir_all(&path).map_err(|e| io(&path, e))?;
        } else {
            std::fs::remove_file(&path).map_err(|e| io(&path, e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_definitions_are_valid() {
        let workloads = parse(BUILTIN).expect("builtin workloads");
        assert!(workloads.len() >= 6);
        for ecosystem in ["rust", "javascript", "python", "cpp", "php", "go", "jvm"] {
            assert!(workloads.iter().any(|w| w.ecosystem == ecosystem), "no {ecosystem} workload");
        }
        assert!(workloads.iter().all(|w| !w.step.is_empty() && w.step.iter().all(|s| !s.run.is_empty())));
    }

    #[test]
    fn unsafe_or_inconsistent_definitions_are_rejected() {
        let base = "[[workload]]\nname = \"x\"\ntitle = \"X\"\necosystem = \"rust\"\n";
        assert!(parse(&format!("{base}managed = \"target\"\n")).is_ok());
        assert!(parse(&format!("{base}managed = \"../target\"\n")).is_err());
        assert!(parse(&format!("{base}managed = \"/tmp/target\"\n")).is_err());
        assert!(parse(&format!("{base}managed = \"target\"\ngit = \"https://example.org/x\"\n")).is_err());
        assert!(parse(&format!("{base}managed = \"target\"\nsurprise = 1\n")).is_err());
        assert!(parse(&format!("{base}managed = \"t\"\n{base}managed = \"t\"\n")).is_err());
    }

    #[test]
    fn a_local_workload_is_prepared_once() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let text = "[[workload]]\nname = \"demo\"\ntitle = \"Demo\"\necosystem = \"cpp\"\nmanaged = \"out\"\nprepare = [\"echo ran >> count\"]\n[workload.files]\n\"src/a.c\" = \"int main(void) { return 0; }\"\n";
        let workload = parse(text).expect("parse").remove(0);
        let log = tmp.path().join("log");
        assert!(!workload.is_ready(tmp.path()));
        workload.prepare(tmp.path(), &log).expect("prepare");
        workload.prepare(tmp.path(), &log).expect("prepare again");
        assert_eq!(std::fs::read_to_string(workload.dir(tmp.path()).join("count")).expect("count"), "ran\n");
        assert!(workload.dir(tmp.path()).join("src/a.c").exists());
        std::fs::create_dir_all(workload.managed_dir(tmp.path()).join("deep/er")).expect("mkdir");
        std::fs::write(workload.managed_dir(tmp.path()).join("deep/file"), "x").expect("write");
        empty_dir(&workload.managed_dir(tmp.path())).expect("empty");
        assert_eq!(std::fs::read_dir(workload.managed_dir(tmp.path())).expect("read").count(), 0);
    }
}
