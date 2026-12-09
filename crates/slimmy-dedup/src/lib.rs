//! Duplicate detection and safe merging.
//!
//! Finding: size, then a partial hash, then a full BLAKE3 over the survivors. Merging: the
//! kernel compares the bytes again and shares the extents in one atomic step, so the two files
//! stay independent (copy-on-write) and keep their own permissions, ownership, timestamps and
//! extended attributes. Hard links are never created: writing through one name of a hard link
//! would silently change a file that belongs to another project.

mod find;
mod merge;

pub use find::{Candidate, FindOptions, FindReport, Group, find};
pub use merge::{MergeOutcome, Skip, SkipReason, merge, storage_classes};
