//! Superseded builds inside a target.
//!
//! Some tools keep each build of one thing side by side, in subdirectories named by a hash:
//! Cargo keeps `<profile>/build/<package>/<hash>` for every set of features, profile, toolchain
//! or version a package was built with, and never removes one. Several are in use at the same
//! time (a build, the tests and Clippy each have theirs), so age decides: a build nothing read
//! or wrote for [`UNUSED_SECS`], while another build of the same thing was used more recently,
//! is superseded. Use is the newest modification inside, or access to a file inside (Cargo
//! reads a build's fingerprint each time it checks it; Slimmy's own reads leave access times
//! alone, see `open_unnoticed`). On a filesystem mounted with `noatime`, that is the last time
//! it was built.
//!
//! The scan and the deletion both call [`stale`], so what is deleted is decided again, from the
//! disk, at the moment it happens.

use slimmy_platform::fsmeta::FileMeta;
use std::path::{Path, PathBuf};

/// How long a build must have gone unused, in seconds: a week.
pub const UNUSED_SECS: i64 = 7 * 86_400;

/// One superseded build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    pub path: PathBuf,
    /// Bytes on disk its files hold alone.
    pub reclaimable: u64,
    /// Newest access or modification inside, seconds since the Unix epoch.
    pub last_use: i64,
}

/// The superseded builds below `target`, in the directories `patterns` describe (relative,
/// `*` for any name). Nothing is followed through a symbolic link or onto another
/// filesystem, and a build that cannot be read entirely is never counted as superseded.
pub fn stale(target: &Path, patterns: &[String], now: i64) -> Vec<Variant> {
    let Ok(root) = FileMeta::of(target) else { return Vec::new() };
    let mut out = Vec::new();
    for pattern in patterns {
        for group in expand(target, pattern, root.id.dev) {
            let builds: Vec<Variant> = subdirectories(&group, root.id.dev)
                .into_iter()
                .filter(|(name, _)| is_hash(name))
                .filter_map(|(_, path)| measure(&path, root.id.dev))
                .collect();
            let Some(newest) = builds.iter().map(|b| b.last_use).max() else { continue };
            out.extend(builds.into_iter().filter(|b| b.last_use < newest && now - b.last_use >= UNUSED_SECS));
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out.dedup_by(|a, b| a.path == b.path);
    out
}

/// A name made of hexadecimal digits, long enough to be a hash and not a word.
fn is_hash(name: &str) -> bool {
    name.len() >= 8 && name.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The directories below `root` matching `pattern`.
fn expand(root: &Path, pattern: &str, dev: u64) -> Vec<PathBuf> {
    let mut level = vec![root.to_path_buf()];
    for part in pattern.split('/') {
        let mut next = Vec::new();
        for dir in &level {
            if part == "*" {
                next.extend(subdirectories(dir, dev).into_iter().map(|(_, path)| path));
            } else {
                let path = dir.join(part);
                if FileMeta::of(&path).is_ok_and(|md| md.is_dir && md.id.dev == dev) {
                    next.push(path);
                }
            }
        }
        level = next;
    }
    level
}

/// The real subdirectories of `dir` on device `dev`, by name.
fn subdirectories(dir: &Path, dev: u64) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry.path())))
        .filter(|(_, path)| FileMeta::of(path).is_ok_and(|md| md.id.dev == dev))
        .collect();
    out.sort();
    out
}

fn seconds(time: std::io::Result<std::time::SystemTime>) -> i64 {
    time.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64)
}

/// Size and last use of one build; `None` when part of it cannot be read.
fn measure(dir: &Path, dev: u64) -> Option<Variant> {
    let mut reclaimable = 0u64;
    let mut last_use = 0i64;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let md = std::fs::symlink_metadata(&current).ok()?;
        let meta = FileMeta::from_metadata(&current, &md);
        if meta.id.dev != dev {
            return None;
        }
        last_use = last_use.max(seconds(md.modified()));
        if meta.is_dir {
            reclaimable += meta.physical;
            for entry in std::fs::read_dir(&current).ok()? {
                stack.push(entry.ok()?.path());
            }
        } else {
            // Listing a directory changes its access time, so only files say what was read.
            last_use = last_use.max(seconds(md.accessed()));
            // A file with other names stays on disk when this one goes.
            if meta.nlink <= 1 {
                reclaimable += meta.physical;
            }
        }
    }
    Some(Variant { path: dir.to_path_buf(), reclaimable, last_use })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_times(path: &Path, secs: i64) {
        let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs as u64);
        let mut options = std::fs::OpenOptions::new();
        options.write(true);
        // Windows opens a directory only with backup semantics.
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, 0x0200_0000);
        #[cfg(not(windows))]
        options.write(false).read(true);
        let file = options.open(path).unwrap();
        file.set_times(std::fs::FileTimes::new().set_accessed(time).set_modified(time)).unwrap();
    }

    fn build(target: &Path, package: &str, hash: &str, secs: i64) -> PathBuf {
        let dir = target.join("debug/build").join(package).join(hash);
        std::fs::create_dir_all(dir.join("fingerprint")).unwrap();
        std::fs::write(dir.join("fingerprint/lib"), vec![1u8; 9000]).unwrap();
        for path in [dir.join("fingerprint/lib"), dir.join("fingerprint"), dir.clone()] {
            set_times(&path, secs);
        }
        dir
    }

    #[test]
    fn only_builds_replaced_by_a_newer_one_and_unused_for_a_week_are_stale() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("target");
        let now = 100 * 86_400;
        let old = build(&target, "serde", "0123456789abcdef", now - 30 * 86_400);
        build(&target, "serde", "fedcba9876543210", now - 86_400);
        // Used three days ago: maybe Clippy's, kept.
        build(&target, "serde", "00000000aaaaaaaa", now - 3 * 86_400);
        // The only build of its package, however old: kept.
        build(&target, "syn", "1111111111111111", now - 60 * 86_400);
        // Two old ones: the newer of them is kept.
        let older = build(&target, "quote", "2222222222222222", now - 50 * 86_400);
        build(&target, "quote", "3333333333333333", now - 40 * 86_400);
        // Not a hash: Cargo's older layout (`build/<package>-<hash>/out`) is left alone.
        build(&target, "libc-0123456789abcdef", "out", now - 90 * 86_400);
        build(&target, "libc-0123456789abcdef", "build-script-build", now - 90 * 86_400);

        let patterns = vec!["*/build/*".to_string(), "*/*/build/*".to_string()];
        let found = stale(&target, &patterns, now);
        assert_eq!(found.iter().map(|v| v.path.clone()).collect::<Vec<_>>(), [older, old]);
        assert!(found.iter().all(|v| v.reclaimable >= 9000));
    }

    #[cfg(unix)]
    #[test]
    fn links_are_not_followed_and_linked_files_are_not_counted() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("target");
        let now = 100 * 86_400;
        let old = build(&target, "serde", "0123456789abcdef", now - 30 * 86_400);
        build(&target, "serde", "fedcba9876543210", now - 86_400);
        std::fs::hard_link(old.join("fingerprint/lib"), tmp.path().join("elsewhere")).unwrap();
        std::os::unix::fs::symlink(&old, target.join("debug/build/serde/aaaaaaaaaaaaaaaa")).unwrap();
        let found = stale(&target, &["*/build/*".to_string()], now);
        assert_eq!(found.len(), 1);
        assert!(found[0].reclaimable < 9000, "the linked file stays: {}", found[0].reclaimable);
    }
}
