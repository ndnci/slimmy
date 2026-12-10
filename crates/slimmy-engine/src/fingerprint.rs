//! A digest of everything observable about a tree without reading file contents. Two equal
//! fingerprints taken at different moments mean nothing was created, removed, renamed,
//! resized, rewritten or re-permissioned in between.

use slimmy_core::error::IoContext;
use slimmy_core::progress::CancelToken;
use slimmy_core::{Error, Result};
use slimmy_platform::fsmeta::FileId;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fingerprint {
    pub digest: [u8; 32],
    pub files: u64,
    pub dirs: u64,
    pub logical: u64,
    /// Allocated bytes, each inode counted once.
    pub physical: u64,
    /// Allocated bytes of files that also have names outside the tree: deleting the tree
    /// would not free them.
    pub linked_outside: u64,
}

impl Fingerprint {
    pub fn hex(&self) -> String {
        self.digest.iter().map(|b| format!("{b:02x}")).collect()
    }
}

#[cfg(unix)]
fn describe(md: &std::fs::Metadata) -> ([u64; 7], FileId, u64) {
    use std::os::unix::fs::MetadataExt;
    // Change time is deliberately left out: renaming the tree itself updates it.
    let fields = [md.mode() as u64, md.uid() as u64, md.gid() as u64, md.size(), md.mtime() as u64, md.mtime_nsec() as u64, md.nlink()];
    (fields, FileId { dev: md.dev(), ino: md.ino() }, md.blocks() * 512)
}

#[cfg(not(unix))]
fn describe(md: &std::fs::Metadata) -> ([u64; 7], FileId, u64) {
    // NTFS updates a directory's modification time lazily, so it can move between two looks
    // at an unchanged tree. What it stands for is seen anyway: each directory's entries,
    // their names and their count are part of the digest.
    let mtime = if md.is_dir() {
        0
    } else {
        md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos() as u64).unwrap_or(0)
    };
    ([md.permissions().readonly() as u64, 0, 0, md.len(), mtime, 0, 1], FileId { dev: 0, ino: 0 }, md.len())
}

/// Fingerprint the tree at `root`. Symbolic links are recorded (with their target), never
/// followed. Directories are visited in name order so the digest is reproducible.
pub fn fingerprint(root: &Path, cancel: &CancelToken) -> Result<Fingerprint> {
    let mut hasher = blake3::Hasher::new();
    let mut out = Fingerprint { digest: [0; 32], files: 0, dirs: 0, logical: 0, physical: 0, linked_outside: 0 };
    // Inodes with several names: (names met inside the tree, link count, allocated bytes).
    let mut links: HashMap<FileId, (u64, u64, u64)> = HashMap::new();
    let root_md = std::fs::symlink_metadata(root).at(root)?;
    if !root_md.is_dir() {
        return Err(Error::Invalid(format!("{} is not a directory", root.display())));
    }
    // The root's own name and link count are not part of the picture: it gets renamed.
    let (mut fields, _, physical) = describe(&root_md);
    fields[6] = 0;
    hasher.update(&fields.map(u64::to_le_bytes).concat());
    out.dirs = 1;
    out.physical = physical;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        cancel.checkpoint()?;
        let mut entries: Vec<std::fs::DirEntry> = std::fs::read_dir(&dir).at(&dir)?.collect::<std::io::Result<_>>().at(&dir)?;
        entries.sort_by_key(|e| e.file_name());
        let relative = dir.strip_prefix(root).unwrap_or(&dir);
        hasher.update(relative.as_os_str().as_encoded_bytes());
        hasher.update(&(entries.len() as u64).to_le_bytes());
        for entry in entries {
            let path = entry.path();
            let md = entry.metadata().at(&path)?;
            let (fields, id, physical) = describe(&md);
            hasher.update(entry.file_name().as_encoded_bytes());
            hasher.update(&[0]);
            hasher.update(&fields.map(u64::to_le_bytes).concat());
            if md.is_dir() {
                out.dirs += 1;
                out.physical += physical;
                stack.push(path);
            } else {
                if md.file_type().is_symlink() {
                    hasher.update(std::fs::read_link(&path).at(&path)?.as_os_str().as_encoded_bytes());
                }
                let first = if fields[6] > 1 {
                    let seen = links.entry(id).or_insert((0, fields[6], physical));
                    seen.0 += 1;
                    seen.0 == 1
                } else {
                    true
                };
                if first {
                    out.physical += physical;
                    if md.is_file() {
                        out.files += 1;
                        out.logical += md.len();
                    }
                }
            }
        }
    }
    out.linked_outside = links.values().filter(|(inside, nlink, _)| inside < nlink).map(|(_, _, physical)| physical).sum();
    out.digest = *hasher.finalize().as_bytes();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fp(path: &Path) -> Fingerprint {
        fingerprint(path, &CancelToken::new()).expect("fingerprint")
    }

    #[test]
    fn any_observable_change_changes_the_fingerprint() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("tree");
        std::fs::create_dir_all(root.join("a/b")).expect("mkdir");
        std::fs::write(root.join("a/one"), b"1111").expect("write");
        std::fs::write(root.join("a/b/two"), b"22").expect("write");
        let base = fp(&root);
        assert_eq!((base.files, base.dirs, base.logical), (2, 3, 6));
        assert_eq!(fp(&root), base, "stable when nothing changes");

        // Renaming the tree itself is not a change of the tree.
        let moved = tmp.path().join("moved");
        std::fs::rename(&root, &moved).expect("rename");
        assert_eq!(fp(&moved).digest, base.digest);
        std::fs::rename(&moved, &root).expect("rename back");

        let changed = |what: &str, base: &Fingerprint| assert_ne!(fp(&root).digest, base.digest, "{what} must be noticed");
        std::fs::write(root.join("a/new"), b"").expect("write");
        changed("a new file", &base);
        std::fs::remove_file(root.join("a/new")).expect("rm");
        // Creating and removing an entry moved the directory's own modification time.
        let base = fp(&root);
        std::fs::rename(root.join("a/one"), root.join("a/uno")).expect("rename");
        changed("a rename", &base);
        let base = fp(&root);
        std::fs::write(root.join("a/uno"), b"1112").expect("rewrite");
        changed("a rewrite of the same size", &base);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let base = fp(&root);
            std::fs::set_permissions(root.join("a/uno"), std::fs::Permissions::from_mode(0o600)).expect("chmod");
            changed("a permission change", &base);
            let base = fp(&root);
            std::os::unix::fs::symlink("uno", root.join("a/link")).expect("symlink");
            changed("a new link", &base);
        }
    }

    #[cfg(unix)]
    #[test]
    fn hard_links_are_allocated_once() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::write(tmp.path().join("a"), vec![1u8; 100_000]).expect("write");
        let single = fp(tmp.path());
        std::fs::hard_link(tmp.path().join("a"), tmp.path().join("b")).expect("link");
        let linked = fp(tmp.path());
        assert_eq!(linked.files, 1);
        assert_eq!(linked.logical, 100_000);
        assert_eq!(linked.physical, single.physical);
        assert_eq!(linked.linked_outside, 0, "both names are inside the tree");
        let outside = tempfile::tempdir_in(tmp.path().parent().expect("parent")).expect("tempdir");
        if std::fs::hard_link(tmp.path().join("a"), outside.path().join("c")).is_ok() {
            let shared = fp(tmp.path());
            assert!(shared.linked_outside >= 100_000, "the file is kept alive from outside");
        }
    }
}
