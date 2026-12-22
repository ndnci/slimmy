//! The storage backends a workload is measured on. Each one provides a directory; what
//! serves that directory is the variable under test.

use serde::{Deserialize, Serialize};
use slimmy_compression::{Codec, Settings};
use slimmy_core::{Error, Result};
use slimmy_fuse::mount::{self, MountRequest, MountState};
use slimmy_storage::{Store, StoreOptions};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Backend {
    /// Stable identifier used in result files: `original`, `fuse-none`, `fuse-zstd-3`...
    pub id: String,
    pub label: String,
    /// `None` is the filesystem as it is.
    pub store: Option<StoreConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StoreConfig {
    pub codec: String,
    pub level: i32,
    pub block_kib: u32,
}

impl StoreConfig {
    pub fn options(&self) -> Result<StoreOptions> {
        Ok(StoreOptions {
            block_size: self.block_kib * 1024,
            compression: Settings { codec: Codec::from_name(&self.codec)?, level: self.level, ..Settings::default() },
            ..StoreOptions::default()
        })
    }
}

impl Backend {
    pub fn original() -> Backend {
        Backend { id: "original".into(), label: "Original filesystem".into(), store: None }
    }

    /// A Slimmy store served through FUSE. With `codec = "none"` blocks are stored raw, which
    /// isolates what FUSE and the store's bookkeeping cost from what compression costs.
    pub fn fuse(codec: &str, level: i32) -> Backend {
        let (id, label) = match codec {
            "none" => ("fuse-none".to_string(), "Slimmy FUSE, no compression".to_string()),
            "zstd" => (format!("fuse-zstd-{level}"), format!("Slimmy FUSE, zstd {level}")),
            other => (format!("fuse-{other}"), format!("Slimmy FUSE, {other}")),
        };
        // The level only means something to zstd; the helper still wants a valid one.
        Backend { id, label, store: Some(StoreConfig { codec: codec.into(), level: level.max(1), block_kib: 128 }) }
    }

    /// The backends compared by default.
    pub fn defaults() -> Vec<Backend> {
        vec![Backend::original(), Backend::fuse("none", 0), Backend::fuse("zstd", 3)]
    }
}

/// A directory served by one backend for the duration of a measurement.
pub struct Served {
    pub dir: PathBuf,
    /// The process that serves the folder, once there is one.
    pid: std::cell::Cell<Option<u32>>,
    store: Option<(PathBuf, StoreConfig, Option<PathBuf>)>,
}

impl Served {
    /// Make `dir` (which must not exist, or be empty) a directory served by `backend`. Store
    /// data goes to `work`, which must be on the filesystem under test.
    pub fn start(backend: &Backend, dir: &Path, work: &Path, helper: Option<&Path>) -> Result<Served> {
        std::fs::create_dir_all(dir).map_err(|e| Error::io(dir.display().to_string(), e))?;
        let Some(config) = &backend.store else { return Ok(Served { dir: dir.to_path_buf(), pid: Default::default(), store: None }) };
        let store_dir = work.join("store");
        if store_dir.exists() {
            std::fs::remove_dir_all(&store_dir).map_err(|e| Error::io(store_dir.display().to_string(), e))?;
        }
        Store::create(&store_dir, config.options()?)?.close()?;
        let served = Served { dir: dir.to_path_buf(), pid: Default::default(), store: Some((store_dir, config.clone(), helper.map(Path::to_path_buf))) };
        served.mount()?;
        Ok(served)
    }

    fn mount(&self) -> Result<()> {
        let Some((store, config, helper)) = &self.store else { return Ok(()) };
        let pid = mount::start(&MountRequest {
            store: store.clone(),
            mount_point: self.dir.clone(),
            codec: Some(config.codec.clone()),
            level: Some(config.level),
            log_file: Some(store.with_extension("log")),
            helper: helper.clone(),
            ..Default::default()
        })?;
        self.pid.set(Some(pid));
        Ok(())
    }

    /// Stop and start the helper: its block cache starts empty again.
    pub fn restart(&self) -> Result<()> {
        if let Some((store, _, _)) = &self.store {
            mount::stop(&self.dir)?;
            mount::wait_store_released(store, Duration::from_secs(60));
            self.mount()?;
        }
        Ok(())
    }

    pub fn pid(&self) -> Option<u32> {
        self.pid.get()
    }

    /// Stop serving but keep the store, and say where it is, to work on it directly.
    pub fn release(&self) -> Option<(PathBuf, StoreConfig)> {
        self.stop();
        self.store.as_ref().map(|(dir, config, _)| (dir.clone(), config.clone()))
    }

    /// Bytes the content of the directory occupies on the real disk right now.
    pub fn physical_bytes(&self) -> u64 {
        match &self.store {
            Some((store, _, _)) => crate::measure::disk_usage(store).1,
            None => crate::measure::disk_usage(&self.dir).1,
        }
    }

    /// Stop serving and delete everything.
    pub fn finish(self) -> Result<()> {
        self.stop();
        if let Some((store, _, _)) = &self.store {
            let _ = std::fs::remove_dir_all(store);
            let _ = std::fs::remove_file(store.with_extension("log"));
        }
        if self.dir.exists() {
            std::fs::remove_dir_all(&self.dir).map_err(|e| Error::io(self.dir.display().to_string(), e))?;
        }
        Ok(())
    }

    fn stop(&self) {
        if let Some((store, _, _)) = &self.store
            && mount::state(&self.dir) != MountState::NotMounted
        {
            let _ = mount::stop(&self.dir);
            let _ = mount::detach_stale(&self.dir);
            mount::wait_store_released(store, Duration::from_secs(60));
        }
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        // A benchmark that fails half-way must not leave a mount behind.
        self.stop();
    }
}
