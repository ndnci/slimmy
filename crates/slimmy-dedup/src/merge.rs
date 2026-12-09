use crate::find::{Candidate, Group};
use slimmy_core::progress::CancelToken;
use slimmy_core::{Error, Result};
use slimmy_platform::extents;
use slimmy_platform::fsmeta::FileMeta;
use slimmy_platform::safefs;
use std::fs::File;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// The file is not the one that was hashed any more (replaced, resized, rewritten).
    Changed,
    /// The kernel found the contents different when asked to share them.
    ContentDiffers,
    /// The file belongs to another user.
    ForeignOwner,
    /// It already shares its storage with the reference copy.
    AlreadyShared,
    /// The filesystem cannot share extents between files.
    Unsupported,
    /// The file could not be opened or the request failed.
    Failed,
}

impl SkipReason {
    pub fn id(&self) -> &'static str {
        match self {
            SkipReason::Changed => "changed",
            SkipReason::ContentDiffers => "content-differs",
            SkipReason::ForeignOwner => "foreign-owner",
            SkipReason::AlreadyShared => "already-shared",
            SkipReason::Unsupported => "unsupported",
            SkipReason::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip {
    pub path: PathBuf,
    pub reason: SkipReason,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MergeOutcome {
    /// Files that now share their storage with the reference copy of their group.
    pub merged: u64,
    /// Bytes the kernel reported as shared. Measured, not estimated.
    pub bytes_shared: u64,
    pub skipped: Vec<Skip>,
}

fn still_the_same(candidate: &Candidate, uid: u32) -> std::result::Result<(), SkipReason> {
    let md = FileMeta::of(&candidate.path).map_err(|_| SkipReason::Changed)?;
    if !md.is_file || md.id != candidate.id || md.logical != candidate.size || md.mtime != candidate.mtime {
        return Err(SkipReason::Changed);
    }
    if md.uid != uid {
        return Err(SkipReason::ForeignOwner);
    }
    Ok(())
}

/// Open without following a final symbolic link, and make sure the descriptor is the inode
/// that was examined: the path may have been swapped since.
fn open_checked(candidate: &Candidate) -> std::result::Result<File, SkipReason> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let file = options.open(&candidate.path).map_err(|_| SkipReason::Failed)?;
    let md = file.metadata().map_err(|_| SkipReason::Failed)?;
    let meta = FileMeta::from_metadata(&candidate.path, &md);
    if !meta.is_file || meta.id != candidate.id || meta.logical != candidate.size {
        return Err(SkipReason::Changed);
    }
    Ok(file)
}

/// Group the files of one domain by the storage they already occupy. Files in the same class
/// are clones of each other; merging them would free nothing and must not be counted as a
/// saving. Where the filesystem has no extent map every file is its own class.
pub fn storage_classes(files: &[&Candidate]) -> Vec<Vec<usize>> {
    let mut classes: Vec<(Option<File>, Vec<usize>)> = Vec::new();
    for (index, candidate) in files.iter().enumerate() {
        let file = File::open(&candidate.path).ok();
        let home =
            file.as_ref().and_then(|f| classes.iter().position(|(first, _)| first.as_ref().is_some_and(|first| extents::same_storage(first, f))));
        match home {
            Some(class) => classes[class].1.push(index),
            None => classes.push((file, vec![index])),
        }
    }
    classes.into_iter().map(|(_, members)| members).collect()
}

/// Make the duplicates of a group share one copy of their data, domain by domain.
///
/// The first file of each domain is the reference. For every other file the kernel compares
/// the full contents and replaces the duplicate's extents with references to the reference's,
/// atomically: there is no window in which a concurrent writer could lose data, and a file
/// that changed since it was hashed is simply left alone. Nothing about the files' metadata
/// changes, and later writes to either file stay private to it.
pub fn merge(group: &Group, cancel: &CancelToken) -> Result<MergeOutcome> {
    let uid = slimmy_platform::current_uid();
    let mut outcome = MergeOutcome::default();
    for files in group.by_domain() {
        let mut files = files.into_iter();
        // The reference must itself be intact; otherwise try the next file of the domain.
        let reference = loop {
            let Some(candidate) = files.next() else { break None };
            match still_the_same(candidate, uid).and_then(|()| open_checked(candidate)) {
                Ok(file) => break Some(file),
                Err(reason) => outcome.skipped.push(Skip { path: candidate.path.clone(), reason }),
            }
        };
        let Some(reference) = reference else { continue };
        for candidate in files {
            cancel.checkpoint()?;
            let skip = |reason| Skip { path: candidate.path.clone(), reason };
            let duplicate = match still_the_same(candidate, uid).and_then(|()| open_checked(candidate)) {
                Ok(file) => file,
                Err(reason) => {
                    outcome.skipped.push(skip(reason));
                    continue;
                }
            };
            if extents::same_storage(&reference, &duplicate) {
                outcome.skipped.push(skip(SkipReason::AlreadyShared));
                continue;
            }
            match safefs::dedupe_into(&reference, &duplicate, group.size) {
                Ok(shared) => {
                    outcome.merged += 1;
                    outcome.bytes_shared += shared;
                }
                Err(Error::Unsupported(_)) => outcome.skipped.push(skip(SkipReason::Unsupported)),
                Err(Error::Refused(_)) => outcome.skipped.push(skip(SkipReason::ContentDiffers)),
                Err(_) => outcome.skipped.push(skip(SkipReason::Failed)),
            }
        }
    }
    Ok(outcome)
}
