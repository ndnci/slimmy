#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The `slimmy` binary, run as a user would: private home, real directories, real mounts.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

fn profile_dir() -> PathBuf {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap().to_path_buf();
    let exe = std::env::current_exe().unwrap();
    exe.ancestors().find(|dir| dir.parent() == Some(target.as_path())).expect("test binary below the target directory").to_path_buf()
}

/// The mount helper belongs to another package: build it once.
fn helper() -> PathBuf {
    static HELPER: OnceLock<PathBuf> = OnceLock::new();
    HELPER
        .get_or_init(|| {
            let profile = profile_dir();
            let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
            cargo.args(["build", "--quiet", "-p", "slimmy-fuse", "--bin", "slimmy-fs"]);
            if profile.file_name().is_some_and(|name| name == "release") {
                cargo.arg("--release");
            }
            assert!(cargo.status().expect("run cargo").success(), "could not build slimmy-fs");
            profile.join("slimmy-fs")
        })
        .clone()
}

fn fuse_available() -> bool {
    let ok = cfg!(target_os = "linux")
        && Path::new("/dev/fuse").exists()
        && Command::new("fusermount3").arg("-V").output().is_ok_and(|o| o.status.success());
    if !ok {
        eprintln!("skipped: FUSE mounts are not available here");
    }
    ok
}

struct World {
    root: tempfile::TempDir,
}

/// Mount helpers outlive the program that started them, by design: a test that fails half-way
/// must still not leave its mounts behind.
impl Drop for World {
    fn drop(&mut self) {
        let root = self.root.path().to_string_lossy().into_owned();
        let Ok(mounts) = fs::read_to_string("/proc/mounts") else { return };
        let mut points: Vec<&str> = mounts.lines().filter_map(|line| line.split(' ').nth(1)).filter(|point| point.starts_with(&root)).collect();
        points.sort_by_key(|point| std::cmp::Reverse(point.len()));
        for point in points {
            let _ = Command::new("fusermount3").args(["-u", "-z", point]).status();
        }
        open_up(self.root.path());
    }
}

/// Placeholders are sealed (mode 000): a temporary directory holding one cannot be removed
/// when the test ends, and stays in the target directory forever. Open every closed directory
/// so that it can. (Only Unix seals them.)
#[cfg(not(unix))]
fn open_up(_: &Path) {}

#[cfg(unix)]
fn open_up(root: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(md) = fs::symlink_metadata(&dir) else { continue };
        if !md.is_dir() {
            continue;
        }
        if md.permissions().mode() & 0o700 != 0o700 {
            let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(md.permissions().mode() | 0o700));
        }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        stack.extend(entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()));
    }
}

impl World {
    fn new() -> World {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        fs::create_dir_all(root.path().join("home")).unwrap();
        World { root }
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn slimmy(&self, arguments: &[&str]) -> Output {
        let root = self.root.path();
        Command::new(env!("CARGO_BIN_EXE_slimmy"))
            .args(arguments)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home())
            .env("SLIMMY_CONFIG_DIR", root.join("config"))
            .env("SLIMMY_DATA_DIR", root.join("data"))
            .env("SLIMMY_RUNTIME_DIR", root.join("run"))
            .env("SLIMMY_FS_BIN", helper())
            .env("LANG", "C")
            .stdin(std::process::Stdio::null())
            .output()
            .expect("run slimmy")
    }

    fn ok(&self, arguments: &[&str]) -> String {
        let output = self.slimmy(arguments);
        assert!(
            output.status.success(),
            "slimmy {arguments:?} failed ({:?}):\n{}\n{}",
            output.status.code(),
            text(&output.stdout),
            text(&output.stderr)
        );
        text(&output.stdout)
    }

    fn json(&self, arguments: &[&str]) -> serde_json::Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(arguments);
        let out = self.ok(&all);
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("slimmy {arguments:?} did not print JSON ({e}):\n{out}"))
    }

    /// A JavaScript project with `mib` MiB of compressible dependencies.
    fn project(&self, name: &str, mib: usize) -> PathBuf {
        let project = self.home().join(name);
        let modules = project.join("node_modules");
        fs::create_dir_all(&modules).unwrap();
        fs::write(project.join("package.json"), "{\"name\":\"demo\",\"dependencies\":{\"left-pad\":\"1.3.0\"}}").unwrap();
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        for file in 0..mib * 8 {
            let dir = modules.join(format!("pkg-{}/dist", file % 11));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("chunk-{file}.js")), source_text(&mut seed, 128 << 10)).unwrap();
        }
        project
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn source_text(seed: &mut u64, len: usize) -> Vec<u8> {
    const WORDS: [&str; 12] = ["function", "return", "const", "exports", "require", "module", "prototype", "undefined", "=>", "{", "}", ";"];
    let mut out = Vec::with_capacity(len + 16);
    while out.len() < len {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        out.extend_from_slice(WORDS[(*seed % 12) as usize].as_bytes());
        out.push(if (*seed).is_multiple_of(9) { b'\n' } else { b' ' });
    }
    out.truncate(len);
    out
}

/// Number of files and a digest of their names and contents, whatever the listing order.
fn checksum(root: &Path) -> (usize, u64) {
    let mut files = 0;
    let mut sum = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files += 1;
                let mut one = 0xcbf2_9ce4_8422_2325u64;
                let name = path.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                for byte in name.bytes().chain(fs::read(&path).unwrap()) {
                    one = (one ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
                }
                sum = sum.wrapping_add(one);
            }
        }
    }
    (files, sum)
}

#[test]
fn every_message_the_code_names_exists_in_the_catalogue() {
    let catalogue = slimmy_i18n::catalogue(slimmy_i18n::source("en").unwrap()).unwrap();
    // Kebab-case literals that are not messages: flags, program names, identifier prefixes.
    let not_messages = ["plan-only", "slimmy-bench", "docker-kind", "docker-outcome", "tune-state"];
    let mut missing = Vec::new();
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![sources];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.file_name().is_some_and(|name| name == "args.rs") {
                continue;
            }
            let source = fs::read_to_string(&path).unwrap();
            for literal in source.split('"').skip(1).step_by(2) {
                let kebab = literal.contains('-')
                    && !literal.starts_with('-')
                    && !literal.ends_with('-')
                    && literal.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                if !kebab || not_messages.contains(&literal) {
                    continue;
                }
                let suffix = format!("-{literal}");
                if !catalogue.contains_key(literal) && !catalogue.keys().any(|key| key.ends_with(&suffix)) {
                    missing.push(format!("{}: {literal}", path.file_name().unwrap().to_string_lossy()));
                }
            }
        }
    }
    assert!(missing.is_empty(), "messages used by the CLI but absent from en.ftl:\n{}", missing.join("\n"));
}

#[test]
fn every_command_has_a_translated_description() {
    let i18n = slimmy_i18n::I18n::new("en");
    fn walk(command: &clap::Command, prefix: &str, i18n: &slimmy_i18n::I18n, missing: &mut Vec<String>) {
        for sub in command.get_subcommands().filter(|sub| sub.get_name() != "help") {
            let key = format!("{prefix}-{}", sub.get_name());
            if !i18n.has(&key) {
                missing.push(key.clone());
            }
            walk(sub, &key, i18n, missing);
        }
    }
    let mut missing = Vec::new();
    walk(&slimmy_cli::command(&i18n), "help", &i18n, &mut missing);
    assert!(missing.is_empty(), "commands without a description in en.ftl: {missing:?}");
    slimmy_cli::command(&i18n).debug_assert();
}

#[test]
fn help_version_completions_and_manual_pages() {
    let world = World::new();
    assert!(world.ok(&["--version"]).starts_with("slimmy "));
    let help = world.ok(&["--help"]);
    for command in ["scan", "optimize", "docker", "uninstall", "doctor"] {
        assert!(help.contains(command), "{help}");
    }
    let french = world.ok(&["--lang", "fr", "--help"]);
    assert_ne!(french, help, "command descriptions follow --lang");
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let script = world.ok(&["completions", shell]);
        assert!(script.contains("slimmy") && script.contains("optimize"), "{shell}");
    }
    let pages = world.root.path().join("man");
    world.ok(&["man", "--out", pages.to_str().unwrap()]);
    for page in ["slimmy.1", "slimmy-scan.1", "slimmy-docker-cleanup.1"] {
        assert!(fs::read_to_string(pages.join(page)).unwrap().contains(".TH"), "{page}");
    }
    // Usage errors are exit code 2, and say what was wrong.
    let wrong = world.slimmy(&["scan", "--no-such-flag"]);
    assert_eq!(wrong.status.code(), Some(2));
    assert!(text(&wrong.stderr).contains("--no-such-flag"));
}

#[test]
fn configuration_is_read_changed_and_validated() {
    let world = World::new();
    assert_eq!(world.ok(&["config", "get", "compression.level_warm"]).trim(), "3");
    world.ok(&["config", "set", "compression.level_warm", "5"]);
    assert_eq!(world.json(&["config", "get", "compression.level_warm"])["value"], "5");
    assert!(world.ok(&["config", "show"]).contains("level_warm = 5"));
    let refused = world.slimmy(&["config", "set", "compression.level_warm", "99"]);
    assert_eq!(refused.status.code(), Some(2), "{}", text(&refused.stderr));
    let unknown = world.slimmy(&["--json", "config", "get", "no.such.key"]);
    assert_eq!(unknown.status.code(), Some(3));
    let error: serde_json::Value = serde_json::from_str(text(&unknown.stderr).trim()).unwrap();
    assert_eq!(error["error"]["code"], "not-found");
    assert!(
        world
            .json(&["config", "rules"])
            .as_array()
            .unwrap()
            .iter()
            .any(|rule| rule["rule"] == "javascript.node_modules" || rule["ecosystem"] == "javascript")
    );

    let folder = world.home().join("code");
    fs::create_dir_all(&folder).unwrap();
    world.ok(&["projects", "add", folder.to_str().unwrap()]);
    world.ok(&["projects", "exclude", world.home().join("code").to_str().unwrap()]);
    let listing = world.json(&["projects", "list"]);
    assert_eq!(listing["approved"][0], folder.to_str().unwrap());
    assert_eq!(listing["excluded"][0], folder.to_str().unwrap());

    world.ok(&["pause", "--for", "2h"]);
    assert_eq!(world.json(&["resume"])["paused"], false);
    assert_eq!(world.slimmy(&["pause", "--for", "soon"]).status.code(), Some(2));
}

#[test]
fn a_scan_changes_nothing_and_reports_what_could_be_saved() {
    let world = World::new();
    let project = world.project("shop", 24);
    let before = checksum(&project);
    let report = world.json(&["scan"]);
    assert_eq!(report["projects"].as_array().unwrap().len(), 1);
    // Transparent compression needs the FUSE backend; elsewhere the estimate says there is
    // nothing to compress, and the rebuildable folders are still reported.
    let compressible = fuse_available();
    if compressible {
        assert!(report["estimate"]["compression"].as_u64().unwrap() > 8 << 20, "{}", report["estimate"]);
    } else {
        assert_eq!(report["estimate"]["compression"], 0, "{}", report["estimate"]);
        assert!(report["estimate"]["cleanup"].as_u64().unwrap() > 8 << 20, "{}", report["estimate"]);
    }
    assert_eq!(checksum(&project), before);

    let human = world.ok(&["scan"]);
    // The folders that could be compressed are listed; without a compression backend there are none.
    assert!(human.contains("JavaScript") && (!compressible || human.contains("node_modules")), "{human}");
    assert!(!human.contains('\x1b'), "no colors when the output is not a terminal");
    assert!(world.ok(&["--color", "always", "scan"]).contains('\x1b'));
    let status = world.ok(&["status"]);
    assert!(status.contains("Last scan"), "{status}");

    let plan = world.json(&["optimize", "--dry-run"]);
    if compressible {
        assert_eq!(plan["actions"][0]["kind"]["type"], "adopt-into-store");
    }
    assert_eq!(checksum(&project), before);
    assert!(world.json(&["status"])["managed"].as_array().unwrap().is_empty());
}

#[test]
fn repair_touches_only_the_folders_it_is_given() {
    if !fuse_available() {
        return;
    }
    let world = World::new();
    let folders = ["shop", "blog"].map(|name| world.project(name, 24).join("node_modules"));
    world.json(&["optimize", "--yes"]);
    let offline = || {
        for folder in &folders {
            assert!(Command::new("fusermount3").arg("-u").arg(folder).status().unwrap().success());
        }
    };
    let repaired = |arguments: &[&str]| -> Vec<String> {
        let steps = world.json(&[&["repair"], arguments].concat());
        steps.as_array().unwrap().iter().map(|step| step["path"].as_str().unwrap().to_string()).collect()
    };
    let [shop, blog] = folders.each_ref().map(|folder| folder.to_str().unwrap());

    offline();
    assert_eq!(repaired(&[shop]), [shop]);
    assert!(std::fs::read_dir(blog).is_err(), "the other folder is still sealed");
    // A folder above a managed one names it.
    assert_eq!(repaired(&[folders[1].parent().unwrap().to_str().unwrap()]), [blog]);

    offline();
    let elsewhere = world.home().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let output = world.slimmy(&["repair", elsewhere.to_str().unwrap()]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(text(&output.stderr).contains("no managed directory here"), "{}", text(&output.stderr));
    assert!(std::fs::read_dir(shop).is_err() && std::fs::read_dir(blog).is_err());
    assert_eq!(world.slimmy(&["repair", "/no/such/folder"]).status.code(), Some(3));

    assert_eq!(repaired(&[]).len(), 2);
}

#[test]
fn optimize_asks_first_then_compresses_and_restore_gives_the_directory_back() {
    if !fuse_available() {
        return;
    }
    let world = World::new();
    let project = world.project("shop", 24);
    let modules = project.join("node_modules");
    let before = checksum(&modules);

    // Nobody to ask and no --yes: refused, nothing changed.
    let refused = world.slimmy(&["optimize"]);
    assert_eq!(refused.status.code(), Some(10), "{}", text(&refused.stderr));
    assert!(world.json(&["status"])["managed"].as_array().unwrap().is_empty());

    let applied = world.json(&["optimize", "--yes"]);
    assert_eq!(applied["results"][0]["outcome"]["status"], "done", "{applied}");
    let saved = applied["saved_compression"].as_u64().unwrap();
    assert!(saved > 8 << 20, "{applied}");
    assert_eq!(checksum(&modules), before, "the files read the same through the store");

    let status = world.json(&["status"]);
    assert!(status["current"]["gain_bytes"].as_i64().unwrap() > 0 && status["current"]["measured"] == 1, "{status}");
    assert!(world.ok(&["status"]).contains("Space saved right now"));
    assert_eq!(status["managed"][0]["state"], "mounted");
    assert_eq!(status["totals"]["saved_compression"], saved);
    assert!(Command::new("fusermount3").arg("-u").arg(&modules).status().unwrap().success());
    let repair = world.json(&["repair"]);
    assert_eq!(repair[0]["outcome"], "mounted", "{repair}");
    assert_eq!(checksum(&modules), before);

    let compression = world.ok(&["compression", "status"]);
    assert!(compression.contains("node_modules"), "{compression}");
    assert!(world.ok(&["history"]).contains("node_modules"));
    assert!(world.ok(&["history", "--export", "csv"]).lines().count() >= 2);

    let verified = world.json(&["verify", "--all"]);
    assert!(verified[0]["blocks_checked"].as_u64().unwrap() > 0 && verified[0]["damaged_blocks"].as_array().unwrap().is_empty(), "{verified}");
    assert_eq!(checksum(&modules), before, "available again after the verification");
    let compacted = world.json(&["compact", "--all"]);
    assert!(compacted[0]["error"].is_null(), "{compacted}");
    assert_eq!(checksum(&modules), before, "available again after compaction");
    let in_use = std::fs::File::open(&modules).unwrap();
    assert!(world.ok(&["compact", "--min-waste", "1", modules.to_str().unwrap()]).contains("node_modules"), "in use, and compacted");
    drop(in_use);
    assert_eq!(world.slimmy(&["compact", "--all", "--min-waste", "0"]).status.code(), Some(2), "not a percentage of waste");

    // Uninstalling must not strand the directory.
    let stranded = world.slimmy(&["uninstall", "--yes"]);
    assert_eq!(stranded.status.code(), Some(10), "{}", text(&stranded.stderr));

    // A second optimization finds nothing left to do.
    let again = world.json(&["optimize", "--yes"]);
    assert!(again["results"].as_array().unwrap().is_empty(), "{again}");

    let restored = world.json(&["projects", "restore", modules.to_str().unwrap()]);
    assert_eq!(restored["path"], modules.to_str().unwrap());
    assert_eq!(checksum(&modules), before);
    assert!(world.json(&["status"])["managed"].as_array().unwrap().is_empty());
    assert!(world.ok(&["repair"]).contains("Nothing to repair"));
    let gone = world.json(&["uninstall", "--yes", "--purge-config"]);
    assert!(gone["still_managed"].as_array().unwrap().is_empty());
}

#[test]
fn plan_then_apply_carries_out_only_what_is_chosen() {
    if !fuse_available() {
        return;
    }
    let world = World::new();
    let project = world.project("api", 24);
    assert_eq!(world.slimmy(&["apply", "--yes"]).status.code(), Some(3), "no plan yet");
    let plan = world.json(&["plan", "--cleanup"]);
    let actions = plan["actions"].as_array().unwrap();
    let adopt = actions.iter().find(|a| a["kind"]["type"] == "adopt-into-store").expect("an adoption");
    assert_eq!(adopt["selected"], true);
    for cleanup in actions.iter().filter(|a| a["kind"]["type"] == "clean-directory") {
        assert_eq!(cleanup["selected"], false, "deletion is never selected by default");
    }
    assert_eq!(world.slimmy(&["apply", "--yes", "--only", "999"]).status.code(), Some(2));
    let applied = world.json(&["apply", "--yes", "--except", &adopt["id"].to_string()]);
    assert!(applied["results"].as_array().unwrap().is_empty(), "{applied}");
    assert!(project.join("node_modules").is_dir());
    assert_eq!(world.slimmy(&["apply", "--yes"]).status.code(), Some(3), "a plan is used once");
}

#[test]
fn yes_never_answers_for_a_deletion() {
    let world = World::new();
    // Small enough that no compression is proposed, so FUSE is not needed.
    let project = world.project("old", 2);
    world.ok(&["config", "set", "scan.hot_window_secs", "0"]);
    world.ok(&["config", "set", "scan.cold_after_secs", "1"]);
    std::thread::sleep(std::time::Duration::from_secs(2));
    let home = world.home();
    let home = home.to_str().unwrap();
    world.ok(&["scan", home]);
    let plan = world.json(&["plan", "--cleanup"]);
    let offered = plan["actions"].as_array().unwrap().iter().any(|a| a["kind"]["type"] == "clean-directory");
    assert!(offered, "the cold dependencies are offered for deletion: {plan}");
    let output = world.slimmy(&["optimize", "--cleanup", "--yes", home]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(text(&output.stderr).contains("slimmy plan --cleanup"), "the way to delete is explained: {}", text(&output.stderr));
    assert!(project.join("node_modules").is_dir(), "--yes alone deleted nothing");
    let discard = world.slimmy(&["--yes", "projects", "discard", project.to_str().unwrap()]);
    assert_eq!(discard.status.code(), Some(10));
    assert!(text(&discard.stderr).contains("interactive terminal"));
}

#[test]
fn doctor_reports_each_check() {
    let world = World::new();
    let output = world.slimmy(&["--json", "doctor"]);
    let checks: serde_json::Value = serde_json::from_str(&text(&output.stdout)).unwrap();
    let ids: Vec<&str> = checks.as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
    for id in ["config", "rules", "fuse", "mount-helper", "state", "managed", "service", "daemon"] {
        assert!(ids.contains(&id), "{ids:?}");
    }
    assert!(checks.as_array().unwrap().iter().all(|c| ["ok", "warning", "failed"].contains(&c["status"].as_str().unwrap())));
}
