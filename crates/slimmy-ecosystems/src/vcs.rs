//! Git checkout detection: plain repositories, linked worktrees and submodules.

use crate::env::read_small;
use crate::matcher::{EntryKind, Listing};
use slimmy_core::model::VcsInfo;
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
            } else if let Some(parent) = main_of(&git_dir, "modules") {
                info.nested = true;
                info.main_repository = Some(parent);
            }
            Some(info)
        }
        _ => None,
    }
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
