//! Git checkout detection: plain repositories, linked worktrees and submodules.

use crate::env::read_small;
use crate::matcher::{EntryKind, Listing};
use slimmy_core::model::{Abandoned, VcsInfo};
use std::path::{Path, PathBuf};

/// What `dir/.git` says about `dir`, or `None` when `dir` is not the top of a checkout.
///
/// A `.git` directory is a repository. A `.git` file points at the real git directory: under
/// `<main>/.git/worktrees/<name>` for a linked worktree, under `<parent>/.git/modules/...` for a
/// submodule. `nested` is set here for submodules only; a repository that merely sits inside
/// another working tree is flagged by the scanner, which knows the enclosing checkouts.
pub fn inspect(dir: &Path, listing: &Listing) -> Option<VcsInfo> {
    match listing.get(".git")? {
        EntryKind::Dir => {
            // HEAD distinguishes a repository from a stray directory called `.git`.
            dir.join(".git/HEAD").is_file().then(|| VcsInfo { is_git: true, ..Default::default() })
        }
        EntryKind::File => {
            let text = read_small(&dir.join(".git"))?;
            let pointer = text.lines().find_map(|line| line.strip_prefix("gitdir:"))?.trim();
            let git_dir = slimmy_core::paths::normalize(&if Path::new(pointer).is_absolute() { PathBuf::from(pointer) } else { dir.join(pointer) });
            let mut info = VcsInfo { is_git: true, ..Default::default() };
            if let Some(main) = main_of(&git_dir, "worktrees") {
                info.is_worktree = true;
                info.main_repository = Some(main);
                info.abandoned = abandoned(&git_dir);
            } else if let Some(parent) = main_of(&git_dir, "modules") {
                info.nested = true;
                info.main_repository = Some(parent);
            }
            Some(info)
        }
        _ => None,
    }
}

/// Whether the linked worktree whose administrative directory is `git_dir` (`<main>/.git/worktrees/<name>`)
/// is abandoned. Only plain files are read; when anything is unclear (a detached head, the
/// reftable format, no reflog), the answer is no.
fn abandoned(git_dir: &Path) -> Option<Abandoned> {
    if !git_dir.is_dir() {
        // Pruned or removed from a repository that is still there. A repository missing
        // altogether may be on a disk that is not mounted: not a reason to delete anything.
        let main_git = git_dir.parent()?.parent()?;
        return main_git.is_dir().then_some(Abandoned::Orphaned);
    }
    if git_dir.join("locked").exists() {
        return None;
    }
    let head = read_small(&git_dir.join("HEAD"))?;
    let branch = head.trim().strip_prefix("ref: ")?.trim();
    // A branch with no commit yet (`git worktree add --orphan`) has no reflog either.
    if !branch.starts_with("refs/heads/") || !git_dir.join("logs/HEAD").is_file() {
        return None;
    }
    let common = match read_small(&git_dir.join("commondir")) {
        Some(text) => slimmy_core::paths::normalize(&git_dir.join(text.trim())),
        None => git_dir.parent()?.parent()?.to_path_buf(),
    };
    if common.join("reftable").exists() || !common.join("HEAD").is_file() {
        return None;
    }
    if common.join(branch).is_file() {
        return None;
    }
    let packed = std::fs::read_to_string(common.join("packed-refs")).unwrap_or_default();
    let listed = packed.lines().any(|line| !line.starts_with('#') && line.split_whitespace().nth(1) == Some(branch));
    (!listed).then_some(Abandoned::BranchDeleted)
}

/// For `<repo>/.git/<section>/<name...>`, the `<repo>` working tree.
fn main_of(git_dir: &Path, section: &str) -> Option<PathBuf> {
    let mut current = git_dir.parent()?;
    loop {
        if current.file_name().is_some_and(|n| n == section) {
            let dot_git = current.parent()?;
            return dot_git.file_name().is_some_and(|n| n == ".git").then(|| dot_git.parent().map(Path::to_path_buf)).flatten();
        }
        current = current.parent()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inspect_dir(dir: &Path) -> Option<VcsInfo> {
        inspect(dir, &Listing::read(dir).unwrap())
    }

    #[test]
    fn repositories_worktrees_and_submodules_are_told_apart() {
        let tmp = tempfile::tempdir().unwrap();
        let main = tmp.path().join("main");
        std::fs::create_dir_all(main.join(".git/worktrees/feature")).unwrap();
        std::fs::create_dir_all(main.join(".git/modules/libs/dep")).unwrap();
        std::fs::write(main.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        let info = inspect_dir(&main).unwrap();
        assert!(info.is_git && !info.is_worktree && !info.nested);

        let worktree = tmp.path().join("feature");
        std::fs::create_dir_all(&worktree).unwrap();
        std::fs::write(worktree.join(".git"), format!("gitdir: {}\n", main.join(".git/worktrees/feature").display())).unwrap();
        let info = inspect_dir(&worktree).unwrap();
        assert!(info.is_worktree);
        assert_eq!(info.main_repository.as_deref(), Some(main.as_path()));

        let submodule = main.join("libs/dep");
        std::fs::create_dir_all(&submodule).unwrap();
        std::fs::write(submodule.join(".git"), "gitdir: ../../.git/modules/libs/dep\n").unwrap();
        let info = inspect_dir(&submodule).unwrap();
        assert!(info.nested && !info.is_worktree);
        assert_eq!(info.main_repository.as_deref(), Some(main.as_path()));
    }

    #[test]
    fn worktrees_whose_branch_was_deleted_or_whose_repository_forgot_them_are_abandoned() {
        let tmp = tempfile::tempdir().unwrap();
        let main = tmp.path().join("main");
        let admin = |name: &str| main.join(".git/worktrees").join(name);
        std::fs::create_dir_all(main.join(".git/refs/heads")).unwrap();
        std::fs::write(main.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(main.join(".git/refs/heads/main"), "0123\n").unwrap();
        std::fs::write(main.join(".git/packed-refs"), "# pack-refs with: peeled\n4567 refs/heads/packed\n").unwrap();
        let worktree = |name: &str, head: &str, reflog: bool| {
            std::fs::create_dir_all(admin(name).join("logs")).unwrap();
            std::fs::write(admin(name).join("HEAD"), head).unwrap();
            std::fs::write(admin(name).join("commondir"), "../..\n").unwrap();
            if reflog {
                std::fs::write(admin(name).join("logs/HEAD"), "0 1 dev 0 +0000\tcommit\n").unwrap();
            }
            let dir = tmp.path().join(name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(".git"), format!("gitdir: {}\n", admin(name).display())).unwrap();
            inspect_dir(&dir).unwrap().abandoned
        };
        assert_eq!(worktree("on-main", "ref: refs/heads/main\n", true), None);
        assert_eq!(worktree("on-packed", "ref: refs/heads/packed\n", true), None);
        assert_eq!(worktree("detached", "89ab\n", true), None);
        assert_eq!(worktree("unborn", "ref: refs/heads/new\n", false), None, "no commit yet");
        assert_eq!(worktree("merged", "ref: refs/heads/feature\n", true), Some(Abandoned::BranchDeleted));
        std::fs::write(admin("merged").join("locked"), "on a USB disk\n").unwrap();
        assert_eq!(inspect_dir(&tmp.path().join("merged")).unwrap().abandoned, None, "a locked worktree is kept");

        std::fs::remove_dir_all(admin("on-main")).unwrap();
        assert_eq!(inspect_dir(&tmp.path().join("on-main")).unwrap().abandoned, Some(Abandoned::Orphaned));
        std::fs::remove_dir_all(main.join(".git")).unwrap();
        assert_eq!(inspect_dir(&tmp.path().join("on-main")).unwrap().abandoned, None, "maybe the repository is on a disk not mounted");
    }

    #[test]
    fn a_directory_merely_called_dot_git_is_not_a_repository() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join(".git")).unwrap();
        assert_eq!(inspect_dir(tmp.path()), None);
        let plain = tmp.path().join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        assert_eq!(inspect_dir(&plain), None);
        std::fs::write(plain.join(".git"), "not a pointer\n").unwrap();
        assert_eq!(inspect_dir(&plain), None);
    }
}
