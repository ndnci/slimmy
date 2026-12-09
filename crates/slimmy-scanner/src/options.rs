use globset::GlobSet;
use slimmy_compression::{Codec, Settings};
use slimmy_core::config::Config;
use slimmy_core::model::ScanMode;
use slimmy_core::{Error, Result};
use std::path::PathBuf;

/// Everything that shapes a scan. A scan only ever reads.
#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub mode: ScanMode,
    /// Directories to walk. Filled from the mode by [`crate::scan`] when empty.
    pub roots: Vec<PathBuf>,
    /// Absolute-path patterns that are never entered nor reported.
    pub exclude: GlobSet,
    /// Directories that are never entered: Slimmy's own data, for instance.
    pub skip: Vec<PathBuf>,
    /// Projects below these paths are reported as protected.
    pub protected: Vec<PathBuf>,
    /// Look for caches and toolchains outside the roots (`~/.cargo/registry`, ...).
    pub include_global: bool,
    /// Compress samples of real file content to estimate savings.
    pub estimate_compression: bool,
    pub find_duplicates: bool,
    pub duplicate_min_size: u64,
    /// Upper bound on the number of duplicate groups listed in the report.
    pub max_duplicate_groups: usize,
    pub hot_window_secs: u64,
    pub cold_after_secs: u64,
    pub workers: usize,
    /// Block size and codec the estimate is made for: those the store would use.
    pub block_size: usize,
    pub compression: Settings,
    /// Estimate for the filesystem's own compression where it exists. Off while that backend
    /// is experimental: the estimate is then made for the compressed store instead.
    pub native_compression: bool,
    /// Sample budget per target, in blocks. More blocks, tighter estimate, slower scan.
    pub sample_blocks: usize,
}

impl Default for ScanOptions {
    fn default() -> Self {
        ScanOptions {
            mode: ScanMode::Quick,
            roots: Vec::new(),
            exclude: GlobSet::empty(),
            skip: Vec::new(),
            protected: Vec::new(),
            include_global: true,
            estimate_compression: true,
            find_duplicates: true,
            duplicate_min_size: 64 * 1024,
            max_duplicate_groups: 200,
            hot_window_secs: 2 * 3600,
            cold_after_secs: 30 * 24 * 3600,
            workers: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(8),
            block_size: 128 * 1024,
            compression: Settings { codec: Codec::Zstd, level: 3, min_gain_percent: 5 },
            native_compression: false,
            sample_blocks: 256,
        }
    }
}

impl ScanOptions {
    /// Options for a scan of `mode` under the user's configuration.
    pub fn from_config(config: &Config, mode: ScanMode) -> Result<ScanOptions> {
        let codec = Codec::from_name(&config.compression.codec)?;
        let block_size = config.compression.block_size_kib as usize * 1024;
        if !slimmy_compression::BLOCK_SIZES.contains(&block_size) {
            return Err(Error::Config(format!("compression.block_size_kib = {} is not a supported block size", config.compression.block_size_kib)));
        }
        Ok(ScanOptions {
            mode,
            roots: if mode == ScanMode::Quick { config.scan_roots() } else { Vec::new() },
            exclude: config.exclusions()?,
            skip: vec![slimmy_core::paths::data_dir(), slimmy_core::paths::config_dir(), slimmy_core::paths::runtime_dir()],
            protected: config.scan.protected.iter().map(|p| slimmy_core::paths::expand_tilde(p)).collect(),
            estimate_compression: config.scan.estimate_compression,
            find_duplicates: config.dedup.enabled,
            duplicate_min_size: config.scan.duplicate_min_size.max(config.dedup.min_file_size),
            hot_window_secs: config.scan.hot_window_secs,
            cold_after_secs: config.scan.cold_after_secs,
            workers: config.performance.effective_workers(),
            block_size,
            compression: Settings { codec, level: config.compression.level_warm, min_gain_percent: config.compression.min_gain_percent },
            native_compression: config.compression.experimental_backends,
            ..ScanOptions::default()
        })
    }
}
