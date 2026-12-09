//! Turning on BuildKit's own garbage collection in Docker's `daemon.json`: the one durable
//! answer to a build cache that grows without bound. The file is merged, never rewritten:
//! every key Slimmy does not set is kept, a backup is written first, and Docker is not
//! restarted (the user decides when).

use serde_json::{Map, Value, json};
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Where the daemon reads its configuration.
pub fn default_path(rootless: bool, home: &Path) -> PathBuf {
    if rootless { home.join(".config/docker/daemon.json") } else { PathBuf::from("/etc/docker/daemon.json") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    /// The file as it is (`None`: it does not exist).
    pub before: Option<String>,
    pub after: String,
    pub changed: bool,
}

/// The key that caps the cache. Up to Docker 27 the collector prunes down to
/// `defaultKeepStorage`; BuildKit 0.17 (Docker 28) split that into a floor
/// (`defaultReservedSpace`, which the old name now aliases) and a ceiling
/// (`defaultMaxUsedSpace`). A budget is the ceiling.
fn budget_key(engine_version: &str) -> &'static str {
    let major: u32 = engine_version.split('.').next().and_then(|m| m.parse().ok()).unwrap_or(0);
    if major >= 28 { "defaultMaxUsedSpace" } else { "defaultKeepStorage" }
}

/// `daemon.json` with `builder.gc` enabled and the budget set. Fails, leaving everything
/// alone, when the current file is not a JSON object.
pub fn propose(current: Option<&str>, budget_bytes: u64, engine_version: &str) -> Result<Proposal> {
    if budget_bytes < 1_000_000 {
        return Err(Error::Invalid("a build cache budget below 1 MB would disable caching".into()));
    }
    let mut root: Map<String, Value> = match current.map(str::trim) {
        None | Some("") => Map::new(),
        Some(text) => match serde_json::from_str(text) {
            Ok(Value::Object(map)) => map,
            Ok(_) => return Err(Error::Config("daemon.json is not a JSON object; it is left untouched".into())),
            Err(e) => return Err(Error::Config(format!("daemon.json does not parse ({e}); it is left untouched"))),
        },
    };
    let original = root.clone();
    let builder = root.entry("builder").or_insert_with(|| json!({}));
    let Some(builder) = builder.as_object_mut() else {
        return Err(Error::Config("daemon.json: \"builder\" is not an object; it is left untouched".into()));
    };
    let gc = builder.entry("gc").or_insert_with(|| json!({}));
    let Some(gc) = gc.as_object_mut() else { return Err(Error::Config("daemon.json: \"builder.gc\" is not an object; it is left untouched".into())) };
    gc.insert("enabled".into(), Value::Bool(true));
    let key = budget_key(engine_version);
    gc.insert(key.into(), Value::String(format!("{}MB", budget_bytes / 1_000_000)));
    let changed = root != original;
    let after = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| Error::Config(e.to_string()))? + "\n";
    Ok(Proposal { before: current.map(str::to_string), after, changed })
}

/// Ask `dockerd` itself whether it accepts `text`. This catches a file the daemon would
/// refuse to start with; it does not check the names of nested keys. `None` when `dockerd` is not installed
/// here (Docker Desktop, remote engines): the proposal is then unchecked, and says so.
pub fn validate(text: &str) -> Option<Result<()>> {
    let dockerd = slimmy_platform::which("dockerd")?;
    let dir = tempfile::tempdir().ok()?;
    let file = dir.path().join("daemon.json");
    std::fs::write(&file, text).ok()?;
    let output = Command::new(dockerd).arg("--validate").arg("--config-file").arg(&file).stdin(Stdio::null()).output().ok()?;
    Some(if output.status.success() {
        Ok(())
    } else {
        Err(Error::Config(format!("dockerd rejects the new daemon.json: {}", String::from_utf8_lossy(&output.stderr).trim())))
    })
}

/// Write the proposal: backup first, then an atomic replacement. Returns the backup's path
/// (`None` when there was no file). Docker is not restarted or reloaded.
pub fn apply(path: &Path, proposal: &Proposal, now: i64) -> Result<Option<PathBuf>> {
    let on_disk = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e).at(path),
    };
    if on_disk != proposal.before {
        return Err(Error::Busy(format!("{} changed since it was read; nothing was written", path.display())));
    }
    if !proposal.changed {
        return Ok(None);
    }
    let parent = path.parent().ok_or_else(|| Error::Invalid(format!("{} has no parent directory", path.display())))?;
    std::fs::create_dir_all(parent).at(parent)?;
    let backup = match &on_disk {
        Some(text) => {
            let backup = path.with_extension(format!("json.slimmy-backup-{now}"));
            std::fs::write(&backup, text).at(&backup)?;
            Some(backup)
        }
        None => None,
    };
    let staging = path.with_extension("json.slimmy-new");
    let written = (|| -> std::io::Result<()> {
        use std::io::Write;
        let mut file = std::fs::File::create(&staging)?;
        file.write_all(proposal.after.as_bytes())?;
        file.sync_all()?;
        if let Ok(metadata) = std::fs::metadata(path) {
            std::fs::set_permissions(&staging, metadata.permissions())?;
        }
        std::fs::rename(&staging, path)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&staging);
        return Err(e).at(path);
    }
    Ok(backup)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn the_merge_keeps_every_other_key_and_existing_gc_rules() {
        let current = r#"{
  "log-driver": "local",
  "data-root": "/mnt/docker",
  "builder": { "gc": { "enabled": false, "defaultKeepStorage": "5GB", "policy": [{ "keepStorage": "1GB", "all": true }] }, "entitlements": { "network-host": true } }
}"#;
        let proposal = propose(Some(current), 20_000_000_000, "27.5.1").unwrap();
        assert!(proposal.changed);
        let after: Value = serde_json::from_str(&proposal.after).unwrap();
        assert_eq!(after["log-driver"], "local");
        assert_eq!(after["data-root"], "/mnt/docker");
        assert_eq!(after["builder"]["entitlements"]["network-host"], true);
        assert_eq!(after["builder"]["gc"]["policy"][0]["keepStorage"], "1GB");
        assert_eq!(after["builder"]["gc"]["enabled"], true);
        assert_eq!(after["builder"]["gc"]["defaultKeepStorage"], "20000MB");
        // Key order is kept, so the diff shows only what changed.
        assert!(proposal.after.find("log-driver").unwrap() < proposal.after.find("data-root").unwrap());
        assert!(!propose(Some(&proposal.after), 20_000_000_000, "27.5.1").unwrap().changed);
        let newer = propose(Some(&proposal.after), 20_000_000_000, "28.3.3").unwrap();
        let gc = serde_json::from_str::<Value>(&newer.after).unwrap()["builder"]["gc"].clone();
        assert_eq!(gc["defaultMaxUsedSpace"], "20000MB");
        assert_eq!(gc["defaultKeepStorage"], "20000MB", "what is already there is not removed");
    }

    #[test]
    fn a_missing_or_empty_file_becomes_a_minimal_one() {
        for current in [None, Some("  \n")] {
            let proposal = propose(current, 10_000_000_000, "28.0.0").unwrap();
            assert_eq!(
                proposal.after,
                "{\n  \"builder\": {\n    \"gc\": {\n      \"enabled\": true,\n      \"defaultMaxUsedSpace\": \"10000MB\"\n    }\n  }\n}\n"
            );
        }
    }

    #[test]
    fn a_file_that_is_not_understood_is_left_alone() {
        assert!(matches!(propose(Some("{ not json"), 10_000_000_000, "28.0.0"), Err(Error::Config(_))));
        assert!(matches!(propose(Some("[]"), 10_000_000_000, "28.0.0"), Err(Error::Config(_))));
        assert!(matches!(propose(Some(r#"{"builder": true}"#), 10_000_000_000, "28.0.0"), Err(Error::Config(_))));
        assert!(matches!(propose(None, 10, "28.0.0"), Err(Error::Invalid(_))));
    }

    #[test]
    fn applying_backs_up_first_and_refuses_a_file_that_changed_meanwhile() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("docker/daemon.json");
        let fresh = propose(None, 10_000_000_000, "28.0.0").unwrap();
        assert_eq!(apply(&path, &fresh, 1).unwrap(), None, "no file, no backup");
        let written = std::fs::read_to_string(&path).unwrap();
        assert_eq!(written, fresh.after);

        let bigger = propose(Some(&written), 30_000_000_000, "28.0.0").unwrap();
        let backup = apply(&path, &bigger, 42).unwrap().unwrap();
        assert_eq!(backup, dir.path().join("docker/daemon.json.slimmy-backup-42"));
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), written);
        assert!(std::fs::read_to_string(&path).unwrap().contains("30000MB"));

        // The proposal was computed from the old content: it must not overwrite the new one.
        assert!(matches!(apply(&path, &bigger, 43), Err(Error::Busy(_))));
        assert!(!dir.path().join("docker/daemon.json.slimmy-backup-43").exists());
        let same = propose(Some(&std::fs::read_to_string(&path).unwrap()), 30_000_000_000, "28.0.0").unwrap();
        assert_eq!(apply(&path, &same, 44).unwrap(), None);
    }
}
