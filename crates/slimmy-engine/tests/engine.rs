#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The engine end to end, on real directories and real FUSE mounts: adoption, restoration,
//! recovery from every interrupted stage, plan execution and guarded cleanup.
//!
//! Skipped (and saying so) where FUSE mounts are not possible.

use slimmy_core::config::Config;
use slimmy_core::model::ScanMode;
use slimmy_core::plan::{ActionKind, Outcome};
use slimmy_core::progress::{CancelToken, NoProgress};
use slimmy_core::{Error, Result};
use slimmy_ecosystems::{Env, Os, Registry};
use slimmy_engine::managed::{self, Journal, Operation, Stage};
use slimmy_engine::{AdoptOptions, CurrentSavings, Engine, Layout, Migration, PlanOptions, fingerprint};
use slimmy_fuse::mount::{self, MountState};
use slimmy_storage::{Store, StoreOptions, transfer};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

/// The mount helper belongs to another package: build it once, next to this test binary.
fn helper() -> PathBuf {
    static HELPER: OnceLock<PathBuf> = OnceLock::new();
    HELPER
        .get_or_init(|| {
            // The profile directory is the one directly below the target directory, whatever
            // the layout cargo uses below it for test binaries.
            let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap().to_path_buf();
            let exe = std::env::current_exe().unwrap();
            let profile_dir =
                exe.ancestors().find(|dir| dir.parent() == Some(target.as_path())).expect("test binary below the target directory").to_path_buf();
            let release = profile_dir.file_name().is_some_and(|name| name == "release");
            let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
            cargo.args(["build", "--quiet", "-p", "slimmy-fuse", "--bin", "slimmy-fs"]);
            if release {
                cargo.arg("--release");
            }
            assert!(cargo.status().expect("run cargo").success(), "could not build slimmy-fs");
            let helper = profile_dir.join("slimmy-fs");
            assert!(helper.exists(), "{} is missing", helper.display());
            helper
        })
        .clone()
}

fn fuse_available() -> bool {
    let ok = Path::new("/dev/fuse").exists() && Command::new("fusermount3").arg("-V").output().is_ok_and(|o| o.status.success());
    if !ok {
        eprintln!("skipped: FUSE mounts are not available here");
    }
    ok
}

struct Bench {
    root: tempfile::TempDir,
    engine: Engine,
}

impl Bench {
    /// A private world on the real disk (not a tmpfs): its own home, data and projects, in a
    /// Git repository of its own, so that its folders go to shared stores (one per folder,
    /// unless a test makes worktrees) wherever the tests run.
    fn new() -> Bench {
        Bench::with_config(Config::default())
    }

    /// As `new`, with a store of its own for each folder.
    fn single() -> Bench {
        let mut config = Config::default();
        config.compression.share_worktrees = false;
        Bench::with_config(config)
    }

    fn with_config(config: Config) -> Bench {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let home = root.path().join("home");
        fs::create_dir_all(&home).unwrap();
        if config.compression.share_worktrees {
            fs::create_dir_all(root.path().join(".git")).unwrap();
        }
        let mut engine = Engine::with(Layout::under(&root.path().join("slimmy")), config, Registry::builtin(), Env::new(&home, Os::Linux)).unwrap();
        engine.helper = Some(helper());
        Bench { root, engine }
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    /// A JavaScript project whose `node_modules` holds about `mib` MiB of source-like text.
    fn project(&self, name: &str, mib: usize) -> PathBuf {
        let project = self.home().join(name);
        let modules = project.join("node_modules");
        fs::create_dir_all(modules.join("left-pad/lib")).unwrap();
        fs::write(project.join("package.json"), "{\"name\":\"demo\",\"dependencies\":{\"left-pad\":\"1.3.0\"}}").unwrap();
        fs::write(project.join("index.js"), "require('left-pad')\n").unwrap();
        let mut seed = 0x9E37_79B9_7F4A_7C15u64 ^ name.len() as u64;
        for file in 0..mib * 8 {
            let dir = modules.join(format!("pkg-{}/dist", file % 23));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("chunk-{file}.js")), source_text(&mut seed, 128 << 10)).unwrap();
        }
        fs::write(modules.join("left-pad/lib/index.js"), "module.exports = (s, n) => String(s).padStart(n)\n").unwrap();
        fs::write(modules.join("left-pad/run.sh"), "#!/bin/sh\necho ok\n").unwrap();
        fs::set_permissions(modules.join("left-pad/run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("left-pad/lib/index.js", modules.join("entry.js")).unwrap();
        fs::hard_link(modules.join("left-pad/lib/index.js"), modules.join("left-pad/lib/copy.js")).unwrap();
        fs::create_dir_all(modules.join(".cache/empty")).unwrap();
        project
    }

    fn adopt(&self, path: &Path) -> Result<slimmy_engine::MigrationReport> {
        self.engine.adopt(path, &AdoptOptions::default(), &NoProgress, &CancelToken::new())
    }

    fn containers(&self) -> Vec<PathBuf> {
        managed::containers(&self.engine.layout, &self.engine.volumes(), slimmy_platform::current_uid())
    }

    fn digest(&self, path: &Path) -> [u8; 32] {
        portrait(path)
    }
}

/// Everything a program can observe in a tree, in a form that does not depend on the
/// filesystem serving it: names, types, permissions, owners, modification times, link
/// targets, which names share an inode, and every byte of every file. (The engine's own
/// fingerprint also covers directory sizes, which only compare on one filesystem.)
fn portrait(root: &Path) -> [u8; 32] {
    use std::os::unix::fs::MetadataExt;
    let mut hasher = blake3::Hasher::new();
    let mut inodes: std::collections::HashMap<u64, usize> = std::collections::HashMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let mut entries: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
        entries.sort();
        hasher.update(format!("dir {:?} {}\n", dir.strip_prefix(root).unwrap(), entries.len()).as_bytes());
        for path in entries {
            let md = fs::symlink_metadata(&path).unwrap();
            let name = path.strip_prefix(root).unwrap();
            let common = format!("{name:?} {:o} {} {} {}.{}", md.mode(), md.uid(), md.gid(), md.mtime(), md.mtime_nsec());
            if md.is_dir() {
                hasher.update(format!("d {common}\n").as_bytes());
                stack.push(path);
            } else if md.file_type().is_symlink() {
                hasher.update(format!("l {common} {:?}\n", fs::read_link(&path).unwrap()).as_bytes());
            } else {
                let next = inodes.len();
                let inode = *inodes.entry(md.ino()).or_insert(next);
                hasher.update(format!("f {common} {} {} #{inode}\n", md.len(), md.nlink()).as_bytes());
                hasher.update(&fs::read(&path).unwrap());
            }
        }
    }
    *hasher.finalize().as_bytes()
}

impl Drop for Bench {
    fn drop(&mut self) {
        // Never leave a mount behind, whatever the test did.
        for status in self.engine.managed() {
            let path = &status.origin.path;
            if mount::state(path) != MountState::NotMounted {
                let _ = mount::stop(path);
                let _ = mount::detach_stale(path);
            }
            mount::wait_store_released(&status.location.join(managed::STORE_DIR), Duration::from_secs(20));
            if mount::is_placeholder(path) {
                let _ = mount::remove_placeholder(path);
            }
        }
        open_up(self.root.path());
    }
}

/// Placeholders are sealed (mode 000): a temporary directory holding one cannot be removed
/// when the test ends, and stays in the target directory forever. Open every closed directory
/// so that it can.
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

/// Text with the statistics of minified source: a small vocabulary, long lines, some noise.
fn source_text(seed: &mut u64, len: usize) -> Vec<u8> {
    const WORDS: [&str; 24] = [
        "function",
        "return",
        "const",
        "exports",
        "require",
        "module",
        "prototype",
        "undefined",
        "arguments",
        "length",
        "this",
        "typeof",
        "object",
        "string",
        "=>",
        "===",
        "{",
        "}",
        "(",
        ")",
        ";",
        "null",
        "await",
        "async",
    ];
    let mut next = || {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    };
    let mut out = Vec::with_capacity(len + 32);
    while out.len() < len {
        let r = next();
        if r % 7 == 0 {
            out.extend_from_slice(format!("_{:x}", r >> 40).as_bytes());
        } else {
            out.extend_from_slice(WORDS[(r >> 8) as usize % WORDS.len()].as_bytes());
        }
        out.push(if r % 31 == 0 { b'\n' } else { b' ' });
    }
    out.truncate(len);
    out
}

fn kinds(engine: &Engine) -> Vec<(String, String)> {
    let mut history = engine.history(100, 0).unwrap();
    history.sort_by_key(|entry| entry.id);
    history.into_iter().map(|entry| (entry.kind, entry.outcome)).collect()
}

#[test]
fn a_renamed_mount_point_can_be_found_and_relocated_without_losing_files() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::single();
    let engine = &bench.engine;
    let old = bench.project("old", 1).join("node_modules");
    let before = bench.digest(&old);
    bench.adopt(&old).unwrap();
    let identity = engine.managed_brief()[0].origin.placeholder;
    engine.unmount(&old).unwrap();
    let moved_project = bench.home().join("moved");
    fs::rename(old.parent().unwrap(), &moved_project).unwrap();
    let new = moved_project.join("renamed");
    fs::rename(moved_project.join("node_modules"), &new).unwrap();

    let detached = engine.detached_stores(&[bench.home()]);
    assert_eq!(detached.len(), 1);
    assert_eq!(detached[0].state, "missing");
    if identity.is_some() {
        assert_eq!(detached[0].candidates.len(), 1);
        assert_eq!(detached[0].candidates[0].path, new);
        assert!(detached[0].candidates[0].matched_identity);
        assert_eq!(slimmy_engine::suggested_relocations(&detached), [(old.clone(), new.clone())]);
    }
    let occupied = bench.home().join("occupied");
    fs::create_dir(&occupied).unwrap();
    fs::write(occupied.join("keep"), b"keep").unwrap();
    assert!(matches!(engine.relocate_store(&old, &occupied), Err(Error::Refused(_))));
    assert_eq!(engine.managed_brief()[0].origin.path, old);
    assert_eq!(fs::read(occupied.join("keep")).unwrap(), b"keep");

    let vanished = moved_project.join("vanished");
    assert!(matches!(engine.relocate_suggestion(&old, &vanished), Err(Error::Refused(_))));
    assert!(!vanished.exists());
    if identity.is_some() {
        engine.relocate_suggestion(&old, &new).unwrap();
    } else {
        engine.relocate_store(&old, &new).unwrap();
    }
    assert_eq!(engine.managed_brief()[0].origin.path, new);
    assert_eq!(mount::state(&new), MountState::Mounted);
    assert_eq!(bench.digest(&new), before);
}

#[test]
fn discarding_a_missing_store_requires_confirmation_and_rechecks_the_path() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::single();
    let engine = &bench.engine;
    let path = bench.project("deleted", 1).join("node_modules");
    bench.adopt(&path).unwrap();
    engine.unmount(&path).unwrap();
    mount::remove_placeholder(&path).unwrap();
    let location = engine.managed_brief().remove(0).location;
    assert!(matches!(engine.discard_detached_store(&path, |_| false), Err(Error::Cancelled)));
    assert!(location.exists());

    let result = engine.discard_detached_store(&path, |_| {
        fs::create_dir(&path).unwrap();
        fs::write(path.join("keep"), b"keep").unwrap();
        true
    });
    assert!(matches!(result, Err(Error::Refused(_))));
    assert!(location.exists());
    assert_eq!(fs::read(path.join("keep")).unwrap(), b"keep");
    fs::remove_dir_all(&path).unwrap();

    let trash = bench.home().join(".local/share/Trash");
    fs::create_dir_all(trash.join("info")).unwrap();
    fs::create_dir_all(trash.join("files/deleted")).unwrap();
    mount::create_placeholder(&trash.join("files/deleted/node_modules")).unwrap();
    let info = trash.join("info/deleted.trashinfo");
    fs::write(&info, format!("[Trash Info]\nPath={}\nDeletionDate=2026-01-01T10:00:00\n", path.parent().unwrap().display())).unwrap();
    assert_eq!(engine.detached_stores(&[])[0].state, "trashed");
    assert!(matches!(engine.discard_detached_store(&path, |_| true), Err(Error::Refused(_))));
    assert!(location.exists());
    mount::remove_placeholder(&trash.join("files/deleted/node_modules")).unwrap();
    fs::remove_file(info).unwrap();

    engine.discard_detached_store(&path, |_| true).unwrap();
    assert!(!location.exists());
    assert!(engine.managed_brief().is_empty());
}

#[test]
fn a_directory_is_adopted_served_and_restored_without_changing_a_byte() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let modules = bench.project("app", 6).join("node_modules");
    let before = fingerprint(&modules, &CancelToken::new()).unwrap();
    let content = bench.digest(&modules);

    let report = bench.adopt(&modules).unwrap();
    assert_eq!(report.files, before.files);
    assert_eq!(report.logical_bytes, before.logical);
    assert_eq!(report.physical_before, before.physical);
    assert!(report.physical_after < report.physical_before / 2, "{report:?}");

    // Same path, same content, same metadata; served by the store.
    assert_eq!(mount::state(&modules), MountState::Mounted);
    assert_eq!(bench.digest(&modules), content);
    assert_eq!(fs::read_link(modules.join("entry.js")).unwrap(), Path::new("left-pad/lib/index.js"));
    assert_eq!(fs::metadata(modules.join("left-pad/run.sh")).unwrap().permissions().mode() & 0o777, 0o755);
    assert!(Command::new(modules.join("left-pad/run.sh")).output().unwrap().status.success());
    let status = bench.engine.managed();
    assert_eq!(status.len(), 1);
    assert_eq!((status[0].state.as_str(), status[0].origin.path.as_path()), ("mounted", modules.as_path()));
    assert!(status[0].disk_bytes > 0 && status[0].disk_bytes < before.physical);
    // No trace of the migration next to the directory.
    let siblings: Vec<_> = fs::read_dir(modules.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert!(!siblings.iter().any(|name| name.to_string_lossy().contains("slimmy")), "{siblings:?}");

    // It keeps working as a directory.
    fs::create_dir(modules.join("new-pkg")).unwrap();
    fs::write(modules.join("new-pkg/index.js"), b"module.exports = 42\n").unwrap();
    let live = bench.digest(&modules);

    // Unmounted, the path refuses access instead of posing as an empty directory.
    bench.engine.unmount(&modules).unwrap();
    assert_eq!(fs::read_dir(&modules).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    assert_eq!(bench.engine.managed()[0].state, "not-mounted");
    let remounted = bench.engine.mount_all();
    assert!(matches!(remounted.as_slice(), [(_, Ok(MountState::Mounted))]), "{remounted:?}");
    assert_eq!(bench.digest(&modules), live);

    // The store itself is sound, and maintenance leaves it mounted.
    assert!(bench.engine.verify(&modules, &CancelToken::new()).unwrap().is_ok());
    assert_eq!(mount::state(&modules), MountState::Mounted);

    let restored = bench.engine.restore(&modules, false, &NoProgress, &CancelToken::new()).unwrap();
    assert_eq!(restored.files, before.files + 1);
    assert_eq!(mount::state(&modules), MountState::NotMounted);
    assert!(!mount::is_placeholder(&modules));
    assert_eq!(bench.digest(&modules), live);
    assert!(bench.engine.managed().is_empty());
    assert!(bench.containers().is_empty());
    assert_eq!(kinds(&bench.engine), [("adopt-into-store".to_string(), "done".to_string()), ("restore".to_string(), "done".to_string())]);
    let totals = bench.engine.totals().unwrap();
    assert_eq!(totals.operations, 2);
}

#[test]
fn what_must_not_be_moved_is_refused_and_left_alone() {
    if !fuse_available() {
        return;
    }
    let mut config = Config::default();
    let bench = Bench::new();
    let project = bench.project("app", 1);
    let modules = project.join("node_modules");
    let before = bench.digest(&modules);
    let refused = |result: Result<slimmy_engine::MigrationReport>| matches!(result, Err(Error::Refused(_)));

    // A repository, the home directory, a path through a symbolic link, Slimmy's own data.
    fs::create_dir_all(project.join(".git")).unwrap();
    assert!(refused(bench.adopt(&project)));
    assert!(refused(bench.adopt(&bench.home())));
    std::os::unix::fs::symlink(&project, bench.home().join("link")).unwrap();
    assert!(refused(bench.adopt(&bench.home().join("link/node_modules"))));
    assert!(refused(bench.adopt(&bench.engine.layout.data_dir)));

    // A directory a process is working in.
    let mut holder = Command::new("sleep").arg("30").current_dir(&modules).spawn().unwrap();
    let busy = bench.adopt(&modules);
    holder.kill().unwrap();
    holder.wait().unwrap();
    assert!(matches!(busy, Err(Error::Busy(_))), "{busy:?}");

    // A cancelled adoption.
    let cancel = CancelToken::new();
    cancel.cancel();
    assert!(matches!(bench.engine.adopt(&modules, &AdoptOptions::default(), &NoProgress, &cancel), Err(Error::Cancelled)));

    // A protected path.
    config.scan.protected = vec![project.clone()];
    let protecting =
        Engine::with(Layout::under(&bench.root.path().join("other")), config, Registry::builtin(), Env::new(bench.home(), Os::Linux)).unwrap();
    assert!(refused(protecting.adopt(&modules, &AdoptOptions::default(), &NoProgress, &CancelToken::new())));

    assert_eq!(bench.digest(&modules), before);
    assert_eq!(mount::state(&modules), MountState::NotMounted);
    assert!(bench.containers().is_empty());
    assert!(bench.engine.managed().is_empty());

    // Once managed, neither it nor anything around it is adopted again.
    bench.adopt(&modules).unwrap();
    assert!(refused(bench.adopt(&modules)));
    assert!(refused(bench.adopt(&modules.join("left-pad"))));
}

/// The states a crash can leave behind are rebuilt by hand, exactly as the migration writes
/// them, and `recover` must bring each one to a consistent end with no byte lost.
#[test]
fn an_interrupted_adoption_is_rolled_back_or_completed() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let engine = &bench.engine;
    let uid = slimmy_platform::current_uid();
    let modules = bench.project("app", 1).join("node_modules");
    let before = bench.digest(&modules);
    let sidecar = |id: &str| modules.with_file_name(format!(".node_modules.slimmy-original-{id}"));

    // Killed while copying: the original was never touched.
    let id = managed::new_id(&modules);
    let container = managed::create_container(&engine.layout, &engine.volumes(), uid, &modules, &id).unwrap();
    let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, &modules, &sidecar(&id));
    journal.advance(&container, Stage::Importing).unwrap();
    let mut store = Store::create(&container.join(managed::STORE_DIR), StoreOptions::default()).unwrap();
    store.sync().unwrap();
    drop(store);
    // Nothing is listed as managed, and nothing can be started on it, until it is repaired.
    assert!(engine.managed().is_empty());
    let recovered = engine.recover();
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].1.as_ref().unwrap().outcome, "rolled-back");
    assert!(!container.exists());
    assert_eq!(bench.digest(&modules), before);

    // Killed right after the original was set aside, before the placeholder existed. A repair of
    // another folder leaves it alone; one of a folder above it does not.
    let id = managed::new_id(&modules);
    let container = managed::create_container(&engine.layout, &engine.volumes(), uid, &modules, &id).unwrap();
    let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, &modules, &sidecar(&id));
    journal.advance(&container, Stage::Switching).unwrap();
    fs::rename(&modules, sidecar(&id)).unwrap();
    let above = modules.parent().unwrap().to_path_buf();
    assert!(engine.recover_within(&[above.with_file_name("other")]).is_empty());
    assert!(sidecar(&id).exists() && container.exists());
    assert_eq!(engine.recover_within(&[above])[0].1.as_ref().unwrap().outcome, "rolled-back");
    assert_eq!(bench.digest(&modules), before);
    assert!(!sidecar(&id).exists() && !container.exists());

    // Killed with the placeholder in place and no mount yet.
    let id = managed::new_id(&modules);
    let container = managed::create_container(&engine.layout, &engine.volumes(), uid, &modules, &id).unwrap();
    let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, &modules, &sidecar(&id));
    journal.advance(&container, Stage::Switching).unwrap();
    fs::rename(&modules, sidecar(&id)).unwrap();
    mount::create_placeholder(&modules).unwrap();
    assert_eq!(engine.recover()[0].1.as_ref().unwrap().outcome, "rolled-back");
    assert_eq!(bench.digest(&modules), before);
    assert!(!sidecar(&id).exists() && !container.exists());

    // Killed before the journal moved on although nothing was renamed yet: the journal says
    // "switching", the directory is still in place. It must simply stay.
    let id = managed::new_id(&modules);
    let container = managed::create_container(&engine.layout, &engine.volumes(), uid, &modules, &id).unwrap();
    let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, &modules, &sidecar(&id));
    journal.advance(&container, Stage::Switching).unwrap();
    assert_eq!(engine.recover()[0].1.as_ref().unwrap().outcome, "rolled-back");
    assert_eq!(bench.digest(&modules), before);

    // Killed after the commit, before the set-aside original was deleted.
    bench.adopt(&modules).unwrap();
    let status = engine.managed().remove(0);
    let leftover = sidecar(&status.origin.id);
    fs::create_dir_all(leftover.join("pkg")).unwrap();
    fs::write(leftover.join("pkg/old.js"), b"old").unwrap();
    let mut journal = Journal::new(Operation::Adopt, Stage::Switching, &status.origin.id, &modules, &leftover);
    journal.advance(&status.location, Stage::Committed).unwrap();
    assert_eq!(engine.managed()[0].state, "migrating");
    assert!(matches!(engine.restore(&modules, false, &NoProgress, &CancelToken::new()), Err(Error::Busy(_))));
    assert_eq!(engine.recover()[0].1.as_ref().unwrap().outcome, "completed");
    assert!(!leftover.exists());
    assert_eq!(engine.managed()[0].state, "mounted");
    assert_eq!(bench.digest(&modules), before);
    assert!(engine.recover().is_empty());
}

#[test]
fn a_directory_moved_in_place_is_served_whole_and_needs_room_for_one_batch_only() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let modules = bench.project("app", 6).join("node_modules");
    let before = fingerprint(&modules, &CancelToken::new()).unwrap();
    let content = bench.digest(&modules);
    let options = AdoptOptions { migration: Some(Migration::InPlace), ..AdoptOptions::default() };
    let report = bench.engine.adopt(&modules, &options, &NoProgress, &CancelToken::new()).unwrap();
    assert_eq!((report.files, report.logical_bytes, report.physical_before), (before.files, before.logical, before.physical));
    assert!(report.physical_after < report.physical_before / 2, "{report:?}");
    assert_eq!(mount::state(&modules), MountState::Mounted);
    assert_eq!(bench.digest(&modules), content, "same names, metadata, links and bytes");
    let siblings: Vec<_> = fs::read_dir(modules.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert!(!siblings.iter().any(|name| name.to_string_lossy().contains("slimmy")), "{siblings:?}");
    assert!(bench.engine.verify(&modules, &CancelToken::new()).unwrap().is_ok());
    bench.engine.restore(&modules, false, &NoProgress, &CancelToken::new()).unwrap();
    assert_eq!(bench.digest(&modules), content);
    assert!(bench.containers().is_empty());
}

/// Killed halfway through an in-place move: part of the files are only in the store, the
/// rest only in the set-aside original. Recovery finishes the move; nothing is lost.
#[test]
fn an_interrupted_move_in_place_is_completed() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let engine = &bench.engine;
    let uid = slimmy_platform::current_uid();
    let modules = bench.project("app", 2).join("node_modules");
    let before = bench.digest(&modules);
    let id = managed::new_id(&modules);
    let container = managed::create_container(&engine.layout, &engine.volumes(), uid, &modules, &id).unwrap();
    let sidecar = container.join("original");
    let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, &modules, &sidecar);
    journal.advance(&container, Stage::Draining).unwrap();
    fs::rename(&modules, &sidecar).unwrap();
    mount::create_placeholder(&modules).unwrap();
    let mut store = Store::create(&container.join(managed::STORE_DIR), StoreOptions::default()).unwrap();
    let mut entries = 0;
    let stopped = transfer::drain_tree(
        &mut store,
        &sidecar,
        &container.join("drain-times.json"),
        transfer::Batch { bytes: 1 << 20, files: 3 },
        &mut |_| Ok(()),
        &mut |_, _| {
            entries += 1;
            if entries == 10 { Err(Error::Cancelled) } else { Ok(()) }
        },
    );
    assert!(stopped.is_err());
    drop(store);
    assert!(fs::read_dir(&modules).is_err(), "meanwhile the path refuses access");

    let recovered = engine.recover();
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].1.as_ref().unwrap().outcome, "completed");
    assert_eq!(mount::state(&modules), MountState::Mounted);
    assert_eq!(bench.digest(&modules), before);
    assert!(!sidecar.exists());
    assert!(engine.recover().is_empty());
}

/// The set-aside original of a move in place deleted by hand halfway: what the store holds of
/// a directory its tools rebuild is a fragment, and both it and the placeholder go.
#[test]
fn a_move_in_place_whose_original_was_deleted_by_hand_is_dropped() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let engine = &bench.engine;
    let uid = slimmy_platform::current_uid();
    let modules = bench.project("app", 2).join("node_modules");
    let id = managed::new_id(&modules);
    let container = managed::create_container(&engine.layout, &engine.volumes(), uid, &modules, &id).unwrap();
    let sidecar = container.join("original");
    let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, &modules, &sidecar);
    journal.advance(&container, Stage::Draining).unwrap();
    fs::rename(&modules, &sidecar).unwrap();
    mount::create_placeholder(&modules).unwrap();
    let origin = managed::Origin::new(
        &id,
        &modules,
        slimmy_storage::backend::BackendId::SlimstoreFuse,
        Some("javascript.node-modules".into()),
        None,
        "zstd",
        3,
    );
    managed::write_json(&container.join(managed::ORIGIN_FILE), &origin).unwrap();
    let mut store = Store::create(&container.join(managed::STORE_DIR), StoreOptions::default()).unwrap();
    let mut entries = 0;
    let stopped = transfer::drain_tree(
        &mut store,
        &sidecar,
        &container.join("drain-times.json"),
        transfer::Batch { bytes: 1 << 20, files: 3 },
        &mut |_| Ok(()),
        &mut |_, _| {
            entries += 1;
            if entries == 10 { Err(Error::Cancelled) } else { Ok(()) }
        },
    );
    assert!(stopped.is_err());
    drop(store);

    // The container is never deleted while it still holds the original.
    assert!(sidecar.exists());
    fs::remove_dir_all(&sidecar).unwrap();
    let recovered = engine.recover();
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].1.as_ref().unwrap().outcome, "rolled-back");
    assert!(fs::symlink_metadata(&modules).is_err(), "neither placeholder nor fragment is left");
    assert!(bench.containers().is_empty() && engine.managed().is_empty());
    assert!(bench.home().join("app/package.json").exists());
}

#[test]
fn an_interrupted_restoration_is_rolled_back_or_completed() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::single();
    let engine = &bench.engine;
    let modules = bench.project("app", 1).join("node_modules");
    let before = bench.digest(&modules);
    bench.adopt(&modules).unwrap();
    let status = engine.managed().remove(0);
    let temp = modules.with_file_name(format!(".node_modules.slimmy-restore-{}", status.origin.id));

    // Killed while copying out: the store is still the only complete copy.
    engine.unmount(&modules).unwrap();
    fs::create_dir_all(temp.join("pkg-0")).unwrap();
    fs::write(temp.join("pkg-0/half.js"), b"half a fi").unwrap();
    let mut journal = Journal::new(Operation::Restore, Stage::Exporting, &status.origin.id, &modules, &temp);
    journal.advance(&status.location, Stage::Exporting).unwrap();
    assert_eq!(engine.recover()[0].1.as_ref().unwrap().outcome, "rolled-back");
    assert!(!temp.exists());
    assert!(engine.mount_all().iter().all(|(_, result)| result.is_ok()));
    assert_eq!(bench.digest(&modules), before);

    // Killed after the copy was verified, before it took the directory's place.
    engine.unmount(&modules).unwrap();
    let mut store = Store::open(&status.location.join(managed::STORE_DIR), StoreOptions::default()).unwrap();
    transfer::export_tree(&mut store, &temp, &mut |_, _| Ok(())).unwrap();
    store.close().unwrap();
    let mut journal = Journal::new(Operation::Restore, Stage::Exporting, &status.origin.id, &modules, &temp);
    journal.advance(&status.location, Stage::Replacing).unwrap();
    // A managed directory in this state is not mounted again by the daemon.
    assert!(engine.mount_all().iter().all(|(_, result)| matches!(result, Ok(MountState::NotMounted))));
    assert_eq!(mount::state(&modules), MountState::NotMounted);
    assert_eq!(engine.recover()[0].1.as_ref().unwrap().outcome, "completed");
    assert_eq!(bench.digest(&modules), before);
    assert!(!temp.exists() && !mount::is_placeholder(&modules));
    assert!(engine.managed().is_empty() && bench.containers().is_empty());

    // Killed after the move, before the store was deleted.
    bench.adopt(&modules).unwrap();
    let status = engine.managed().remove(0);
    let temp = modules.with_file_name(format!(".node_modules.slimmy-restore-{}", status.origin.id));
    engine.unmount(&modules).unwrap();
    let mut store = Store::open(&status.location.join(managed::STORE_DIR), StoreOptions::default()).unwrap();
    transfer::export_tree(&mut store, &temp, &mut |_, _| Ok(())).unwrap();
    store.close().unwrap();
    mount::remove_placeholder(&modules).unwrap();
    fs::rename(&temp, &modules).unwrap();
    let mut journal = Journal::new(Operation::Restore, Stage::Exporting, &status.origin.id, &modules, &temp);
    journal.advance(&status.location, Stage::Replacing).unwrap();
    assert_eq!(engine.recover()[0].1.as_ref().unwrap().outcome, "completed");
    assert_eq!(bench.digest(&modules), before);
    assert!(engine.managed().is_empty() && bench.containers().is_empty());
}

#[test]
fn a_plan_is_applied_and_its_estimate_holds() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let project = bench.project("shop", 48);
    let modules = project.join("node_modules");
    let small = bench.project("tiny", 1);
    let before = bench.digest(&modules);

    let report = bench.engine.scan(ScanMode::Custom, vec![bench.home()], &NoProgress, &CancelToken::new()).unwrap();
    assert!(report.completed);
    let target = report.targets().find(|t| t.path == modules).expect("node_modules found").clone();
    let plan = bench.engine.plan(&report, &PlanOptions::default());
    assert_eq!(plan.actions.len(), 1, "{plan:?}");
    assert_eq!(plan.actions[0].kind, ActionKind::AdoptIntoStore { path: modules.clone() });
    assert!(plan.skipped.iter().any(|s| s.path == small.join("node_modules") && s.reason == "not-worth-it"), "{:?}", plan.skipped);

    let applied = bench.engine.apply(&plan, Some(&report), None, &NoProgress, &CancelToken::new());
    assert_eq!(applied.results.len(), 1);
    assert_eq!(applied.results[0].outcome, Outcome::Done, "{applied:?}");
    assert_eq!(applied.freed_cleanup + applied.saved_dedup, 0);
    assert_eq!(bench.digest(&modules), before);
    assert_eq!(kinds(&bench.engine), [("adopt-into-store".to_string(), "done".to_string())]);

    // The promise made by the scan against what the disk says now.
    let (estimated, measured) = (target.estimate.compression as f64, applied.saved_compression as f64);
    eprintln!(
        "estimated {:.2} MiB, measured {:.2} MiB ({:+.1} %)",
        estimated / 1048576.0,
        measured / 1048576.0,
        (estimated / measured - 1.0) * 100.0
    );
    assert!((estimated / measured - 1.0).abs() < 0.10, "estimate {estimated} against {measured} measured");

    // A second scan sees it as managed, counts what it really occupies, and plans nothing.
    let again = bench.engine.scan(ScanMode::Custom, vec![bench.home()], &NoProgress, &CancelToken::new()).unwrap();
    let managed_target = again.targets().find(|t| t.path == modules).expect("still reported");
    assert!(managed_target.managed);
    assert_eq!(managed_target.estimate.compression, 0);
    assert!(managed_target.size.physical < target.size.physical / 2);
    assert!(bench.engine.plan(&again, &PlanOptions::default()).actions.is_empty());

    // A plan that went stale is not carried out: the manifest that proved what the directory
    // is has disappeared.
    let stale = bench.project("stale", 48);
    let report = bench.engine.scan(ScanMode::Custom, vec![stale.clone()], &NoProgress, &CancelToken::new()).unwrap();
    let plan = bench.engine.plan(&report, &PlanOptions::default());
    assert_eq!(plan.actions.len(), 1);
    fs::remove_file(stale.join("package.json")).unwrap();
    let applied = bench.engine.apply(&plan, Some(&report), None, &NoProgress, &CancelToken::new());
    assert_eq!(applied.results[0].outcome, Outcome::Skipped { reason: "changed".into() });
    assert_eq!(mount::state(&stale.join("node_modules")), MountState::NotMounted);

    // Cancelled before it starts: nothing is touched.
    fs::write(stale.join("package.json"), "{}").unwrap();
    let cancel = CancelToken::new();
    cancel.cancel();
    let applied = bench.engine.apply(&plan, Some(&report), None, &NoProgress, &cancel);
    assert_eq!(applied.results[0].outcome, Outcome::Cancelled);
}

#[test]
fn cleanup_deletes_only_what_is_proven_regenerable() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let engine = &bench.engine;
    let cancel = CancelToken::new();
    let refused = |result: Result<u64>| matches!(result, Err(Error::Refused(_)));
    let project = bench.project("app", 1);
    let modules = project.join("node_modules");

    // A name proves nothing; neither does a relative path or a link.
    let lookalike = bench.home().join("documents/node_modules");
    fs::create_dir_all(&lookalike).unwrap();
    fs::write(lookalike.join("thesis.tex"), b"years of work").unwrap();
    assert!(refused(engine.clean(&lookalike, &cancel)));
    assert!(refused(engine.clean(&project, &cancel)));
    assert!(refused(engine.clean(&project.join("index.js"), &cancel)));
    assert!(refused(engine.clean(Path::new("node_modules"), &cancel)));
    std::os::unix::fs::symlink(&project, bench.home().join("alias")).unwrap();
    assert!(refused(engine.clean(&bench.home().join("alias/node_modules"), &cancel)));
    assert!(lookalike.join("thesis.tex").exists() && modules.join("left-pad/lib/index.js").exists());

    // In use: not now.
    let mut holder = Command::new("sleep").arg("30").current_dir(&modules).spawn().unwrap();
    let busy = engine.clean(&modules, &cancel);
    holder.kill().unwrap();
    holder.wait().unwrap();
    assert!(matches!(busy, Err(Error::Busy(_))), "{busy:?}");

    // Files that also live elsewhere are not counted as freed, and survive there.
    let outside = bench.home().join("keep.js");
    fs::hard_link(modules.join("pkg-0/dist/chunk-0.js"), &outside).unwrap();
    let size = fingerprint(&modules, &cancel).unwrap();
    assert!(size.linked_outside > 0);
    let freed = engine.clean(&modules, &cancel).unwrap();
    assert_eq!(freed, size.physical - size.linked_outside);
    assert!(!modules.exists() && project.join("package.json").exists());
    assert_eq!(fs::metadata(&outside).unwrap().len(), 128 << 10);

    // A managed directory is cleaned by dropping its store.
    let other = bench.project("other", 2).join("node_modules");
    let report = engine.scan(ScanMode::Custom, vec![bench.home().join("other")], &NoProgress, &cancel).unwrap();
    assert!(report.targets().any(|t| t.path == other));
    engine.adopt(&other, &AdoptOptions { rule: Some("javascript/node-modules".into()), ..Default::default() }, &NoProgress, &cancel).unwrap();
    assert!(engine.clean(&other, &cancel).unwrap() > 0);
    assert!(!other.exists() && engine.managed().is_empty() && bench.containers().is_empty());
    assert!(bench.home().join("other/package.json").exists());

    // Adopted by hand, without an adapter vouching for it: never deleted.
    let manual = bench.project("manual", 1).join("node_modules");
    bench.adopt(&manual).unwrap();
    fs::remove_file(bench.home().join("manual/package.json")).unwrap();
    assert!(refused(engine.clean(&manual, &cancel)));
    assert_eq!(mount::state(&manual), MountState::Mounted);
}

#[test]
fn a_tool_cache_inside_a_target_is_measured_offered_and_removed_alone() {
    let bench = Bench::new();
    let engine = &bench.engine;
    let cancel = CancelToken::new();
    let refused = |result: Result<u64>| matches!(result, Err(Error::Refused(_)));
    let project = bench.home().join("crate");
    let target = project.join("target");
    fs::create_dir_all(&target).unwrap();
    fs::write(project.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
    fs::write(target.join("CACHEDIR.TAG"), "Signature: 8a477f597d28d172789f06886806bc55\n").unwrap();
    let mut seed = 7u64;
    let mut put = |dir: PathBuf, files: usize| {
        fs::create_dir_all(&dir).unwrap();
        for file in 0..files {
            fs::write(dir.join(format!("f{file}.bin")), source_text(&mut seed, 1 << 20)).unwrap();
        }
    };
    let debug = target.join("debug/incremental");
    let cross = target.join("x86_64-unknown-linux-gnu/release/incremental");
    put(debug.join("demo-1abc/s-xyz"), 40);
    put(cross.join("demo-2def"), 36);
    put(target.join("debug/deps"), 4);
    // The same name outside a target proves nothing.
    let lookalike = bench.home().join("notes/debug/incremental");
    put(lookalike.clone(), 1);

    let report = engine.scan(ScanMode::Custom, vec![bench.home()], &NoProgress, &cancel).unwrap();
    let found = report.targets().find(|t| t.path == target).expect("the target is found");
    let mut parts: Vec<&Path> = found.caches.iter().map(|c| c.path.as_path()).collect();
    parts.sort();
    assert_eq!(parts, [debug.as_path(), cross.as_path()]);
    assert!(found.caches.iter().all(|c| c.reclaimable >= 36 << 20 && c.files >= 36));

    // Offered only on request, one line per cache, never selected; the target, freshly
    // built, is not offered whole.
    let plan = engine.plan(&report, &PlanOptions { include_cleanup: true, ..Default::default() });
    let offered: Vec<&slimmy_core::plan::Action> = plan.actions.iter().filter(|a| a.reason == "rebuildable-cache").collect();
    assert_eq!(offered.len(), 2);
    assert!(offered.iter().all(|a| !a.selected && matches!(&a.kind, ActionKind::CleanDirectory { path } if path != &target)));
    assert!(engine.plan(&report, &PlanOptions::default()).actions.iter().all(|a| a.reason != "rebuildable-cache"));

    // Only a declared cache: not its neighbours, not a lookalike.
    assert!(refused(engine.clean(&target.join("debug/deps"), &cancel)));
    assert!(refused(engine.clean(&target.join("debug"), &cancel)));
    assert!(refused(engine.clean(&lookalike, &cancel)));
    assert!(engine.clean(&debug, &cancel).unwrap() >= 40 << 20);
    assert!(engine.clean(&cross, &cancel).unwrap() >= 36 << 20);
    assert!(!debug.exists() && !cross.exists());
    assert!(target.join("debug/deps/f0.bin").exists() && target.join("CACHEDIR.TAG").exists() && lookalike.join("f0.bin").exists());
}

#[test]
fn a_cache_is_pruned_by_the_command_its_rule_declares_and_what_it_freed_is_measured() {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = root.path().join("home");
    let cache = home.join("toolcache");
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join("MARK"), b"").unwrap();
    let mut seed = 3u64;
    fs::write(cache.join("used.bin"), source_text(&mut seed, 8 << 20)).unwrap();
    fs::write(cache.join("unused.bin"), source_text(&mut seed, 24 << 20)).unwrap();
    // The "tool" runs in the home directory, without a shell, as the rule spells it.
    let mut registry = Registry::builtin();
    registry
        .add_rules("[[adapter]]\nid='demo'\n[[adapter.global]]\nid='cache'\npaths=['~/toolcache']\nmarkers=['MARK']\nprune=['rm', '-f', 'toolcache/unused.bin']\n")
        .unwrap();
    let engine = Engine::with(Layout::under(&root.path().join("slimmy")), Config::default(), registry, Env::new(&home, Os::Linux)).unwrap();
    let cancel = CancelToken::new();

    let report = engine.scan(ScanMode::Quick, vec![home.clone()], &NoProgress, &cancel).unwrap();
    let found = report.targets().find(|t| t.path == cache).expect("the cache is found");
    assert!(found.prunable, "`rm` is on PATH");
    assert!(engine.plan(&report, &PlanOptions::default()).actions.iter().all(|a| a.kind.id() != "prune-cache"), "only on request");
    let mut plan = engine.plan(&report, &PlanOptions { include_cleanup: true, ..Default::default() });
    let prune = plan.actions.iter_mut().find(|a| a.kind.id() == "prune-cache").expect("offered");
    assert!(!prune.selected && prune.estimated_savings == 0, "never selected, no made-up estimate");
    plan.actions.iter_mut().for_each(|a| a.selected = a.kind.id() == "prune-cache");

    let applied = engine.apply(&plan, Some(&report), None, &NoProgress, &cancel);
    assert_eq!(applied.failed(), 0, "{:?}", applied.results);
    assert!(applied.freed_cleanup >= 24 << 20, "measured: {}", applied.freed_cleanup);
    assert!(cache.join("used.bin").exists() && !cache.join("unused.bin").exists());
}

#[test]
fn a_tool_setting_is_applied_to_one_key_and_undone_exactly() {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = root.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let engine =
        Engine::with(Layout::under(&root.path().join("slimmy")), Config::default(), Registry::builtin(), Env::new(&home, Os::Linux)).unwrap();
    let id = "javascript.yarn-global-cache";
    let rc = home.join(".yarnrc.yml");
    // Never anything outside the throwaway home.
    let offered = engine.tunings().into_iter().find(|t| t.id == id).expect("offered");
    assert_eq!(offered.file, rc);
    assert_eq!(offered.state, "available");

    let mine = "# mine\nnodeLinker: node-modules\nenableGlobalCache: false\n";
    fs::write(&rc, mine).unwrap();
    assert_eq!(engine.apply_tuning(id).unwrap().state, "applied");
    assert_eq!(fs::read_to_string(&rc).unwrap(), "# mine\nnodeLinker: node-modules\nenableGlobalCache: true\n");
    assert_eq!(engine.undo_tuning(id).unwrap().state, "available");
    assert_eq!(fs::read_to_string(&rc).unwrap(), mine);

    // Changed by the user after Slimmy set it: theirs, left alone by an undo.
    engine.apply_tuning(id).unwrap();
    fs::write(&rc, "enableGlobalCache: false # decided otherwise\n").unwrap();
    engine.undo_tuning(id).unwrap();
    assert_eq!(fs::read_to_string(&rc).unwrap(), "enableGlobalCache: false # decided otherwise\n");
    assert!(matches!(engine.undo_tuning(id), Err(Error::Refused(_))), "nothing left to undo");

    // Already the user's own choice: shown as such, nothing recorded.
    fs::write(&rc, "enableGlobalCache: true\n").unwrap();
    assert_eq!(engine.tunings().into_iter().find(|t| t.id == id).unwrap().state, "already");
}

#[test]
fn a_request_waits_for_the_mount_check_but_not_for_another_job() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let engine =
        Engine::with(Layout::under(&root.path().join("slimmy")), Config::default(), Registry::builtin(), Env::new(&home, Os::Linux)).unwrap();

    // The mount check can outlast the ordinary patience while it starts a helper. Its name goes
    // from the file a moment before the lock does, which must not look like another job.
    let check = engine.try_job_lock(slimmy_engine::MOUNT_CHECK).unwrap();
    let named = engine.layout.data_dir.join("jobs.lock");
    let releaser = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(4));
        fs::File::options().write(true).open(named).unwrap().set_len(0).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        drop(check);
    });
    let started = std::time::Instant::now();
    let lock = engine.job_lock("a request").expect("the request waits for the mount check");
    assert!(started.elapsed() >= Duration::from_secs(3));
    releaser.join().unwrap();

    // Another job is reported busy after a short wait.
    let started = std::time::Instant::now();
    match engine.job_lock("a second request") {
        Err(Error::Busy(message)) => assert!(message.contains("a request"), "{message}"),
        other => panic!("{other:?}"),
    }
    assert!(started.elapsed() < Duration::from_secs(10));
    drop(lock);
}

fn action(id: u32, kind: ActionKind) -> slimmy_core::plan::Action {
    slimmy_core::plan::Action {
        id,
        kind,
        reason: "test".into(),
        ecosystem: Some("javascript".into()),
        estimated_savings: 0,
        risk: slimmy_core::plan::Risk::Low,
        reversibility: slimmy_core::plan::Reversibility::Irreversible,
        selected: true,
    }
}

fn plan_of(actions: Vec<slimmy_core::plan::Action>) -> slimmy_core::plan::Plan {
    slimmy_core::plan::Plan { id: "test".into(), created_at: 0, actions, skipped: Vec::new(), migration: None }
}

/// A directory that holds something its user cannot empty is neither moved nor deleted: both
/// would stop halfway. Giving its content back to the user makes both possible again.
#[test]
fn a_move_that_could_not_finish_is_refused_before_anything_moves() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let engine = &bench.engine;
    let cancel = CancelToken::new();
    let modules = bench.project("app", 24).join("node_modules");
    let closed = modules.join("left-pad/closed");
    fs::create_dir_all(&closed).unwrap();
    fs::write(closed.join("file.js"), b"x").unwrap();
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();

    for migration in [Migration::InPlace, Migration::Copy] {
        let options = AdoptOptions { migration: Some(migration), ..AdoptOptions::default() };
        let refused = engine.adopt(&modules, &options, &NoProgress, &cancel);
        assert!(matches!(refused, Err(Error::PermissionDenied(_))), "{migration:?}: {refused:?}");
        assert!(!mount::is_placeholder(&modules) && modules.join("left-pad/lib/index.js").exists());
        assert!(bench.containers().is_empty());
    }
    assert!(matches!(engine.clean(&modules, &cancel), Err(Error::PermissionDenied(_))));
    assert!(modules.join("left-pad/lib/index.js").exists());

    // The scan says so, and the plan offers the fix before anything else.
    let report = engine.scan(ScanMode::Custom, vec![bench.home()], &NoProgress, &cancel).unwrap();
    let target = report.targets().find(|t| t.path == modules).expect("found");
    assert_eq!(target.blocked.as_ref().map(|b| (b.path.clone(), b.owner)), Some((closed.clone(), None)));
    let plan = engine.plan(&report, &PlanOptions { include_cleanup: true, ..PlanOptions::default() });
    let fix = plan.actions.iter().find(|a| a.kind == ActionKind::FixAccess { path: modules.clone() }).expect("fix offered");
    assert!(!fix.selected);
    assert!(plan.actions.iter().all(|a| !a.selected), "nothing runs before the fix: {plan:?}");

    // Ticked alone, what follows it waits; with the fix, it runs.
    let mut plan = plan;
    for a in &mut plan.actions {
        a.selected = matches!(a.kind, ActionKind::AdoptIntoStore { .. });
    }
    let applied = engine.apply(&plan, Some(&report), None, &NoProgress, &cancel);
    assert_eq!(applied.results[0].outcome, Outcome::Skipped { reason: "unmovable".into() }, "{applied:?}");
    for a in &mut plan.actions {
        a.selected = matches!(a.kind, ActionKind::AdoptIntoStore { .. } | ActionKind::FixAccess { .. });
    }
    let applied = engine.apply(&plan, Some(&report), None, &NoProgress, &cancel);
    assert!(applied.results.iter().all(|r| r.outcome == Outcome::Done), "{applied:?}");
    assert_eq!(mount::state(&modules), MountState::Mounted);
    assert_eq!(fs::read(modules.join("left-pad/closed/file.js")).unwrap(), b"x");
}

/// Counts the privileged commands instead of running them.
#[derive(Default)]
struct CountingElevate(std::sync::Mutex<Vec<Vec<PathBuf>>>);

impl slimmy_engine::Elevate for CountingElevate {
    fn chown_trees(&self, paths: &[PathBuf], _: u32, _: u32) -> slimmy_core::Result<()> {
        self.0.lock().unwrap().push(paths.to_vec());
        Ok(())
    }

    fn trim(&self, _: bool) -> slimmy_core::Result<()> {
        Ok(())
    }
}

/// Several directories are given back in one run; the administrator is not asked when every
/// obstacle is a directory of the user's.
#[test]
fn several_directories_are_given_back_together() {
    let mut bench = Bench::new();
    let calls = std::sync::Arc::new(CountingElevate::default());
    bench.engine.elevate = calls.clone();
    let engine = &bench.engine;
    let cancel = CancelToken::new();
    let mut actions = Vec::new();
    for name in ["one", "two"] {
        let modules = bench.project(name, 1).join("node_modules");
        let closed = modules.join("left-pad/closed");
        fs::create_dir_all(&closed).unwrap();
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
        actions.push(action(actions.len() as u32, ActionKind::FixAccess { path: modules }));
    }
    let applied = engine.apply(&plan_of(actions), None, None, &NoProgress, &cancel);
    assert!(applied.results.iter().all(|r| r.outcome == Outcome::Done), "{applied:?}");
    assert_eq!((applied.fixed(), applied.fixed_with_password), (2, 0));
    assert!(calls.0.lock().unwrap().is_empty(), "no password for the user's own directories");
    assert_eq!(applied.saved_compression + applied.freed_cleanup, 0);
}

/// The bug this guards against: a deletion ran on a directory whose move had stopped halfway,
/// and removed the store that held part of its files.
#[test]
fn a_deletion_never_removes_a_store_in_the_middle_of_a_move() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let engine = &bench.engine;
    let uid = slimmy_platform::current_uid();
    let modules = bench.project("app", 2).join("node_modules");
    let before = bench.digest(&modules);
    let id = managed::new_id(&modules);
    let container = managed::create_container(&engine.layout, &engine.volumes(), uid, &modules, &id).unwrap();
    let sidecar = container.join("original");
    let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, &modules, &sidecar);
    journal.advance(&container, Stage::Draining).unwrap();
    fs::rename(&modules, &sidecar).unwrap();
    mount::create_placeholder(&modules).unwrap();
    let origin = managed::Origin::new(
        &id,
        &modules,
        slimmy_storage::backend::BackendId::SlimstoreFuse,
        Some("javascript.node-modules".into()),
        None,
        "zstd",
        3,
    );
    managed::write_json(&container.join(managed::ORIGIN_FILE), &origin).unwrap();
    let mut store = Store::create(&container.join(managed::STORE_DIR), StoreOptions::default()).unwrap();
    let mut entries = 0;
    let stopped = transfer::drain_tree(
        &mut store,
        &sidecar,
        &container.join("drain-times.json"),
        transfer::Batch { bytes: 1 << 20, files: 3 },
        &mut |_| Ok(()),
        &mut |_, _| {
            entries += 1;
            if entries == 10 { Err(Error::Cancelled) } else { Ok(()) }
        },
    );
    assert!(stopped.is_err());
    drop(store);

    let refused = engine.clean(&modules, &CancelToken::new());
    assert!(matches!(refused, Err(Error::Busy(_))), "{refused:?}");
    assert!(container.join(managed::STORE_DIR).exists() && sidecar.exists());

    assert_eq!(engine.recover()[0].1.as_ref().unwrap().outcome, "completed");
    assert_eq!(bench.digest(&modules), before);
}

/// A set-aside original whose container lost everything else (journal, origin, store) goes
/// back where it came from: found through the path its container recorded, or else through
/// the placeholder sealed at the same moment at a path an adoption failed on.
#[test]
fn an_original_left_without_its_journal_is_put_back() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let engine = &bench.engine;
    let uid = slimmy_platform::current_uid();
    let orphan = |modules: &Path, forget_path: bool| {
        let id = managed::new_id(modules);
        let container = managed::create_container(&engine.layout, &engine.volumes(), uid, modules, &id).unwrap();
        if forget_path {
            fs::remove_file(container.join(managed::TARGET_FILE)).unwrap();
        }
        fs::rename(modules, container.join("original")).unwrap();
        mount::create_placeholder(modules).unwrap();
        fs::write(container.join("drain-times.json"), b"[]").unwrap();
        container
    };

    let recorded = bench.project("recorded", 1).join("node_modules");
    let content = bench.digest(&recorded);
    let container = orphan(&recorded, false);
    let recovered = engine.recover();
    assert_eq!(recovered.len(), 1, "{recovered:?}");
    assert_eq!(recovered[0].1.as_ref().unwrap().outcome, "returned-incomplete");
    assert_eq!(bench.digest(&recorded), content);
    assert!(!container.exists());

    // No record of the path: the failed adoption and the moment the placeholder was sealed.
    let paired = bench.project("paired", 1).join("node_modules");
    let closed = paired.join("closed");
    fs::create_dir_all(&closed).unwrap();
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(bench.adopt(&paired).is_err(), "an adoption fails on it first");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).unwrap();
    let content = bench.digest(&paired);
    let container = orphan(&paired, true);
    let recovered = engine.recover();
    assert_eq!(recovered.len(), 1, "{recovered:?}");
    assert_eq!(recovered[0].0, paired);
    assert_eq!(bench.digest(&paired), content);
    assert!(!container.exists());

    // Nothing to pair it with: kept where it is, and said so.
    let lost = bench.project("lost", 1).join("node_modules");
    let container = orphan(&lost, true);
    fs::remove_dir(&lost).unwrap_or_else(|_| mount::remove_placeholder(&lost).unwrap());
    let recovered = engine.recover();
    assert!(recovered[0].1.is_err());
    assert!(container.join("original/left-pad/lib/index.js").exists());
}

/// A directory the user chose to delete is not compressed first.
#[test]
fn a_directory_chosen_for_deletion_is_not_compressed_first() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let modules = bench.project("app", 1).join("node_modules");
    let plan = plan_of(vec![
        action(1, ActionKind::AdoptIntoStore { path: modules.clone() }),
        action(2, ActionKind::CleanDirectory { path: modules.join(".cache") }),
        action(3, ActionKind::CleanDirectory { path: modules.clone() }),
    ]);
    let applied = bench.engine.apply(&plan, None, None, &NoProgress, &CancelToken::new());
    let outcomes: Vec<_> = applied.results.iter().map(|r| r.outcome.clone()).collect();
    assert_eq!(
        outcomes,
        [Outcome::Skipped { reason: "deleted-instead".into() }, Outcome::Skipped { reason: "deleted-instead".into() }, Outcome::Done]
    );
    assert!(!modules.exists() && bench.containers().is_empty());
}

/// A Git repository at `home/<name>` and a linked worktree of it at `home/<name>-feature`, each
/// with the same `node_modules` (and a few files of its own).
fn worktrees(bench: &Bench, name: &str) -> (PathBuf, PathBuf) {
    let main = bench.project(name, 4);
    fs::create_dir_all(main.join(".git/worktrees/feature")).unwrap();
    fs::write(main.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let feature = bench.home().join(format!("{name}-feature"));
    fs::create_dir_all(&feature).unwrap();
    let status = Command::new("cp").arg("-a").arg(main.join("node_modules")).arg(feature.join("node_modules")).status().unwrap();
    assert!(status.success());
    fs::write(feature.join(".git"), format!("gitdir: {}\n", main.join(".git/worktrees/feature").display())).unwrap();
    fs::write(feature.join("package.json"), "{\"name\":\"demo\"}").unwrap();
    fs::write(feature.join("node_modules/only-feature.js"), "feature\n").unwrap();
    (main.join("node_modules"), feature.join("node_modules"))
}

fn groups(bench: &Bench) -> Vec<(PathBuf, managed::GroupRecord)> {
    managed::groups(&bench.engine.layout, &bench.engine.volumes(), slimmy_platform::current_uid())
}

#[test]
fn discarding_a_missing_worktree_member_preserves_other_members() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let (main, feature) = worktrees(&bench, "shop");
    let feature_content = bench.digest(&feature);
    bench.adopt(&main).unwrap();
    bench.adopt(&feature).unwrap();
    bench.engine.unmount(&main).unwrap();
    mount::remove_placeholder(&main).unwrap();

    bench.engine.discard_detached_store(&main, |_| true).unwrap();
    let managed = bench.engine.managed_brief();
    assert_eq!(managed.len(), 1);
    assert_eq!(managed[0].origin.path, feature);
    assert_eq!(bench.digest(&feature), feature_content);
    assert_eq!(mount::state(&feature), MountState::Mounted);
}

#[test]
fn the_worktrees_of_a_repository_share_one_store_and_come_and_go_independently() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let (main, feature) = worktrees(&bench, "shop");
    let (main_content, feature_content) = (bench.digest(&main), bench.digest(&feature));

    let first = bench.adopt(&main).unwrap();
    let second = bench.adopt(&feature).unwrap();
    assert_eq!(mount::state(&main), MountState::Mounted);
    assert_eq!(mount::state(&feature), MountState::Mounted);
    assert_eq!(bench.digest(&main), main_content);
    assert_eq!(bench.digest(&feature), feature_content);
    // One store for both; what the second one adds is what it does not have in common.
    let all = groups(&bench);
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].1.relative, Path::new("node_modules"));
    assert!(second.physical_after * 4 < first.physical_after, "{first:?} {second:?}");
    let status = bench.engine.managed();
    assert_eq!(status.len(), 2);
    assert!(status.iter().all(|m| m.state == "mounted" && m.origin.group.as_deref() == Some(all[0].1.id.as_str())), "{status:?}");
    let total: u64 = status.iter().map(|m| m.disk_bytes).sum();
    let store = fingerprint(&all[0].0.join("store"), &CancelToken::new()).unwrap().physical;
    assert!(total.abs_diff(store) <= 2, "the shared store is counted once: {total} vs {store}");

    // Maintenance reaches the store through the process serving it: nothing is unmounted.
    assert!(bench.engine.verify(&main, &CancelToken::new()).unwrap().is_ok());
    assert!(bench.engine.store_stats(&feature).unwrap().files > 0);
    bench.engine.compact(&main, None, &NoProgress, &CancelToken::new()).unwrap();
    assert_eq!(mount::state(&feature), MountState::Mounted);

    // One worktree is restored while the other is in use; it keeps its files.
    fs::write(feature.join("written-while-mounted.js"), "x\n").unwrap();
    let feature_live = bench.digest(&feature);
    let held = fs::File::open(feature.join("only-feature.js")).unwrap();
    bench.engine.restore(&main, false, &NoProgress, &CancelToken::new()).unwrap();
    drop(held);
    assert_eq!(mount::state(&main), MountState::NotMounted);
    assert!(!mount::is_placeholder(&main));
    assert_eq!(bench.digest(&main), main_content);
    assert_eq!(mount::state(&feature), MountState::Mounted);
    assert_eq!(bench.digest(&feature), feature_live);

    // The process dies: the mount goes stale and comes back with the store intact.
    let killed = Command::new("pkill").args(["-KILL", "-f", &format!("slimmy-fs serve {}", all[0].0.join("store").display())]).status().unwrap();
    assert!(killed.success());
    for _ in 0..100 {
        if mount::state(&feature) == MountState::Stale {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(mount::state(&feature), MountState::Stale);
    let remounted = bench.engine.mount_all();
    assert!(matches!(remounted.as_slice(), [(_, Ok(MountState::Mounted))]), "{remounted:?}");
    assert_eq!(bench.digest(&feature), feature_live);

    // The main worktree joins again; then both leave and nothing remains.
    bench.adopt(&main).unwrap();
    assert_eq!(groups(&bench).len(), 1);
    bench.engine.restore(&main, false, &NoProgress, &CancelToken::new()).unwrap();
    bench.engine.restore(&feature, false, &NoProgress, &CancelToken::new()).unwrap();
    assert_eq!(bench.digest(&main), main_content);
    assert_eq!(bench.digest(&feature), feature_live);
    assert!(bench.engine.managed().is_empty());
    assert!(groups(&bench).is_empty());
    assert!(bench.containers().is_empty());
}

#[test]
fn relocating_an_interrupted_shared_adoption_finishes_the_move_at_the_new_path() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let (main, feature) = worktrees(&bench, "mill");
    let feature_content = bench.digest(&feature);
    bench.adopt(&main).unwrap();
    let main_content = bench.digest(&main);
    let (group, record) = groups(&bench).pop().unwrap();
    let id = "00ff00ff00ff00ff";
    let member = managed::create_member_dir(&group, id, &feature).unwrap();
    let mut origin = managed::Origin::new(id, &feature, slimmy_storage::backend::BackendId::SlimstoreFuse, None, None, &record.codec, record.level);
    origin.group = Some(record.id);
    managed::write_json(&member.join(managed::ORIGIN_FILE), &origin).unwrap();
    let backup = member.join("original");
    let mut journal = Journal::new(Operation::Adopt, Stage::Draining, id, &feature, &backup);
    journal.advance(&member, Stage::Draining).unwrap();
    fs::rename(&feature, &backup).unwrap();

    let new = feature.with_file_name("relocated");
    assert!(matches!(bench.engine.discard_detached_store(&feature, |_| false), Err(Error::Cancelled)));
    bench.engine.relocate_store(&feature, &new).unwrap();
    assert_eq!(mount::state(&new), MountState::Mounted);
    assert_eq!(bench.digest(&new), feature_content);
    assert_eq!(bench.digest(&main), main_content);
    assert!(!backup.exists());
    assert!(!member.join(managed::JOURNAL_FILE).exists());
}

#[test]
fn an_interrupted_move_into_a_shared_store_is_finished_or_undone() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let (main, feature) = worktrees(&bench, "mill");
    let feature_content = bench.digest(&feature);
    bench.adopt(&main).unwrap();
    let main_live = bench.digest(&main);

    // In place, interrupted: the move is finished at the next start, while the other
    // worktree stays mounted throughout.
    // A crash in the middle cannot be produced from inside the process; the journal is written
    // by hand instead, the way the move leaves it: original set aside, placeholder at the path.
    let group = groups(&bench).pop().unwrap().0;
    let id = "00ff00ff00ff00ff";
    let member = managed::create_member_dir(&group, id, &feature).unwrap();
    let mut journal = Journal::new(Operation::Adopt, Stage::Draining, id, &feature, &member.join("original"));
    journal.advance(&member, Stage::Draining).unwrap();
    fs::rename(&feature, member.join("original")).unwrap();
    mount::create_placeholder(&feature).unwrap();
    let recovered = bench.engine.recover();
    assert_eq!(recovered.len(), 1, "{recovered:?}");
    assert_eq!(recovered[0].1.as_ref().unwrap().outcome, "completed");
    assert_eq!(mount::state(&feature), MountState::Mounted);
    assert_eq!(bench.digest(&feature), feature_content);
    assert_eq!(bench.digest(&main), main_live);
    assert!(!member.join("original").exists());

    // Copying, stopped before the switch: undone, the original never moved.
    bench.engine.restore(&feature, false, &NoProgress, &CancelToken::new()).unwrap();
    let id = "11ee11ee11ee11ee";
    let member = managed::create_member_dir(&group, id, &feature).unwrap();
    let mut journal = Journal::new(Operation::Adopt, Stage::Importing, id, &feature, &member.join("original"));
    journal.advance(&member, Stage::Importing).unwrap();
    let recovered = bench.engine.recover();
    assert_eq!(recovered[0].1.as_ref().unwrap().outcome, "rolled-back");
    assert!(!member.exists());
    assert_eq!(bench.digest(&feature), feature_content);
    assert_eq!(mount::state(&main), MountState::Mounted);
    bench.engine.restore(&main, false, &NoProgress, &CancelToken::new()).unwrap();
    assert!(groups(&bench).is_empty());
}

/// Sets the access and modification times of `path` to `days` ago.
fn age(path: &Path, days: u64) {
    let time = std::time::SystemTime::now() - Duration::from_secs(days * 86_400);
    let file = fs::File::open(path).unwrap();
    file.set_times(fs::FileTimes::new().set_accessed(time).set_modified(time)).unwrap();
}

#[test]
fn old_builds_that_newer_ones_replaced_are_deleted_on_request_and_nothing_else() {
    let bench = Bench::single();
    let project = bench.home().join("app");
    fs::create_dir_all(project.join("src")).unwrap();
    fs::write(project.join("Cargo.toml"), "[package]\nname = \"app\"\n").unwrap();
    let target = project.join("target");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("CACHEDIR.TAG"), "Signature: 8a477f597d28d172789f06886806bc55\n").unwrap();
    let build = |package: &str, hash: &str, days: u64| {
        let dir = target.join("debug/build").join(package).join(hash);
        fs::create_dir_all(dir.join("out")).unwrap();
        fs::write(dir.join("out/lib.rlib"), source_text(&mut 7, 20 << 20)).unwrap();
        for path in [dir.join("out/lib.rlib"), dir.join("out"), dir.clone()] {
            age(&path, days);
        }
        dir
    };
    let old = build("serde", "0123456789abcdef", 30);
    let current = build("serde", "fedcba9876543210", 1);
    let only = build("syn", "1111111111111111", 30);

    let report = bench.engine.scan(ScanMode::Custom, vec![bench.home()], &NoProgress, &CancelToken::new()).unwrap();
    let found = report.targets().find(|t| t.path == target).expect("target found");
    assert_eq!(found.stale_variants.map(|s| s.count), Some(1), "{found:?}");
    let mut plan = bench.engine.plan(&report, &PlanOptions { include_cleanup: true, ..Default::default() });
    let offered = plan.actions.iter().find(|a| a.kind == ActionKind::CleanVariants { path: target.clone() }).expect("offered");
    assert!(!offered.selected && offered.reason == "superseded-builds");
    // Since the scan, the old build was used again: it stays.
    age(&old.join("out/lib.rlib"), 0);
    for action in &mut plan.actions {
        action.selected = action.kind == ActionKind::CleanVariants { path: target.clone() };
    }
    let applied = bench.engine.apply(&plan, Some(&report), None, &NoProgress, &CancelToken::new());
    assert_eq!(applied.results[0].outcome, Outcome::Done, "{applied:?}");
    assert!(old.exists(), "used again since the scan");

    age(&old.join("out/lib.rlib"), 30);
    let applied = bench.engine.apply(&plan, Some(&report), None, &NoProgress, &CancelToken::new());
    assert_eq!(applied.results[0].outcome, Outcome::Done, "{applied:?}");
    assert!(!old.exists() && current.join("out/lib.rlib").exists() && only.exists());
    assert!(applied.freed_cleanup >= 20 << 20, "{applied:?}");
}

#[test]
fn savings_follow_what_the_folders_hold_now() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let lone = bench.project("lone", 4).join("node_modules");
    let (main, feature) = worktrees(&bench, "shop");
    for path in [&lone, &main, &feature] {
        bench.adopt(path).unwrap();
    }
    let size = |path: &Path| fingerprint(path, &CancelToken::new()).unwrap().logical;
    let status = |path: &Path| bench.engine.managed().into_iter().find(|m| m.origin.path == path).unwrap();
    // The process of a store takes requests an instant after it is mounted.
    for _ in 0..100 {
        if status(&lone).content_bytes.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    for path in [&lone, &main, &feature] {
        assert_eq!(status(path).content_bytes, Some(size(path)), "{}", path.display());
    }
    let before = CurrentSavings::of(&bench.engine.managed());
    assert!(before.gain_bytes > 0 && (before.measured, before.unknown) == (3, 0), "{before:?}");

    // Written over and over, then deleted: the store ends up bigger than what it holds.
    let mut seed = 7;
    for _ in 0..3 {
        fs::write(lone.join("big.bin"), source_text(&mut seed, 4 << 20)).unwrap();
        fs::File::open(lone.join("big.bin")).unwrap().sync_all().unwrap();
    }
    fs::remove_file(lone.join("big.bin")).unwrap();
    for entry in fs::read_dir(&lone).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("pkg-")) {
        fs::remove_dir_all(entry.path()).unwrap();
    }
    let now = status(&lone);
    assert_eq!(now.content_bytes, Some(size(&lone)));
    assert!(now.waste_bytes.unwrap() > 1 << 20 && now.disk_bytes > now.content_bytes.unwrap(), "{now:?}");
    assert!(CurrentSavings::of(std::slice::from_ref(&now)).gain_bytes < 0);

    // Only the worktree that changed changes.
    fs::remove_file(feature.join("only-feature.js")).unwrap();
    assert_eq!(status(&feature).content_bytes, Some(size(&feature)));
    assert_eq!(status(&main).content_bytes, Some(size(&main)));

    bench.engine.compact(&lone, Some(1), &NoProgress, &CancelToken::new()).unwrap();
    let after = status(&lone);
    assert!(after.disk_bytes < now.disk_bytes && after.waste_bytes < now.waste_bytes, "{after:?}");

    // Not mounted: unknown, and said so rather than guessed.
    bench.engine.unmount(&lone).unwrap();
    assert_eq!(status(&lone).content_bytes, None);
    let partial = CurrentSavings::of(&bench.engine.managed());
    assert_eq!((partial.measured, partial.unknown), (2, 1));
}

#[test]
fn writes_through_the_mounts_are_followed() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let lone = bench.project("lone", 2);
    let (main, feature) = worktrees(&bench, "shop");
    for path in [&lone, &main, &feature] {
        bench.adopt(path).unwrap();
    }
    const DAY: i64 = 86_400;
    let noted = |path: &Path, day: i64| {
        let all: serde_json::Value = serde_json::from_str(&bench.engine.setting("writes").unwrap()).unwrap();
        all[path.to_str().unwrap()]["days"][day.to_string()].as_u64().unwrap_or(0)
    };
    bench.engine.sample_writes(100 * DAY).unwrap();
    for (path, mib) in [(&lone, 3), (&feature, 2)] {
        for _ in 0..mib {
            fs::write(path.join("out.bin"), vec![7u8; 1 << 20]).unwrap();
        }
    }
    bench.engine.sample_writes(101 * DAY).unwrap();
    assert_eq!((noted(&lone, 101), noted(&feature, 101), noted(&main, 101)), (3 << 20, 2 << 20, 0));
    // Reading is not writing, and a new mount starts from nothing.
    bench.digest(&lone);
    bench.engine.unmount(&lone).unwrap();
    bench.engine.mount_all();
    fs::write(lone.join("out.bin"), vec![8u8; 1 << 20]).unwrap();
    bench.engine.sample_writes(102 * DAY).unwrap();
    assert_eq!((noted(&lone, 102), noted(&feature, 102)), (1 << 20, 0));
    assert!(bench.engine.rewritten(110 * DAY).is_empty(), "far too little to matter");
}

#[test]
fn folders_left_alone_are_skipped_by_automatic_work_only() {
    let mut config = Config::default();
    config.automation.enabled = true;
    let mut bench = Bench::with_config(config);
    let modules = bench.project("shop", 4).join("node_modules");
    bench.engine.config.automation.approved_paths = vec![bench.home()];
    bench.engine.leave_alone(&modules).unwrap();
    bench.engine.config = Config::load_from(&bench.engine.layout.config_file).unwrap();
    let report = bench.engine.scan(ScanMode::Custom, vec![bench.home()], &NoProgress, &CancelToken::new()).unwrap();
    let reasons = |automatic: bool| {
        let plan = bench.engine.plan(&report, &PlanOptions { automatic, ..Default::default() });
        plan.skipped.iter().filter(|s| s.path == modules).map(|s| s.reason.clone()).collect::<Vec<_>>()
    };
    assert_eq!(reasons(true), ["left-alone"]);
    assert!(reasons(false).iter().all(|reason| reason != "left-alone"));
}

/// A folder adopted, unmounted, and made again by a tool since.
fn recreate(bench: &Bench, path: &Path) {
    bench.engine.unmount(path).unwrap();
    mount::remove_placeholder(path).unwrap();
    fs::create_dir(path).unwrap();
    fs::write(path.join("new.js"), b"made again").unwrap();
}

/// As an adoption leaves it when it stops after setting the original directory aside.
fn interrupt_adoption(bench: &Bench, group: &Path, record: &managed::GroupRecord, path: &Path) -> PathBuf {
    let id = "00ff00ff00ff00ff";
    let member = managed::create_member_dir(group, id, path).unwrap();
    let mut origin = managed::Origin::new(id, path, slimmy_storage::backend::BackendId::SlimstoreFuse, None, None, &record.codec, record.level);
    origin.group = Some(record.id.clone());
    origin.logical_bytes = fingerprint(path, &CancelToken::new()).unwrap().logical;
    managed::write_json(&member.join(managed::ORIGIN_FILE), &origin).unwrap();
    let backup = member.join("original");
    Journal::new(Operation::Adopt, Stage::Draining, id, path, &backup).advance(&member, Stage::Draining).unwrap();
    fs::rename(path, &backup).unwrap();
    assert_eq!(bench.engine.managed_brief().len(), 2);
    member
}

fn refusal(result: Result<(), Error>) -> String {
    match result {
        Err(Error::Refused(why)) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_old_copy_of_a_recreated_folder_can_be_deleted_without_touching_the_folder() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let (main, feature) = worktrees(&bench, "shop");
    let lone = bench.project("lone", 1).join("node_modules");
    for path in [&main, &feature, &lone] {
        bench.adopt(path).unwrap();
    }
    let main_content = bench.digest(&main);
    let engine = &bench.engine;

    // Each refusal says what to do instead.
    assert!(refusal(engine.discard_detached_store(&lone, |_| true)).contains("slimmy projects restore"));
    engine.unmount(&lone).unwrap();
    assert!(refusal(engine.discard_detached_store(&lone, |_| true)).contains("slimmy repair"));
    engine.mount_all();

    for path in [&feature, &lone] {
        recreate(&bench, path);
        let entry = engine.detached_stores(&[]).into_iter().find(|entry| entry.path == **path).unwrap();
        assert!(entry.state == "occupied" && entry.can_discard && entry.can_relocate && entry.can_set_aside && !entry.unfinished, "{entry:?}");
        assert!(entry.disk_bytes > 0);
        assert!(matches!(engine.discard_detached_store(path, |_| false), Err(Error::Cancelled)));
        engine.discard_detached_store(path, |m| m.origin.path == **path).unwrap();
        assert_eq!(fs::read(path.join("new.js")).unwrap(), b"made again");
        assert_eq!(fs::read_dir(path).unwrap().count(), 1);
    }
    assert!(engine.detached_stores(&[]).is_empty());
    assert_eq!(engine.managed_brief().len(), 1);
    assert_eq!(mount::state(&main), MountState::Mounted);
    assert_eq!(bench.digest(&main), main_content);
}

#[test]
fn an_old_copy_can_be_restored_to_another_folder() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let (main, feature) = worktrees(&bench, "shop");
    let interrupted_content = bench.digest(&feature);
    bench.adopt(&main).unwrap();
    let main_content = bench.digest(&main);
    let (group, record) = groups(&bench).pop().unwrap();
    let member = interrupt_adoption(&bench, &group, &record, &feature);
    fs::create_dir(&feature).unwrap();
    fs::write(feature.join("new.js"), b"made again").unwrap();
    recreate(&bench, &main);

    let elsewhere = |name: &str| bench.home().join(name);
    let restore = |old: &Path, new: &Path| bench.engine.restore_elsewhere(old, new, &NoProgress, &CancelToken::new());
    assert!(matches!(restore(&main, &feature), Err(Error::Refused(_))), "an existing folder is never a destination");
    restore(&main, &elsewhere("old-main")).unwrap();
    restore(&feature, &elsewhere("old-feature")).unwrap();
    assert_eq!(bench.digest(&elsewhere("old-main")), main_content);
    assert_eq!(bench.digest(&elsewhere("old-feature")), interrupted_content);
    for path in [&main, &feature] {
        assert_eq!(fs::read(path.join("new.js")).unwrap(), b"made again");
    }
    assert!(!member.exists());
    assert!(bench.engine.managed_brief().is_empty());
}

#[test]
fn an_adoption_that_cannot_finish_is_reported_once_and_can_be_abandoned() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let (main, feature) = worktrees(&bench, "shop");
    bench.adopt(&main).unwrap();
    let main_content = bench.digest(&main);
    let (group, record) = groups(&bench).pop().unwrap();
    let member = interrupt_adoption(&bench, &group, &record, &feature);
    fs::create_dir(&feature).unwrap();
    fs::write(feature.join("new.js"), b"made again").unwrap();

    for _ in 0..3 {
        assert!(bench.engine.recover().iter().all(|(_, result)| result.is_err()));
    }
    assert_eq!(kinds(&bench.engine).iter().filter(|(kind, _)| kind == "repair").count(), 1);
    let entry = bench.engine.detached_stores(&[]).remove(0);
    assert!(entry.state == "interrupted" && entry.unfinished && entry.can_discard, "{entry:?}");
    assert_eq!(entry.original, Some(member.join("original")));
    bench.engine.discard_detached_store(&feature, |_| true).unwrap();
    assert!(!member.exists());
    assert_eq!(fs::read(feature.join("new.js")).unwrap(), b"made again");
    assert_eq!(bench.digest(&main), main_content);
}

#[test]
fn what_is_in_the_way_is_renamed_and_the_folder_served_again() {
    if !fuse_available() {
        return;
    }
    let bench = Bench::new();
    let (main, feature) = worktrees(&bench, "shop");
    let lone = bench.project("lone", 1).join("node_modules");
    for path in [&main, &feature, &lone] {
        bench.adopt(path).unwrap();
        let content = bench.digest(path);
        assert!(bench.engine.set_aside(path).is_err(), "in service");
        bench.engine.unmount(path).unwrap();
        assert!(matches!(bench.engine.set_aside(path), Err(Error::Refused(_))), "an empty mount point is not in the way");
        // Something was written in the sealed mount point.
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(path.join("stray"), b"stray").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
        assert!(bench.engine.mount_within(std::slice::from_ref(path)).iter().all(|(_, result)| result.is_err()));
        assert!(bench.engine.detached_stores(&[]).iter().any(|entry| entry.path == *path && entry.can_set_aside && !entry.can_discard));
        assert!(mount::is_placeholder(path), "still sealed after looking");
        let aside = bench.engine.set_aside(path).unwrap();
        assert_eq!(aside, path.with_file_name("node_modules.set-aside"));
        assert_eq!(fs::read(aside.join("stray")).unwrap(), b"stray");
        assert_eq!((mount::state(path), bench.digest(path)), (MountState::Mounted, content));

        // The folder was made again.
        recreate(&bench, path);
        let aside = bench.engine.set_aside(path).unwrap();
        assert_eq!(aside, path.with_file_name("node_modules.set-aside-2"));
        assert_eq!(fs::read(aside.join("new.js")).unwrap(), b"made again");
        assert_eq!(bench.digest(path), content);
    }
}

#[test]
fn a_moved_mount_point_is_found_without_reading_dependencies() {
    if !fuse_available() {
        return;
    }
    struct Count(std::sync::atomic::AtomicU64);
    impl slimmy_core::progress::ProgressSink for Count {
        fn update(&self, progress: &slimmy_core::Progress) {
            self.0.store(progress.files_scanned, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let bench = Bench::single();
    let old = bench.project("old", 1).join("node_modules");
    bench.adopt(&old).unwrap();
    bench.engine.unmount(&old).unwrap();
    let moved = bench.home().join("deep/moved");
    fs::create_dir_all(moved.parent().unwrap()).unwrap();
    fs::rename(old.parent().unwrap(), &moved).unwrap();
    for package in 0..500 {
        fs::create_dir_all(bench.home().join(format!("other/node_modules/p{package}"))).unwrap();
    }
    let seen = Count(Default::default());
    let found = bench.engine.find_detached(&[bench.home()], &seen, &CancelToken::new()).unwrap();
    assert_eq!(found[0].candidates.iter().map(|c| c.path.clone()).collect::<Vec<_>>(), [moved.join("node_modules")]);
    assert!((1..100).contains(&seen.0.into_inner()), "the packages were read");
    let cancelled = CancelToken::new();
    cancelled.cancel();
    assert!(matches!(bench.engine.find_detached(&[bench.home()], &NoProgress, &cancelled), Err(Error::Cancelled)));
}
