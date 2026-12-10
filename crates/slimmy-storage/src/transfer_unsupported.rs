//! Moving directory trees into and out of a store needs Unix file semantics (modes, owners,
//! hard links, special files). Elsewhere every transfer is refused before anything is touched,
//! with the same interface as on Unix so that callers build everywhere.

use crate::store::Store;
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferReport {
    pub files: u64,
    pub dirs: u64,
    pub symlinks: u64,
    pub special: u64,
    pub hardlinks: u64,
    pub bytes: u64,
    pub warnings: Vec<String>,
}

pub type Progress<'a> = &'a mut dyn FnMut(u64, &Path) -> Result<()>;

fn unsupported() -> Error {
    Error::Unsupported("moving a directory into a Slimmy store is available on Linux and macOS only".into())
}

pub fn import_tree(_: &mut Store, _: &Path, _: Progress<'_>) -> Result<TransferReport> {
    Err(unsupported())
}

pub fn export_tree(_: &mut Store, _: &Path, _: Progress<'_>) -> Result<TransferReport> {
    Err(unsupported())
}

pub fn compare_tree(_: &mut Store, _: &Path, _: Progress<'_>) -> Result<Vec<String>> {
    Err(unsupported())
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Batch {
    pub bytes: u64,
    pub files: usize,
}

pub fn drain_tree(_: &mut Store, _: &Path, _: &Path, _: Batch, _: &mut dyn FnMut(u64) -> Result<()>, _: Progress<'_>) -> Result<TransferReport> {
    Err(unsupported())
}

pub fn check_drainable(_: &Path) -> Result<()> {
    Err(unsupported())
}
