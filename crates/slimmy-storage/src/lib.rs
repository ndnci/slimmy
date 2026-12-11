//! Storage backends for Slimmy.
//!
//! * [`format`], [`segment`], [`log`] and [`tree`] define and read the store format. They have
//!   no database dependency and are all the rescue tool needs.
//! * `store` (feature `index`) is the full read-write store with its SQLite index.
//! * `backend` (feature `index`) describes what each backend can do on a given volume.

pub mod format;
pub mod log;
pub mod segment;
pub mod tree;

#[cfg(feature = "index")]
pub mod backend;
#[cfg(feature = "index")]
pub mod native;
#[cfg(feature = "index")]
pub mod shared;
#[cfg(feature = "index")]
pub mod store;
#[cfg(all(feature = "index", unix))]
pub mod transfer;
#[cfg(all(feature = "index", not(unix)))]
#[path = "transfer_unsupported.rs"]
pub mod transfer;

#[cfg(feature = "index")]
pub use store::{Attr, FsError, FsResult, Store, StoreOptions};
