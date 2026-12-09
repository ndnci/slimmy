//! Where Slimmy keeps its own files.

use std::path::{Path, PathBuf};

/// The directories of one Slimmy installation. Everything the engine reads or writes outside
/// the user's projects is derived from here, which lets tests run against a private layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub config_file: PathBuf,
    pub rules_dir: PathBuf,
    pub data_dir: PathBuf,
    pub runtime_dir: PathBuf,
}

impl Layout {
    /// The current user's layout (XDG directories, `SLIMMY_*_DIR` overrides).
    pub fn user() -> Layout {
        use slimmy_core::paths;
        Layout { config_file: paths::config_file(), rules_dir: paths::rules_dir(), data_dir: paths::data_dir(), runtime_dir: paths::runtime_dir() }
    }

    /// A self-contained layout below `root`.
    pub fn under(root: &Path) -> Layout {
        Layout {
            config_file: root.join("config/config.toml"),
            rules_dir: root.join("config/rules"),
            data_dir: root.join("data"),
            runtime_dir: root.join("run"),
        }
    }

    /// Compressed stores of directories that live on the same filesystem as the data directory.
    pub fn stores_dir(&self) -> PathBuf {
        self.data_dir.join("stores")
    }

    /// Records of directories compressed in place by their filesystem.
    pub fn native_dir(&self) -> PathBuf {
        self.data_dir.join("native")
    }

    pub fn state_db(&self) -> PathBuf {
        self.data_dir.join("state.db")
    }

    pub fn last_scan(&self) -> PathBuf {
        self.data_dir.join("last-scan.json")
    }

    pub fn log_dir(&self) -> PathBuf {
        self.data_dir.join("logs")
    }

    /// Store directory used on another volume, so a store always sits on the filesystem whose
    /// space it is meant to save: `<mount point>/.slimmy-<uid>/stores`.
    pub fn volume_stores_dir(mount_point: &Path, uid: u32) -> PathBuf {
        mount_point.join(format!(".slimmy-{uid}")).join("stores")
    }
}
