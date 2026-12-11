#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Scans of realistic home directories built on the real filesystem.

use slimmy_core::model::{Ecosystem, ScanMode, ScanReport, Target, TargetKind, Tier};
use slimmy_core::progress::{CancelToken, NoProgress, Progress};
use slimmy_ecosystems::{Env, Os, Registry};
use slimmy_scanner::{Backend, ScanOptions, backend_for, scan};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

struct Home {
    _tmp: tempfile::TempDir,
    path: PathBuf,
}

fn home() -> Home {
    // Under target/: a real disk filesystem, where block counts and hard links behave.
    let tmp = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let path = slimmy_core::paths::canonical(tmp.path()).unwrap().join("home");
    std::fs::create_dir_all(&path).unwrap();
    Home { _tmp: tmp, path }
}

fn write(path: &Path, content: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

/// Text that compresses about as well as source code and build metadata do.
fn text(seed: u64, len: usize) -> Vec<u8> {
    let words = ["fn ", "let ", "struct ", "impl ", "return ", "self.", "value", "result", "{\n", "}\n", "    ", "(", ")", ";\n", " = ", "0x"];
    // Odd and distinct for every seed, so no two seeds give the same content.
    let mut state = seed.wrapping_mul(2).wrapping_add(1);
    let mut out = Vec::with_capacity(len + 8);
    while out.len() < len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.extend_from_slice(words[(state >> 59) as usize & 15].as_bytes());
    }
    out.truncate(len);
    out
}

fn noise(seed: u64, len: usize) -> Vec<u8> {
    // Odd and distinct for every seed, so no two seeds give the same content.
    let mut state = seed.wrapping_mul(2).wrapping_add(1);
    (0..len)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as u8
        })
        .collect()
}

fn rust_project(root: &Path, files: usize) {
    write(&root.join("Cargo.toml"), b"[package]\nname = \"demo\"\n");
    write(&root.join("src/main.rs"), b"fn main() {}\n");
    write(&root.join("target/CACHEDIR.TAG"), b"Signature: 8a477f597d28d172789f06886806bc55\n");
    for i in 0..files {
        write(&root.join(format!("target/debug/deps/unit-{i:03}.rmeta")), &text(i as u64, 40_000 + i * 997));
    }
}

fn options(home: &Home) -> ScanOptions {
    ScanOptions { mode: ScanMode::Custom, roots: vec![home.path.clone()], workers: 4, duplicate_min_size: 4096, ..Default::default() }
}

fn run(home: &Home, options: &ScanOptions) -> ScanReport {
    scan(options, &Registry::builtin(), &Env::new(&home.path, Os::Linux), &NoProgress, &CancelToken::new()).unwrap()
}

fn target<'a>(report: &'a ScanReport, rule: &str) -> &'a Target {
    report.targets().find(|t| t.rule == rule).unwrap_or_else(|| panic!("no {rule} among {:?}", report.targets().map(|t| &t.rule).collect::<Vec<_>>()))
}

/// Every path below `root` with its size and modification time: proof nothing was touched.
fn fingerprint(root: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let entry = entry.unwrap();
            // Asked of the file itself: on NTFS, what a directory listing reports can lag behind.
            let md = std::fs::symlink_metadata(entry.path()).unwrap();
            out.push((entry.path(), md.len(), md.modified().unwrap()));
            if md.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    out.sort();
    out
}

#[test]
fn a_scan_finds_measures_and_estimates_without_touching_anything() {
    let home = home();
    rust_project(&home.path.join("code/demo"), 60);
    write(&home.path.join("code/web/package.json"), b"{\"name\":\"web\"}");
    for i in 0..40 {
        write(&home.path.join(format!("code/web/node_modules/pkg-{i}/index.js")), &text(1000 + i, 9000));
        write(&home.path.join(format!("code/web/node_modules/pkg-{i}/package.json")), b"{}");
    }
    write(&home.path.join(".cargo/registry/index/x"), b"");
    write(&home.path.join(".cargo/registry/cache/crate.crate"), &noise(5, 300_000));
    write(&home.path.join("documents/thesis/build/chapter.tex"), &text(9, 50_000));
    let before = fingerprint(&home.path);

    let seen: Mutex<Vec<Progress>> = Mutex::new(Vec::new());
    let sink = |p: &Progress| seen.lock().unwrap().push(p.clone());
    let report = scan(&options(&home), &Registry::builtin(), &Env::new(&home.path, Os::Linux), &sink, &CancelToken::new()).unwrap();
    assert_eq!(fingerprint(&home.path), before, "a scan must not modify anything");

    assert!(report.completed);
    assert_eq!(report.projects.len(), 2);
    let demo = report.projects.iter().find(|p| p.name == "demo").unwrap();
    assert_eq!(demo.ecosystems, [Ecosystem::Rust]);
    assert_eq!(demo.root, home.path.join("code/demo"));
    let build = target(&report, "rust.target");
    assert_eq!(build.kind, TargetKind::BuildArtifacts);
    assert_eq!(build.size.files, 61);
    let expected: u64 = (0..60).map(|i| 40_000 + i * 997).sum::<u64>() + 44;
    assert_eq!(build.size.logical, expected);
    assert!(build.size.physical >= expected, "whole blocks are allocated: {} < {expected}", build.size.physical);
    assert_eq!(build.size.shared, 0);
    assert_eq!(build.estimate.cleanup, build.size.exclusive(), "a regenerable tree frees what it owns");
    assert_eq!(build.tier, Tier::Hot, "written seconds ago");
    assert!(!build.managed && !build.active);
    assert!(build.evidence.as_ref().unwrap().ends_with("CACHEDIR.TAG"));

    let modules = target(&report, "javascript.node-modules");
    assert_eq!(modules.size.files, 80);
    let registry = target(&report, "rust.cargo-registry");
    assert_eq!(registry.kind, TargetKind::GlobalCache);
    assert!(report.global_caches.iter().any(|t| t.rule == "rust.cargo-registry"));

    // Estimates come from compressing real samples: text shrinks, random bytes do not.
    let backend = backend_for(slimmy_platform::volumes::volume_for(&report.volumes, &build.path), false, false);
    assert!(build.estimate.sampled > 0 && registry.estimate.sampled > 0);
    if backend != Backend::None {
        assert!(build.estimate.compression > build.size.physical / 3, "{:?} of {:?}", build.estimate, build.size);
        assert!(registry.estimate.compression < registry.size.physical / 20, "{:?}", registry.estimate);
    }
    assert_eq!(report.estimate.compression, report.targets().map(|t| t.estimate.compression).sum::<u64>());
    assert_eq!(report.totals.files, 61 + 80 + 2);
    assert_eq!(report.files_scanned, report.totals.files);
    assert!(report.by_ecosystem.iter().any(|e| e.ecosystem == "rust" && e.projects == 1 && e.size.files == 63));
    // The thesis' `build` directory is nobody's build output.
    assert!(report.targets().all(|t| !t.path.starts_with(home.path.join("documents"))));

    let seen = seen.into_inner().unwrap();
    let phases: Vec<&str> = seen.iter().map(|p| p.phase.as_str()).collect();
    for phase in ["scan.volumes", "scan.discover", "scan.measure", "scan.estimate", "scan.done"] {
        assert!(phases.contains(&phase), "missing {phase} in {phases:?}");
    }
    let estimating = seen.iter().rfind(|p| p.phase == "scan.estimate").unwrap();
    assert!(estimating.bytes_total.is_some(), "a percentage is only given when the total is known");
    assert!(seen.iter().filter(|p| p.phase == "scan.measure").all(|p| p.bytes_total.is_none()));
}

#[cfg(unix)]
#[test]
fn hard_links_are_counted_once_and_shared_data_is_not_called_a_saving() {
    let home = home();
    let store = home.path.join(".local/share/pnpm/store/v3/files");
    let project = home.path.join("code/app");
    write(&project.join("package.json"), b"{}");
    std::fs::create_dir_all(project.join("node_modules/dep/again")).unwrap();
    for i in 0..30 {
        let blob = store.join(format!("{i:02}-blob"));
        write(&blob, &text(i, 20_000));
        std::fs::hard_link(&blob, project.join(format!("node_modules/dep/file-{i}.js"))).unwrap();
        // The same inode twice inside the tree: still one file.
        std::fs::hard_link(&blob, project.join(format!("node_modules/dep/again/file-{i}.js"))).unwrap();
    }
    write(&project.join("node_modules/own.js"), &text(99, 20_000));
    let report = run(&home, &ScanOptions { include_global: true, ..options(&home) });

    let modules = target(&report, "javascript.node-modules");
    assert_eq!(modules.size.files, 31);
    assert_eq!(modules.size.logical, 31 * 20_000);
    assert!(modules.size.shared > 0 && modules.size.shared < modules.size.physical);
    let own = std::fs::metadata(project.join("node_modules/own.js")).map(|md| std::os::unix::fs::MetadataExt::blocks(&md) * 512).unwrap();
    assert!(modules.size.exclusive() >= own && modules.size.exclusive() < own + 64 * 1024, "only its own file and directories: {:?}", modules.size);
    assert_eq!(modules.estimate.cleanup, modules.size.exclusive(), "deleting it would not free the store's data");
    assert_eq!(modules.estimate.compression, 0, "copying linked data into a store would cost space");

    let pnpm = target(&report, "javascript.pnpm-store");
    assert!(pnpm.link_source);
    assert_eq!(pnpm.size.files, 30);
    let blobs = 30 * std::fs::metadata(store.join("00-blob")).map(|md| std::os::unix::fs::MetadataExt::blocks(&md) * 512).unwrap();
    assert_eq!(report.overlap, blobs, "the linked files belong to both targets");
    assert_eq!(report.totals.physical, modules.size.physical + pnpm.size.physical - blobs, "and are counted once in the total");
    assert!(report.duplicates.is_empty(), "names of one inode are not duplicates");
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_never_followed() {
    let home = home();
    let project = home.path.join("code/demo");
    rust_project(&project, 3);
    let outside = home.path.join("photos");
    write(&outside.join("raw.bin"), &noise(1, 500_000));
    std::os::unix::fs::symlink(&outside, project.join("target/photos")).unwrap();
    std::os::unix::fs::symlink(project.join("target"), project.join("target/loop")).unwrap();
    std::os::unix::fs::symlink(&project, home.path.join("code/alias")).unwrap();
    let report = run(&home, &options(&home));
    assert_eq!(report.projects.len(), 1, "the alias is not a second project");
    let build = target(&report, "rust.target");
    assert_eq!(build.size.files, 4);
    assert!(build.size.logical < 200_000, "the linked photos are not part of the target");
}

#[test]
fn monorepos_nested_repositories_and_worktrees_are_attributed_correctly() {
    let home = home();
    let mono = home.path.join("work/mono");
    write(&mono.join(".git/HEAD"), b"ref: refs/heads/main\n");
    write(&mono.join("Cargo.toml"), b"[workspace]\nmembers = [\"crates/*\"]\n");
    write(&mono.join("target/CACHEDIR.TAG"), b"");
    write(&mono.join("crates/a/Cargo.toml"), b"[package]");
    write(&mono.join("web/package.json"), b"{}");
    write(&mono.join("web/node_modules/x/index.js"), b"x");
    write(&mono.join("tools/gen/pyproject.toml"), b"");
    write(&mono.join("tools/gen/.venv/pyvenv.cfg"), b"home = /usr/bin");
    write(&mono.join("tools/gen/pkg/__pycache__/m.cpython-312.pyc"), b"\0\0");
    // A repository of its own inside the monorepo's working tree.
    let nested = mono.join("third_party/lib");
    write(&nested.join(".git/HEAD"), b"ref: refs/heads/main\n");
    write(&nested.join("package.json"), b"{}");
    write(&nested.join("node_modules/y/index.js"), b"y");
    // A linked worktree next to it.
    let worktree = home.path.join("work/mono-feature");
    std::fs::create_dir_all(mono.join(".git/worktrees/feature")).unwrap();
    write(&worktree.join(".git"), format!("gitdir: {}\n", mono.join(".git/worktrees/feature").display()).as_bytes());
    write(&worktree.join("Cargo.toml"), b"[workspace]\n");
    write(&worktree.join("target/.rustc_info.json"), b"{}");
    // Another one, whose branch was merged and deleted.
    let merged = home.path.join("work/mono-merged");
    write(&mono.join(".git/worktrees/merged/HEAD"), b"ref: refs/heads/merged\n");
    write(&mono.join(".git/worktrees/merged/commondir"), b"../..\n");
    write(&mono.join(".git/worktrees/merged/logs/HEAD"), b"0 1 dev 0 +0000\tcommit\n");
    write(&merged.join(".git"), format!("gitdir: {}\n", mono.join(".git/worktrees/merged").display()).as_bytes());
    write(&merged.join("package.json"), b"{}");
    write(&merged.join("node_modules/z/index.js"), b"z");

    let report = run(&home, &options(&home));
    let by_root = |root: &Path| report.projects.iter().find(|p| p.root == root).unwrap_or_else(|| panic!("no project at {}", root.display()));
    assert_eq!(report.projects.len(), 4);
    let project = by_root(&mono);
    assert!(project.monorepo);
    assert!(project.vcs.is_git && !project.vcs.nested && !project.vcs.is_worktree);
    assert_eq!(project.ecosystems, [Ecosystem::Rust, Ecosystem::Javascript, Ecosystem::Python]);
    let mut rules: Vec<&str> = project.targets.iter().map(|t| t.rule.as_str()).collect();
    rules.sort();
    assert_eq!(rules, ["javascript.node-modules", "python.pycache", "python.venv", "rust.target"]);
    assert_eq!(project.manifests.len(), 4);

    let lib = by_root(&nested);
    assert!(lib.vcs.nested, "a repository inside another one");
    assert_eq!(lib.targets.len(), 1);

    let feature = by_root(&worktree);
    assert!(feature.vcs.is_worktree);
    assert_eq!(feature.vcs.main_repository.as_deref(), Some(mono.as_path()));
    assert_eq!(feature.targets.len(), 1);
    assert_eq!(feature.vcs.abandoned, None, "nothing says its branch is gone");

    let merged = by_root(&merged);
    assert_eq!(merged.vcs.abandoned, Some(slimmy_core::model::Abandoned::BranchDeleted));
    assert_eq!(merged.targets.len(), 1);
}

#[test]
fn exclusions_protection_and_application_data() {
    let home = home();
    rust_project(&home.path.join("code/keep"), 2);
    rust_project(&home.path.join("code/secret"), 2);
    rust_project(&home.path.join("clients/acme"), 2);
    rust_project(&home.path.join(".vscode/extensions/some-extension"), 2);
    rust_project(&home.path.join("slimmy-data/stores/x"), 2);
    let mut globs = globset::GlobSetBuilder::new();
    globs.add(globset::Glob::new(&format!("{}/code/secret", home.path.display())).unwrap());
    let options = ScanOptions {
        mode: ScanMode::Quick,
        roots: Vec::new(),
        exclude: globs.build().unwrap(),
        skip: vec![home.path.join("slimmy-data")],
        protected: vec![home.path.join("clients")],
        ..options(&home)
    };
    let report = run(&home, &options);
    let mut names: Vec<&str> = report.projects.iter().map(|p| p.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["acme", "keep"], "excluded, skipped and application-data trees are not projects");
    assert!(report.projects.iter().find(|p| p.name == "acme").unwrap().protected);
    assert!(!report.projects.iter().find(|p| p.name == "keep").unwrap().protected);
    assert_eq!(report.roots, std::slice::from_ref(&home.path));

    // Naming the hidden directory explicitly is a decision the scanner respects.
    let explicit = ScanOptions { mode: ScanMode::Custom, roots: vec![home.path.join(".vscode")], include_global: false, ..options };
    assert_eq!(run(&home, &explicit).projects.len(), 1);
}

#[cfg(unix)]
#[test]
fn sparse_files_unreadable_directories_and_cold_projects() {
    use std::os::unix::fs::PermissionsExt;
    let home = home();
    let project = home.path.join("code/old");
    rust_project(&project, 2);
    // A 64 MiB file with a single block of data.
    let sparse = std::fs::File::create(project.join("target/sparse.img")).unwrap();
    sparse.set_len(64 << 20).unwrap();
    std::os::unix::fs::FileExt::write_all_at(&sparse, b"data", 32 << 20).unwrap();
    drop(sparse);
    let locked = project.join("target/locked");
    write(&locked.join("hidden.o"), b"x");
    // Everything was last touched four months ago.
    let old = SystemTime::now() - std::time::Duration::from_secs(120 * 24 * 3600);
    for (path, _, _) in
        fingerprint(&project.join("target")).into_iter().chain(fingerprint(&project).into_iter().filter(|(p, _, _)| p.ends_with("Cargo.toml")))
    {
        if path.is_file() {
            std::fs::File::options().write(true).open(&path).and_then(|f| f.set_modified(old)).unwrap();
        }
    }
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let report = run(&home, &options(&home));
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();

    let build = target(&report, "rust.target");
    assert!(build.size.logical > 64 << 20);
    assert!(build.size.physical < 4 << 20, "holes are not allocated: {:?}", build.size);
    assert_eq!(build.tier, Tier::Cold);
    assert_eq!(report.projects[0].tier, Tier::Cold);
    if unsafe { libc_geteuid() } != 0 {
        assert!(report.warnings.iter().any(|w| w.code == "permission-denied" && w.path == locked), "{:?}", report.warnings);
        assert!(report.completed, "an unreadable directory is a warning, not a failure");
    }
}

#[cfg(unix)]
unsafe fn libc_geteuid() -> u32 {
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    unsafe { geteuid() }
}

#[test]
fn duplicates_are_found_and_valued_by_what_can_really_be_shared() {
    let home = home();
    let project = home.path.join("code/web");
    write(&project.join("package.json"), b"{}");
    let library = text(7, 200_000);
    for copy in ["a", "b/node_modules/a", "c/node_modules/a"] {
        write(&project.join(format!("node_modules/{copy}/lib.js")), &library);
    }
    write(&project.join("node_modules/unique/lib.js"), &text(8, 200_000));
    rust_project(&home.path.join("code/demo"), 1);
    write(&home.path.join("code/demo/target/lib.js"), &library);

    let report = run(&home, &options(&home));
    assert_eq!(report.duplicates.len(), 1);
    let group = &report.duplicates[0];
    assert_eq!(group.size, 200_000);
    assert_eq!(group.paths.len(), 4);
    assert_eq!(group.hash, blake3_hex(&library));
    let modules = target(&report, "javascript.node-modules");
    let volume = slimmy_platform::volumes::volume_for(&report.volumes, &modules.path).unwrap();
    let one = std::fs::metadata(project.join("node_modules/a/lib.js")).map(|md| physical(&md)).unwrap();
    if volume.capabilities.dedupe_range {
        assert_eq!(group.reclaimable, 3 * one, "the filesystem can share all four copies");
    } else if backend_for(Some(volume), false, false) == Backend::Store {
        assert_eq!(group.reclaimable, 2 * one, "one store keeps one copy of the three it holds; the fourth lives elsewhere");
    } else {
        assert_eq!(group.reclaimable, 0);
    }
    assert_eq!(report.duplicate_savings, group.reclaimable);
    assert_eq!(report.estimate.dedup, group.reclaimable);

    let without = run(&home, &ScanOptions { find_duplicates: false, ..options(&home) });
    assert!(without.duplicates.is_empty());
    assert_eq!(without.estimate.dedup, 0);
}

fn blake3_hex(data: &[u8]) -> String {
    // Through the dedup crate's own dependency, to compare against an independent hash.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x");
    std::fs::write(&path, data).unwrap();
    let md = slimmy_platform::fsmeta::FileMeta::of(&path).unwrap();
    let c = |p: &Path| slimmy_dedup::Candidate {
        path: p.to_path_buf(),
        id: slimmy_platform::fsmeta::FileMeta::of(p).unwrap().id,
        size: md.logical,
        physical: 0,
        uid: md.uid,
        mtime: md.mtime,
        domain: 0,
    };
    let copy = dir.path().join("y");
    std::fs::copy(&path, &copy).unwrap();
    let copy_md = slimmy_platform::fsmeta::FileMeta::of(&copy).unwrap();
    let mut second = c(&copy);
    second.mtime = copy_md.mtime;
    let found = slimmy_dedup::find(
        vec![c(&path), second],
        &slimmy_dedup::FindOptions { min_size: 1, ..Default::default() },
        &NoProgress,
        &CancelToken::new(),
    )
    .unwrap();
    found.groups[0].hash_hex()
}

#[cfg(unix)]
fn physical(md: &std::fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::blocks(md) * 512
}

#[cfg(not(unix))]
fn physical(md: &std::fs::Metadata) -> u64 {
    md.len()
}

#[cfg(target_os = "linux")]
#[test]
fn a_directory_in_use_is_reported_active_and_hot() {
    let home = home();
    let project = home.path.join("code/demo");
    rust_project(&project, 2);
    let mut child = std::process::Command::new("sleep").arg("30").current_dir(project.join("target/debug")).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(150));
    let report = run(&home, &options(&home));
    let _ = child.kill();
    let _ = child.wait();
    let build = target(&report, "rust.target");
    assert!(build.active);
    assert_eq!(build.tier, Tier::Hot);
}

#[test]
fn a_cancelled_scan_says_it_is_incomplete() {
    let home = home();
    rust_project(&home.path.join("code/demo"), 5);
    let cancel = CancelToken::new();
    cancel.cancel();
    let report = scan(&options(&home), &Registry::builtin(), &Env::new(&home.path, Os::Linux), &NoProgress, &cancel).unwrap();
    assert!(!report.completed);
    assert_eq!(report.totals.files, 0);
}

#[test]
fn scanning_nothing_is_an_error_not_an_empty_report() {
    let home = home();
    let nowhere = ScanOptions { roots: vec![home.path.join("does-not-exist")], ..options(&home) };
    let error = scan(&nowhere, &Registry::builtin(), &Env::new(&home.path, Os::Linux), &NoProgress, &CancelToken::new()).unwrap_err();
    assert_eq!(error.code(), "not-found");
    let unspecified = ScanOptions { roots: Vec::new(), ..options(&home) };
    let error = scan(&unspecified, &Registry::builtin(), &Env::new(&home.path, Os::Linux), &NoProgress, &CancelToken::new()).unwrap_err();
    assert_eq!(error.code(), "invalid");
}
