//! Discovery: walk the roots, recognize projects and their targets. Reads directory listings
//! and manifests only; target contents are measured later, by `measure`.

use crate::options::ScanOptions;
use crate::shared::{Shared, WorkQueue};
use slimmy_core::model::{Ecosystem, VcsInfo, Volume};
use slimmy_ecosystems::{Candidate, EntryKind, Listing, Registry, vcs};
use slimmy_platform::fsmeta::{FileId, FileMeta};
use slimmy_platform::volumes;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Deeper trees are not followed: real projects do not nest this far, runaway structures do.
const MAX_DEPTH: u32 = 48;

/// Dependency and metadata trees are never where a user's projects live. This only prunes the
/// walk; whether such a directory is a *target* is decided by the adapters, on evidence.
const NEVER_ENTERED: &[&str] =
    &[".git", ".hg", ".svn", "node_modules", "site-packages", "__pycache__", ".Trash", "$RECYCLE.BIN", "System Volume Information"];

#[derive(Debug, Clone)]
pub struct FoundProject {
    pub root: PathBuf,
    /// The root's own ecosystems first, then those its members add, in a fixed order: members
    /// are found in whatever order the parallel walk reaches them.
    pub ecosystems: Vec<Ecosystem>,
    /// How many of `ecosystems` come from the root's own manifests.
    own_ecosystems: usize,
    pub manifests: Vec<PathBuf>,
    pub workspace: bool,
    /// Directories below the root that carry manifests of their own.
    pub members: u32,
    pub vcs: VcsInfo,
    pub targets: Vec<Candidate>,
}

/// Where a directory sits relative to enclosing projects and repositories.
#[derive(Clone, Default)]
struct Context {
    project: Option<usize>,
    ecosystems: Arc<Vec<Ecosystem>>,
    in_repository: bool,
}

struct Job {
    path: PathBuf,
    depth: u32,
    dev: u64,
    context: Context,
}

/// Which mounts a walk may cross into.
pub struct Boundaries {
    mounts: Vec<(PathBuf, String)>,
    volumes: Vec<Volume>,
}

pub enum Crossing {
    Allowed,
    /// Do not enter; report with this warning code unless `None`.
    Refused(Option<&'static str>),
}

impl Boundaries {
    pub fn new(volumes: Vec<Volume>) -> Boundaries {
        Boundaries { mounts: volumes::all_mount_points(), volumes }
    }

    pub fn volumes(&self) -> &[Volume] {
        &self.volumes
    }

    /// `path` is on another device than its parent: may the walk continue into it?
    ///
    /// Local, fixed disks are fine. Network shares, removable media and virtual filesystems are
    /// not scanned by default. A device change without a mount (a Btrfs subvolume) is the same
    /// volume and is followed.
    pub fn crossing(&self, path: &Path) -> Crossing {
        let Some((_, fs_type)) = self.mounts.iter().find(|(mount, _)| mount == path) else { return Crossing::Allowed };
        if fs_type == volumes::SLIMMY_FUSE_TYPE {
            // A mount of ours is a managed target; it is never walked as ordinary content.
            return Crossing::Refused(None);
        }
        if volumes::is_virtual_fs(fs_type) {
            return Crossing::Refused(None);
        }
        if volumes::is_network_fs(fs_type) {
            return Crossing::Refused(Some("skipped-network"));
        }
        match self.volumes.iter().find(|v| v.mount_point == path) {
            Some(volume) if volume.removable => Crossing::Refused(Some("skipped-removable")),
            Some(volume) if volume.network => Crossing::Refused(Some("skipped-network")),
            Some(_) => Crossing::Allowed,
            // Mounted, but not a data volume we know: stay out.
            None => Crossing::Refused(Some("skipped-mount")),
        }
    }
}

pub struct Discovery<'a> {
    pub registry: &'a Registry,
    pub options: &'a ScanOptions,
    pub shared: &'a Shared<'a>,
    pub boundaries: &'a Boundaries,
    /// The user's home; hidden directories directly below it hold application data, not
    /// projects, and are left to the global-cache rules.
    pub home: Option<&'a Path>,
    /// Paths handled elsewhere (global caches), never walked.
    pub handled: &'a [PathBuf],
    pub uid: u32,
}

impl Discovery<'_> {
    pub fn run(&self, roots: &[PathBuf]) -> slimmy_core::Result<Vec<FoundProject>> {
        let projects: Mutex<Vec<FoundProject>> = Mutex::new(Vec::new());
        let visited: Mutex<HashSet<FileId>> = Mutex::new(HashSet::new());
        let queue: WorkQueue<Job> = WorkQueue::new();
        for root in roots {
            match FileMeta::of(root) {
                Ok(md) if md.is_dir => queue.push(Job { path: root.clone(), depth: 0, dev: md.id.dev, context: Context::default() }),
                Ok(_) => self.shared.warn("not-a-directory", root),
                Err(e) => self.shared.warn(crate::shared::io_code(&e), root),
            }
        }
        queue.run(self.options.workers, self.shared.cancel, |job, queue| self.visit(job, queue, &projects, &visited))?;
        Ok(projects.into_inner().unwrap_or_else(|e| e.into_inner()))
    }

    fn is_skipped(&self, path: &Path) -> bool {
        self.options.skip.iter().chain(self.handled).any(|skip| path == skip) || self.options.exclude.is_match(path)
    }

    fn visit(&self, job: Job, queue: &WorkQueue<Job>, projects: &Mutex<Vec<FoundProject>>, visited: &Mutex<HashSet<FileId>>) {
        let Job { path, depth, dev, mut context } = job;
        let Ok(md) = FileMeta::of(&path) else { return };
        if !md.is_dir || !visited.lock().unwrap_or_else(|e| e.into_inner()).insert(md.id) {
            return;
        }
        // Other users' trees are none of our business; root-owned directories are merely
        // passed through (a data disk mounted at a root-owned mount point).
        if md.uid != self.uid && md.uid != 0 && self.uid != 0 {
            self.shared.warn("skipped-other-user", &path);
            return;
        }
        let listing = match Listing::read(&path) {
            Ok(listing) => listing,
            Err(e) => {
                self.shared.warn(crate::shared::io_code(&e), &path);
                return;
            }
        };
        self.shared.dir_seen(&path);

        let repository = vcs::inspect(&path, &listing);
        let findings = self.registry.inspect(&path, &listing);
        // Only what the user owns is theirs to optimize.
        let owned = md.uid == self.uid;
        let mut claimed: Vec<PathBuf> = Vec::new();
        if findings.is_project() && owned {
            let mut all = projects.lock().unwrap_or_else(|e| e.into_inner());
            let index = match (context.project, &repository) {
                // A manifest inside a project, without a repository of its own, is a member of
                // that project: a workspace package, or the other half of a mixed-language one.
                (Some(parent), None) => {
                    let project = &mut all[parent];
                    for ecosystem in &findings.ecosystems {
                        if !project.ecosystems.contains(ecosystem) {
                            project.ecosystems.push(ecosystem.clone());
                        }
                    }
                    project.ecosystems[project.own_ecosystems..].sort();
                    project.manifests.extend(findings.manifests.iter().cloned());
                    project.members += 1;
                    parent
                }
                _ => {
                    let mut info = repository.clone().unwrap_or_default();
                    info.nested |= repository.is_some() && context.in_repository;
                    all.push(FoundProject {
                        root: path.clone(),
                        ecosystems: findings.ecosystems.clone(),
                        own_ecosystems: findings.ecosystems.len(),
                        manifests: findings.manifests.clone(),
                        workspace: findings.workspace,
                        members: 0,
                        vcs: info,
                        targets: Vec::new(),
                    });
                    all.len() - 1
                }
            };
            for target in findings.targets {
                if !self.is_skipped(&target.path) {
                    claimed.push(target.path.clone());
                    all[index].targets.push(target);
                }
            }
            context.project = Some(index);
            context.ecosystems = Arc::new(all[index].ecosystems.clone());
        } else if repository.is_some() {
            // A repository without a manifest starts a new unit: projects found below it do
            // not belong to whatever encloses it.
            context.project = None;
            context.ecosystems = Arc::default();
        }
        context.in_repository |= repository.is_some();

        if depth >= MAX_DEPTH {
            self.shared.warn("too-deep", &path);
            return;
        }
        let at_home = self.home == Some(path.as_path());
        let recursive = context.project.is_some() && self.registry.has_recursive_rules(&context.ecosystems);
        for (name, kind) in listing.iter() {
            if kind != EntryKind::Dir {
                continue;
            }
            let child = path.join(name);
            if claimed.contains(&child) || self.is_skipped(&child) {
                continue;
            }
            if recursive && let Some(target) = self.registry.recursive_match(&context.ecosystems, &child, name) {
                if let Some(index) = context.project {
                    projects.lock().unwrap_or_else(|e| e.into_inner())[index].targets.push(target);
                }
                continue;
            }
            if NEVER_ENTERED.contains(&name) || (at_home && is_application_data(name)) {
                continue;
            }
            let Ok(child_md) = FileMeta::of(&child) else { continue };
            if child_md.id.dev != dev {
                match self.boundaries.crossing(&child) {
                    Crossing::Allowed => {}
                    Crossing::Refused(code) => {
                        if let Some(code) = code {
                            self.shared.warn(code, &child);
                        }
                        continue;
                    }
                }
            }
            queue.push(Job { path: child, depth: depth + 1, dev: child_md.id.dev, context: context.clone() });
        }
    }
}

/// Directly below the home directory, hidden directories (and the per-user library folders of
/// macOS and Windows) belong to applications. Projects are not looked for there unless the
/// user names such a directory as a scan root; the caches they contain are found through the
/// global rules instead.
fn is_application_data(name: &str) -> bool {
    name.starts_with('.') || matches!(name, "Library" | "AppData" | "snap")
}
