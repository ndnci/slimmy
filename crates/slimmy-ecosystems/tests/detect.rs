#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Detection on realistic project layouts built in temporary directories.

use slimmy_core::model::{Ecosystem, TargetKind};
use slimmy_ecosystems::{Candidate, DirFindings, Env, Listing, Os, Registry};
use std::path::{Path, PathBuf};

/// Create files (paths ending in `/` are directories) below `root`.
fn tree(root: &Path, entries: &[&str]) {
    for entry in entries {
        let (path, content) = entry.split_once('=').unwrap_or((entry, ""));
        let full = root.join(path);
        if path.ends_with('/') {
            std::fs::create_dir_all(&full).unwrap();
        } else {
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(&full, content).unwrap();
        }
    }
}

fn inspect(registry: &Registry, dir: &Path) -> DirFindings {
    registry.inspect(dir, &Listing::read(dir).unwrap())
}

fn rules(findings: &DirFindings) -> Vec<&str> {
    let mut rules: Vec<&str> = findings.targets.iter().map(|t| t.rule.as_str()).collect();
    rules.sort();
    rules
}

fn target<'a>(findings: &'a DirFindings, rule: &str) -> &'a Candidate {
    findings.targets.iter().find(|t| t.rule == rule).unwrap_or_else(|| panic!("no {rule} in {:?}", rules(findings)))
}

#[test]
fn a_directory_name_alone_proves_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    // Every one of these names is a target somewhere. None has a manifest or a marker here.
    tree(
        root,
        &[
            "target/notes.txt=mine",
            "node_modules/keep.txt=mine",
            "vendor/invoice.pdf=mine",
            "build/thesis.tex=mine",
            "bin/backup.sh=mine",
            "obj/model.blend=mine",
            ".venv/readme=mine",
            "deps/list.txt=mine",
            "_build/x=mine",
            ".next/x=mine",
            "__pycache__/x.txt=mine",
        ],
    );
    let registry = Registry::builtin();
    let findings = inspect(&registry, root);
    assert!(!findings.is_project());
    assert!(findings.targets.is_empty(), "{:?}", rules(&findings));
    assert!(registry.recursive_match(&[Ecosystem::Python], &root.join("__pycache__"), "__pycache__").is_none());

    // With a manifest but without the marker the ambiguous names still are not targets.
    tree(root, &["Cargo.toml=[package]", "composer.json={}", "pom.xml=<project/>", "App.csproj=<Project/>", "pyproject.toml="]);
    let findings = inspect(&registry, root);
    assert!(findings.is_project());
    assert!(findings.targets.is_empty(), "{:?}", findings.targets);
}

#[test]
fn rust_projects_and_workspaces() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    tree(
        root,
        &[
            "Cargo.toml=[workspace]\nmembers = [\"a\"]",
            "target/CACHEDIR.TAG=Signature: 8a477f597d28d172789f06886806bc55",
            "target/debug/",
            "a/Cargo.toml=[package]",
        ],
    );
    let registry = Registry::builtin();
    let findings = inspect(&registry, root);
    assert_eq!(findings.ecosystems, [Ecosystem::Rust]);
    assert!(findings.workspace);
    let t = target(&findings, "rust.target");
    assert_eq!(t.kind, TargetKind::BuildArtifacts);
    assert!(t.regenerable);
    assert_eq!(t.evidence.as_deref(), Some(root.join("target/CACHEDIR.TAG").as_path()));
    let member = inspect(&registry, &root.join("a"));
    assert!(member.is_project() && !member.workspace && member.targets.is_empty());
}

#[test]
fn a_cargo_target_dir_moved_by_configuration_is_found() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    tree(root, &["Cargo.toml=[package]", ".cargo/config.toml=[build]\ntarget-dir = \"out/cargo\"", "out/cargo/.rustc_info.json={}"]);
    let findings = inspect(&Registry::builtin(), root);
    assert_eq!(target(&findings, "rust.target").path, root.join("out/cargo"));
}

#[test]
fn javascript_projects_frameworks_and_monorepos() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    tree(
        root,
        &[
            "package.json={\"name\":\"web\",\"workspaces\":[\"packages/*\"]}",
            "pnpm-workspace.yaml=packages: ['packages/*']",
            "node_modules/.modules.yaml=",
            ".next/BUILD_ID=abc",
            ".turbo/cache/",
            ".nuxt/",
            "angular.json={}",
            ".angular/cache/17/",
            "dist/index.js=",
            "build/index.js=",
        ],
    );
    let findings = inspect(&Registry::builtin(), root);
    assert_eq!(findings.ecosystems, [Ecosystem::Javascript]);
    assert!(findings.workspace);
    // `.nuxt` is empty (no marker); `dist` and `build` are too ambiguous to be built-in targets.
    assert_eq!(rules(&findings), ["javascript.angular-cache", "javascript.next", "javascript.node-modules", "javascript.turbo"]);
    assert_eq!(target(&findings, "javascript.node-modules").kind, TargetKind::Dependencies);
    assert_eq!(target(&findings, "javascript.angular-cache").path, root.join(".angular/cache"));
}

#[test]
fn python_environments_are_recognized_by_their_marker_not_their_name() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    tree(
        root,
        &[
            "pyproject.toml=[project]\nname='x'",
            "my-oddly-named-env/pyvenv.cfg=home = /usr/bin",
            ".venv/just-a-folder.txt=",
            ".pytest_cache/CACHEDIR.TAG=",
            ".mypy_cache/3.12/",
            "src/pkg/__pycache__/mod.cpython-312.pyc=",
            "src/pkg/data/__pycache__/notes.txt=",
        ],
    );
    let registry = Registry::builtin();
    let findings = inspect(&registry, root);
    assert_eq!(rules(&findings), ["python.mypy-cache", "python.pytest-cache", "python.venv"]);
    assert_eq!(target(&findings, "python.venv").path, root.join("my-oddly-named-env"));
    assert!(registry.has_recursive_rules(&[Ecosystem::Python]));
    assert!(!registry.has_recursive_rules(&[Ecosystem::Rust]));
    let cache = registry.recursive_match(&[Ecosystem::Python], &root.join("src/pkg/__pycache__"), "__pycache__").unwrap();
    assert_eq!(cache.rule, "python.pycache");
    assert!(registry.recursive_match(&[Ecosystem::Python], &root.join("src/pkg/data/__pycache__"), "__pycache__").is_none(), "no .pyc inside");
    assert!(registry.recursive_match(&[Ecosystem::Rust], &root.join("src/pkg/__pycache__"), "__pycache__").is_none(), "not a Python project");
}

#[test]
fn build_trees_of_compiled_languages() {
    let tmp = tempfile::tempdir().unwrap();
    let registry = Registry::builtin();

    let cpp = tmp.path().join("cpp");
    tree(
        &cpp,
        &["CMakeLists.txt=project(x)", "cmake-build-debug/CMakeCache.txt=", "out/CMakeCache.txt=", "build/README=not a build tree", "third_party/"],
    );
    let findings = inspect(&registry, &cpp);
    assert_eq!(rules(&findings), ["cpp.cmake-build", "cpp.cmake-build"]);

    let maven = tmp.path().join("maven");
    tree(&maven, &["pom.xml=<project><modules><module>a</module></modules></project>", "target/classes/", "a/pom.xml=<project/>"]);
    let findings = inspect(&registry, &maven);
    assert!(findings.workspace);
    assert_eq!(rules(&findings), ["jvm.maven-target"]);

    let gradle = tmp.path().join("gradle");
    tree(
        &gradle,
        &[
            "build.gradle.kts=plugins { java }",
            "settings.gradle.kts=include(\"app\")",
            "build/libs/",
            ".gradle/buildOutputCleanup/",
            "target/classes/",
        ],
    );
    let findings = inspect(&registry, &gradle);
    assert_eq!(findings.ecosystems, [Ecosystem::Jvm]);
    assert_eq!(rules(&findings), ["jvm.gradle-build", "jvm.gradle-project-cache"], "a Maven-style target without pom.xml is ignored");

    let android = tmp.path().join("android/app");
    tree(
        &android,
        &["build.gradle=plugins { id 'com.android.application' }", "src/main/AndroidManifest.xml=<manifest/>", "build/intermediates/", ".cxx/"],
    );
    let findings = inspect(&registry, &android);
    assert_eq!(findings.ecosystems, [Ecosystem::Android, Ecosystem::Jvm]);
    assert_eq!(rules(&findings), ["android.build", "android.cxx"], "the build directory is attributed once");

    let dotnet = tmp.path().join("dotnet");
    tree(&dotnet, &["App.csproj=<Project/>", "obj/project.assets.json={}", "bin/Debug/net8.0/App.dll=", "App.sln="]);
    let findings = inspect(&registry, &dotnet);
    assert!(findings.workspace);
    assert_eq!(rules(&findings), ["dotnet.bin", "dotnet.obj"]);

    let scripts = tmp.path().join("scripts");
    tree(&scripts, &["Tool.csproj=<Project/>", "bin/deploy.sh=#!/bin/sh"]);
    assert!(inspect(&registry, &scripts).targets.is_empty(), "a bin directory of scripts is left alone");
}

#[test]
fn the_remaining_ecosystems() {
    let tmp = tempfile::tempdir().unwrap();
    let registry = Registry::builtin();
    let cases: &[(&str, &[&str], Ecosystem, &[&str])] = &[
        ("php", &["composer.json={}", "vendor/autoload.php=<?php"], Ecosystem::Php, &["php.vendor"]),
        ("go", &["go.mod=module x", "vendor/modules.txt="], Ecosystem::Go, &[]),
        (
            "swift",
            &["Package.swift=// swift-tools-version:5.9", ".build/debug/", "Podfile=", "Pods/Manifest.lock="],
            Ecosystem::Swift,
            &["swift.build", "swift.pods"],
        ),
        ("zig", &["build.zig=", ".zig-cache/o/", "zig-out/bin/"], Ecosystem::Zig, &["zig.cache", "zig.out"]),
        (
            "dart",
            &["pubspec.yaml=name: app", ".dart_tool/package_config.json={}", "build/flutter_assets/"],
            Ecosystem::Dart,
            &["dart.build", "dart.dart-tool"],
        ),
        (
            "ruby",
            &["Gemfile=source 'https://rubygems.org'", "vendor/bundle/ruby/3.3.0/", "vendor/assets/x.js="],
            Ecosystem::Ruby,
            &["ruby.vendor-bundle"],
        ),
        ("elixir", &["mix.exs=defmodule X do end", "_build/dev/", "deps/phoenix/mix.exs="], Ecosystem::Elixir, &["elixir.build", "elixir.deps"]),
        ("docker", &["Dockerfile=FROM scratch", "compose.yaml=services: {}"], Ecosystem::Docker, &[]),
    ];
    for (name, entries, ecosystem, expected) in cases {
        let dir = tmp.path().join(name);
        tree(&dir, entries);
        let findings = inspect(&registry, &dir);
        assert_eq!(findings.ecosystems, std::slice::from_ref(ecosystem), "{name}");
        assert_eq!(&rules(&findings), expected, "{name}");
    }
    // Go's vendor directory is committed source, the vendored gem cache is not regenerable.
    let ruby = tmp.path().join("ruby2");
    tree(&ruby, &["Gemfile=", "vendor/cache/rails-7.gem="]);
    assert!(!target(&inspect(&registry, &ruby), "ruby.vendor-cache").regenerable);
}

#[test]
fn projects_mixing_ecosystems_report_all_of_them() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    tree(
        root,
        &[
            "Cargo.toml=[package]",
            "package.json={}",
            "Dockerfile=FROM scratch",
            "pyproject.toml=",
            "node_modules/.bin/",
            "target/.rustc_info.json={}",
        ],
    );
    let findings = inspect(&Registry::builtin(), root);
    assert_eq!(findings.ecosystems, [Ecosystem::Rust, Ecosystem::Javascript, Ecosystem::Python, Ecosystem::Docker]);
    assert_eq!(rules(&findings), ["javascript.node-modules", "rust.target"]);
    assert_eq!(findings.manifests.len(), 4);
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_is_never_a_target() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    tree(root, &["elsewhere/photos/CACHEDIR.TAG=", "proj/Cargo.toml=[package]", "proj/package.json={}"]);
    std::os::unix::fs::symlink(root.join("elsewhere/photos"), root.join("proj/target")).unwrap();
    std::os::unix::fs::symlink(root.join("elsewhere"), root.join("proj/node_modules")).unwrap();
    let findings = inspect(&Registry::builtin(), &root.join("proj"));
    assert!(findings.targets.is_empty(), "{:?}", findings.targets);
}

#[test]
fn global_caches_follow_the_tools_configuration() {
    let tmp = tempfile::tempdir().unwrap();
    let home = slimmy_core::paths::canonical(tmp.path()).unwrap();
    tree(
        &home,
        &[
            ".cargo/registry/index/",
            ".cargo/git/db/",
            ".npm/_cacache/index-v5/",
            ".cache/pip/http/",
            ".cache/uv/CACHEDIR.TAG=",
            ".cache/empty-looking-cache/",
            ".cache/go-build/README=",
            "go/pkg/mod/cache/download/",
            "custom/pnpm/v10/files/",
            "custom/gomod/cache/download/",
            ".rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc=",
            ".gradle/caches/modules-2/",
            ".m2/repository/org/",
            ".local/share/pnpm/store/v3/files/",
            ".cache/mbx/actions/cas/v1/",
            ".cargo/targets/app-0123abcd/.cargo-gc-last=",
            // Same names, no markers: not caches.
            ".cache/yarn/",
            ".pub-cache/",
        ],
    );
    let registry = Registry::builtin();
    let env = Env::new(&home, Os::Linux);
    let found = registry.global(&env);
    let by_rule = |rule: &str| -> Vec<PathBuf> { found.iter().filter(|c| c.rule == rule).map(|c| c.path.clone()).collect() };
    assert_eq!(by_rule("rust.cargo-registry"), [home.join(".cargo/registry")]);
    assert_eq!(by_rule("rust.cargo-git"), [home.join(".cargo/git")]);
    assert_eq!(by_rule("javascript.npm-cache"), [home.join(".npm/_cacache")]);
    assert_eq!(by_rule("python.pip-cache"), [home.join(".cache/pip")]);
    assert_eq!(by_rule("go.module-cache"), [home.join("go/pkg/mod")]);
    assert_eq!(by_rule("go.build-cache"), [home.join(".cache/go-build")]);
    assert_eq!(by_rule("jvm.gradle-caches"), [home.join(".gradle/caches")]);
    assert_eq!(by_rule("jvm.maven-repository"), [home.join(".m2/repository")]);
    assert!(by_rule("javascript.yarn-cache").is_empty());
    assert!(by_rule("dart.pub-cache").is_empty());

    let uv = found.iter().find(|c| c.rule == "python.uv-cache").unwrap();
    assert!(uv.link_source, "uv links files out of its cache");
    let store = found.iter().find(|c| c.rule == "javascript.pnpm-store").unwrap();
    assert!(store.link_source);
    assert_eq!(store.path, home.join(".local/share/pnpm/store"));
    // Build caches that hard-link into project targets: shown, pruned by their tool, never moved.
    let mbx = found.iter().find(|c| c.rule == "rust.mbx-cache").unwrap();
    assert!(mbx.link_source && mbx.path == home.join(".cache/mbx"));
    let fork = found.iter().find(|c| c.rule == "rust.cargo-fork-targets").unwrap();
    assert!(fork.link_source && fork.path == home.join(".cargo/targets") && fork.kind == TargetKind::BuildArtifacts);
    let toolchains = found.iter().find(|c| c.rule == "rust.rustup-toolchains").unwrap();
    assert_eq!(toolchains.kind, TargetKind::Toolchain);
    assert!(!toolchains.regenerable, "toolchains are never offered for cleanup");
    assert!(found.iter().all(|c| c.evidence.is_some()));

    // Environment variables move things, exactly as they do for the tools.
    let mut env = Env::new(&home, Os::Linux);
    env.set("GOMODCACHE", home.join("custom/gomod").to_str().unwrap()).set("PNPM_HOME", home.join("custom/pnpm-home").to_str().unwrap());
    env.set("npm_config_store_dir", home.join("custom/pnpm").to_str().unwrap());
    let found = registry.global(&env);
    let paths = |rule: &str| -> Vec<PathBuf> { found.iter().filter(|c| c.rule == rule).map(|c| c.path.clone()).collect() };
    assert_eq!(paths("go.module-cache"), [home.join("custom/gomod"), home.join("go/pkg/mod")]);
    assert_eq!(paths("javascript.pnpm-store"), [home.join("custom/pnpm"), home.join(".local/share/pnpm/store")]);
}

#[test]
fn a_cache_location_as_broad_as_the_home_directory_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let home = slimmy_core::paths::canonical(tmp.path()).unwrap().join("home/dev");
    tree(&home, &["CACHEDIR.TAG=", "0/", "index/", "cache/", "db/"]);
    let mut env = Env::new(&home, Os::Linux);
    // A broken shell profile exporting these must not turn the whole home into "a cache".
    let home_str = home.to_str().unwrap();
    env.set("SCCACHE_DIR", home_str).set("UV_CACHE_DIR", home_str).set("CARGO_TARGET_DIR", home.parent().unwrap().to_str().unwrap());
    env.set("CCACHE_DIR", "/");
    let found = Registry::builtin().global(&env);
    assert!(found.iter().all(|c| c.path != home && !home.starts_with(&c.path)), "{found:?}");
}

#[test]
fn user_rules_add_adapters_and_can_disable_built_in_ones() {
    let tmp = tempfile::tempdir().unwrap();
    let rules_dir = tmp.path().join("rules");
    tree(
        &rules_dir,
        &[
            "bazel.toml=[[adapter]]\nid = \"bazel\"\nmanifests = [\"MODULE.bazel\", \"WORKSPACE\"]\n\n[[adapter.target]]\nid = \"out\"\npath = \"out\"\nkind = \"build-artifacts\"\nrequires = [\"*.bin\"]\n\n[[adapter.global]]\nid = \"disk-cache\"\npaths = [\"${BAZEL_DISK_CACHE}\", \"~/.cache/bazel-disk\"]\nmarkers = [\"ac\", \"cas\"]\n",
            "disable.toml=disable = [\"python.pytest-cache\"]\n",
            "broken.toml=[[adapter]]\nid = \"oops\"\n[[adapter.target]]\nid = \"x\"\npath = \"../../etc\"\nkind = \"build-artifacts\"\n",
            "notes.txt=ignored",
        ],
    );
    let (registry, warnings) = Registry::with_user_rules(&rules_dir);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].file.ends_with("broken.toml"));

    let project = tmp.path().join("proj");
    tree(&project, &["MODULE.bazel=", "out/app.bin=", "pyproject.toml=", ".pytest_cache/CACHEDIR.TAG=", ".ruff_cache/CACHEDIR.TAG="]);
    let findings = inspect(&registry, &project);
    assert_eq!(findings.ecosystems, [Ecosystem::Custom("bazel".into()), Ecosystem::Python]);
    assert_eq!(rules(&findings), ["bazel.out", "python.ruff-cache"]);

    let home = slimmy_core::paths::canonical(tmp.path()).unwrap().join("home");
    tree(&home, &[".cache/bazel-disk/cas/"]);
    let found = registry.global(&Env::new(&home, Os::Linux));
    assert_eq!(found.iter().filter(|c| c.rule == "bazel.disk-cache").count(), 1);

    let listed = registry.rules();
    assert!(listed.iter().any(|r| r.rule == "bazel.out" && !r.builtin && r.enabled));
    assert!(listed.iter().any(|r| r.rule == "python.pytest-cache" && r.builtin && !r.enabled));
    assert!(registry.ecosystems().len() >= 16);

    // A missing rules directory is simply no user rules.
    let (registry, warnings) = Registry::with_user_rules(&tmp.path().join("absent"));
    assert!(warnings.is_empty());
    assert_eq!(registry.ecosystems().len(), 15);
}
