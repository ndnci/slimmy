//! Storage model: what a scan finds and how its sizes are accounted.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Development ecosystems Slimmy knows about. The string form is a stable identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ecosystem {
    Rust,
    Javascript,
    Php,
    Python,
    Cpp,
    Jvm,
    Go,
    Dotnet,
    Swift,
    Zig,
    Dart,
    Ruby,
    Elixir,
    Android,
    Docker,
    /// Declared by a user rule file.
    Custom(String),
}

impl Ecosystem {
    pub const BUILTIN: [Ecosystem; 15] = [
        Ecosystem::Rust,
        Ecosystem::Javascript,
        Ecosystem::Php,
        Ecosystem::Python,
        Ecosystem::Cpp,
        Ecosystem::Jvm,
        Ecosystem::Go,
        Ecosystem::Dotnet,
        Ecosystem::Swift,
        Ecosystem::Zig,
        Ecosystem::Dart,
        Ecosystem::Ruby,
        Ecosystem::Elixir,
        Ecosystem::Android,
        Ecosystem::Docker,
    ];

    pub fn id(&self) -> &str {
        match self {
            Ecosystem::Rust => "rust",
            Ecosystem::Javascript => "javascript",
            Ecosystem::Php => "php",
            Ecosystem::Python => "python",
            Ecosystem::Cpp => "cpp",
            Ecosystem::Jvm => "jvm",
            Ecosystem::Go => "go",
            Ecosystem::Dotnet => "dotnet",
            Ecosystem::Swift => "swift",
            Ecosystem::Zig => "zig",
            Ecosystem::Dart => "dart",
            Ecosystem::Ruby => "ruby",
            Ecosystem::Elixir => "elixir",
            Ecosystem::Android => "android",
            Ecosystem::Docker => "docker",
            Ecosystem::Custom(name) => name,
        }
    }

    pub fn from_id(id: &str) -> Ecosystem {
        Ecosystem::BUILTIN.iter().find(|e| e.id() == id).cloned().unwrap_or_else(|| Ecosystem::Custom(id.to_string()))
    }
}

/// What a detected directory is used for. Drives which optimizations are even considered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TargetKind {
    /// Installed third-party code (`node_modules`, `vendor`, `.venv`).
    Dependencies,
    /// Compiler output (`target`, `build`, `bin`/`obj`).
    BuildArtifacts,
    /// A cache inside a project (`.next/cache`, `__pycache__`).
    ProjectCache,
    /// A cache shared by every project of the user (`~/.cargo/registry`, `~/.npm`).
    GlobalCache,
    /// Compilers and SDKs installed for the user (`~/.rustup/toolchains`). Never cleaned up.
    Toolchain,
}

impl TargetKind {
    pub fn id(&self) -> &'static str {
        match self {
            TargetKind::Dependencies => "dependencies",
            TargetKind::BuildArtifacts => "build-artifacts",
            TargetKind::ProjectCache => "project-cache",
            TargetKind::GlobalCache => "global-cache",
            TargetKind::Toolchain => "toolchain",
        }
    }
}

/// Size accounting for a tree. All figures are measured, in bytes.
///
/// * `logical`: sum of file lengths, counting each inode once.
/// * `physical`: blocks actually allocated on disk for those inodes (sparse holes and native
///   compression already deducted).
/// * `shared`: physical bytes that also belong to something outside the tree (hard links whose
///   other names live elsewhere). Freeing the tree would not free these.
/// * `exclusive`: `physical - shared`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizeInfo {
    pub logical: u64,
    pub physical: u64,
    pub shared: u64,
    pub files: u64,
    pub dirs: u64,
    /// Logical bytes in files whose format is already compressed (archives, images, media).
    pub precompressed: u64,
}

impl SizeInfo {
    pub fn exclusive(&self) -> u64 {
        self.physical.saturating_sub(self.shared)
    }

    pub fn add(&mut self, other: &SizeInfo) {
        self.logical += other.logical;
        self.physical += other.physical;
        self.shared += other.shared;
        self.files += other.files;
        self.dirs += other.dirs;
        self.precompressed += other.precompressed;
    }
}

/// Savings a scan expects. Always labelled as an estimate; measured results live in history.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Estimate {
    /// Physical bytes transparent compression is expected to save, from sampled real blocks.
    pub compression: u64,
    /// Physical bytes held by duplicate content that could be shared.
    pub dedup: u64,
    /// Physical bytes an optional, irreversible cleanup would free.
    pub cleanup: u64,
    /// Number of bytes actually sampled to produce the compression figure.
    pub sampled: u64,
}

impl Estimate {
    pub fn add(&mut self, other: &Estimate) {
        self.compression += other.compression;
        self.dedup += other.dedup;
        self.cleanup += other.cleanup;
        self.sampled += other.sampled;
    }

    /// Non-destructive savings only.
    pub fn non_destructive(&self) -> u64 {
        self.compression + self.dedup
    }
}

/// Hot/warm/cold classification from combined activity signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tier {
    Hot,
    Warm,
    Cold,
}

impl Tier {
    pub fn id(&self) -> &'static str {
        match self {
            Tier::Hot => "hot",
            Tier::Warm => "warm",
            Tier::Cold => "cold",
        }
    }
}

/// An optimizable directory found by an ecosystem adapter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub path: PathBuf,
    pub ecosystem: Ecosystem,
    pub kind: TargetKind,
    /// Identifier of the rule that matched, e.g. `rust.target`.
    pub rule: String,
    /// The file that proves what this directory is (`Cargo.toml`, `CACHEDIR.TAG`, ...).
    pub evidence: Option<PathBuf>,
    /// True when the contents can be rebuilt by the project's own tools.
    pub regenerable: bool,
    pub size: SizeInfo,
    pub estimate: Estimate,
    /// A process has files open below this path, or it changed moments ago.
    pub active: bool,
    pub tier: Tier,
    /// Seconds since the Unix epoch of the newest modification seen under the target.
    pub newest_mtime: Option<i64>,
    /// Already served by a Slimmy backend.
    pub managed: bool,
    /// Other trees hard-link or clone files out of this one (a pnpm store, the uv cache).
    /// Moving it to another filesystem would turn those links into full copies, so only
    /// in-place optimizations are ever proposed for it.
    #[serde(default)]
    pub link_source: bool,
    /// Directories inside the target that only hold a tool's own cache, which the tool
    /// rebuilds by itself (`target/debug/incremental`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub caches: Vec<CachePart>,
    /// The tool that owns this cache is installed and can prune it itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub prunable: bool,
    /// Something inside that this user cannot move or delete: neither compression nor
    /// deletion could finish, so neither is offered until it is fixed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<Blocked>,
    /// Builds inside the target that newer builds of the same thing replaced and that nothing
    /// used for a while (old Cargo package builds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stale_variants: Option<StaleVariants>,
}

/// Superseded builds inside a target, offered for deletion together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaleVariants {
    pub count: u64,
    /// Bytes on disk their files hold alone.
    pub reclaimable: u64,
}

/// The first entry of a target that stops it from being moved or deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocked {
    pub path: PathBuf,
    /// The directory belongs to this other user (0 is root, often a container that wrote into
    /// a bind mount). `None`: it belongs to this user but cannot be read (mode 000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<u32>,
}

/// A cache directory inside a target, measured on its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachePart {
    pub path: PathBuf,
    pub files: u64,
    /// Bytes on disk its files hold alone: what removing it gives back.
    pub reclaimable: u64,
    /// Seconds since the Unix epoch of its newest modification.
    pub newest_mtime: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VcsInfo {
    pub is_git: bool,
    /// This checkout is a linked worktree of `main_repository`.
    pub is_worktree: bool,
    pub main_repository: Option<PathBuf>,
    /// The repository lives inside another repository's working tree.
    pub nested: bool,
    /// A linked worktree nothing will build again: what it holds that tools regenerate is
    /// offered for deletion, however recently it was used. Never set for a locked worktree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abandoned: Option<Abandoned>,
}

/// Why a linked worktree is abandoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Abandoned {
    /// Its repository no longer knows it (`git worktree prune` ran after it was moved, or its
    /// entry was removed): git commands fail in it. A repository that is missing altogether
    /// does not count: it may be on a disk that is not mounted.
    Orphaned,
    /// The branch it had checked out was deleted, usually once merged.
    BranchDeleted,
}

impl Abandoned {
    /// The plan reason for what it holds.
    pub fn reason(self) -> &'static str {
        match self {
            Abandoned::Orphaned => "worktree-orphaned",
            Abandoned::BranchDeleted => "worktree-branch-deleted",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub root: PathBuf,
    pub name: String,
    pub ecosystems: Vec<Ecosystem>,
    /// Manifests that identified the project.
    pub manifests: Vec<PathBuf>,
    pub monorepo: bool,
    pub vcs: VcsInfo,
    pub targets: Vec<Target>,
    /// Newest modification of a manifest or VCS state, seconds since the Unix epoch.
    pub last_activity: Option<i64>,
    pub tier: Tier,
    pub protected: bool,
}

impl Project {
    pub fn size(&self) -> SizeInfo {
        let mut total = SizeInfo::default();
        for t in &self.targets {
            total.add(&t.size);
        }
        total
    }

    pub fn estimate(&self) -> Estimate {
        let mut total = Estimate::default();
        for t in &self.targets {
            total.add(&t.estimate);
        }
        total
    }
}

/// A mounted filesystem and what Slimmy can do on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Volume {
    pub mount_point: PathBuf,
    pub device: String,
    pub fs_type: String,
    pub total: u64,
    pub available: u64,
    pub read_only: bool,
    pub removable: bool,
    pub network: bool,
    pub capabilities: Capabilities,
}

/// Capabilities are probed, never inferred from the operating system name.
impl Volume {
    /// Whether less than `percent` % of the volume is free.
    pub fn short_of_space(&self, percent: u8) -> bool {
        self.total > 0 && !self.read_only && self.available.saturating_mul(100) / self.total < u64::from(percent)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    /// The filesystem compresses file data itself (Btrfs, ZFS, NTFS, ...).
    pub native_compression: bool,
    /// Native compression can be enabled for one directory without touching the rest.
    pub per_directory_compression: bool,
    /// Copy-on-write clones (`FICLONE`, `clonefile`).
    pub reflink: bool,
    /// The kernel can verify and share identical ranges atomically (`FIDEDUPERANGE`).
    pub dedupe_range: bool,
    /// A FUSE mount can be created by this user.
    pub fuse: bool,
    pub hardlinks: bool,
    pub sparse: bool,
}

/// A warning attached to a scan: a path that could not be read, a root that was skipped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanWarning {
    /// Stable identifier: `permission-denied`, `skipped-network`, `skipped-other-user`, ...
    pub code: String,
    pub path: PathBuf,
}

/// Identical files stored more than once.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuplicateGroup {
    /// BLAKE3 of the content, hex.
    pub hash: String,
    pub size: u64,
    /// One entry per distinct inode. Names of the same inode are not duplicates.
    pub paths: Vec<PathBuf>,
    /// Physical bytes freed if all copies shared one extent.
    pub reclaimable: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScanMode {
    /// The user's home directory.
    Quick,
    /// Every permitted local disk.
    Full,
    /// Explicit paths.
    Custom,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EcosystemSummary {
    pub ecosystem: String,
    pub projects: u64,
    pub size: SizeInfo,
    pub estimate: Estimate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScanReport {
    pub version: String,
    pub mode: ScanMode,
    pub roots: Vec<PathBuf>,
    /// Seconds since the Unix epoch.
    pub started_at: i64,
    pub duration_ms: u64,
    pub completed: bool,
    pub volumes: Vec<Volume>,
    pub projects: Vec<Project>,
    /// Caches outside projects (`~/.cargo/registry`, `~/.npm`, `GOMODCACHE`...).
    pub global_caches: Vec<Target>,
    /// The largest duplicate groups. `duplicate_savings` covers all of them, listed or not.
    pub duplicates: Vec<DuplicateGroup>,
    #[serde(default)]
    pub duplicate_savings: u64,
    /// Physical bytes that belong to several targets at once through hard links (a pnpm store
    /// and the `node_modules` linked from it). Each target reports them; `totals` counts them
    /// once.
    #[serde(default)]
    pub overlap: u64,
    pub files_scanned: u64,
    pub warnings: Vec<ScanWarning>,
    pub totals: SizeInfo,
    pub estimate: Estimate,
    pub by_ecosystem: Vec<EcosystemSummary>,
}

impl ScanReport {
    pub fn targets(&self) -> impl Iterator<Item = &Target> {
        self.projects.iter().flat_map(|p| p.targets.iter()).chain(self.global_caches.iter())
    }

    /// Recompute totals and the per-ecosystem breakdown from the detailed lists.
    pub fn summarize(&mut self) {
        use std::collections::BTreeMap;
        let mut totals = SizeInfo::default();
        let mut estimate = Estimate::default();
        let mut by: BTreeMap<String, EcosystemSummary> = BTreeMap::new();
        for project in &self.projects {
            for eco in &project.ecosystems {
                by.entry(eco.id().to_string()).or_default().projects += 1;
            }
        }
        for target in self.targets() {
            totals.add(&target.size);
            estimate.add(&target.estimate);
            let entry = by.entry(target.ecosystem.id().to_string()).or_default();
            entry.size.add(&target.size);
            entry.estimate.add(&target.estimate);
        }
        // Duplicate savings are computed globally: copies often span several targets.
        estimate.dedup = self.duplicate_savings.max(self.duplicates.iter().map(|d| d.reclaimable).sum());
        totals.physical = totals.physical.saturating_sub(self.overlap);
        totals.shared = totals.shared.saturating_sub(self.overlap);
        self.totals = totals;
        self.estimate = estimate;
        self.by_ecosystem = by
            .into_iter()
            .map(|(ecosystem, mut s)| {
                s.ecosystem = ecosystem;
                s
            })
            .collect();
        self.by_ecosystem.sort_by_key(|e| std::cmp::Reverse(e.size.physical));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ecosystem_ids_round_trip() {
        for eco in Ecosystem::BUILTIN {
            assert_eq!(Ecosystem::from_id(eco.id()), eco);
        }
        assert_eq!(Ecosystem::from_id("bazel"), Ecosystem::Custom("bazel".into()));
    }

    #[test]
    fn exclusive_never_underflows() {
        let s = SizeInfo { physical: 10, shared: 25, ..Default::default() };
        assert_eq!(s.exclusive(), 0);
    }
}
