//! Storage benchmark: one corpus (a real directory) imported into a Slimmy store under each
//! compression configuration. Every configuration runs in its own process, so peak memory
//! and CPU time are those of that configuration alone.

use crate::backend::StoreConfig;
use crate::measure;
use crate::stats::{self, Latency, Rng, Summary};
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use slimmy_storage::format::Kind;
use slimmy_storage::{Store, transfer};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

/// What one process measured for one configuration, once.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    pub files: u64,
    pub logical_bytes: u64,
    /// Everything the store occupies on disk (allocated blocks of segments, log and index).
    pub physical_bytes: u64,
    /// Log and index: what is not file data.
    pub metadata_bytes: u64,
    /// Block data as stored, headers included.
    pub stored_bytes: u64,
    /// The same blocks without sharing identical ones: compression alone.
    pub compression_only_bytes: u64,
    /// Distinct blocks left uncompressed: deduplication alone.
    pub dedup_only_bytes: u64,
    pub import_ms: f64,
    pub import_cpu_ms: f64,
    /// Reading every file back from a newly opened store (empty block cache).
    pub read_ms: f64,
    pub read_cpu_ms: f64,
    /// Bytes submitted to the storage layer while importing, when the kernel accounts them.
    pub written_bytes: Option<u64>,
    pub peak_rss_kib: u64,
    /// Random 4 KiB reads at random offsets of random files, newly opened store.
    pub random_read: Latency,
}

/// Aggregated result for one corpus and one configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigResult {
    pub config: StoreConfig,
    pub physical_bytes: u64,
    pub metadata_bytes: u64,
    pub stored_bytes: u64,
    pub compression_only_bytes: u64,
    pub dedup_only_bytes: u64,
    /// Logical size over physical size.
    pub ratio: f64,
    /// Share of the original allocation that is saved, in percent.
    pub saved_percent: f64,
    pub compress_mib_s: Summary,
    pub decompress_mib_s: Summary,
    pub import_cpu_ms: Summary,
    pub read_cpu_ms: Summary,
    pub peak_rss_mib: Summary,
    /// Bytes written to storage per byte the store finally occupies.
    pub write_amplification: Option<f64>,
    pub random_read: Latency,
    pub samples: Vec<Sample>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorpusResult {
    pub name: String,
    pub description: String,
    pub files: u64,
    pub logical_bytes: u64,
    /// Allocated on the original filesystem, each inode once: the "no compression" baseline.
    pub original_physical_bytes: u64,
    pub configs: Vec<ConfigResult>,
}

/// The configurations of the published matrix.
pub fn matrix() -> Vec<StoreConfig> {
    let config = |codec: &str, level: i32, block_kib: u32| StoreConfig { codec: codec.into(), level, block_kib };
    vec![
        config("none", 1, 128),
        config("lz4", 1, 128),
        config("zstd", 1, 128),
        config("zstd", 3, 128),
        config("zstd", 6, 128),
        config("zstd", 9, 128),
        // The block sizes the store format allows.
        config("zstd", 3, 64),
        config("zstd", 3, 256),
    ]
}

fn mib_per_s(bytes: u64, ms: f64) -> f64 {
    if ms <= 0.0 { 0.0 } else { bytes as f64 / 1_048_576.0 / (ms / 1000.0) }
}

/// The body of the child process: import, measure, read back, measure. Prints one JSON line.
pub fn run_one(corpus: &Path, work: &Path, config: &StoreConfig) -> Result<Sample> {
    let store_dir = work.join("store");
    if store_dir.exists() {
        std::fs::remove_dir_all(&store_dir).map_err(|e| Error::io(store_dir.display().to_string(), e))?;
    }
    let mut sample = Sample::default();
    let written_before = measure::own_written_bytes();
    let (cpu_user, cpu_sys) = measure::own_cpu_ms();
    let started = Instant::now();
    let mut store = Store::create(&store_dir, config.options()?)?;
    transfer::import_tree(&mut store, corpus, &mut |_, _| Ok(()))?;
    store.sync()?;
    let stats = store.stats()?;
    store.close()?;
    sample.import_ms = started.elapsed().as_secs_f64() * 1000.0;
    let (user, sys) = measure::own_cpu_ms();
    sample.import_cpu_ms = user + sys - cpu_user - cpu_sys;
    sample.written_bytes = measure::own_written_bytes().zip(written_before).map(|(after, before)| after - before);
    sample.files = stats.files;
    sample.logical_bytes = stats.logical_bytes;
    sample.physical_bytes = measure::disk_usage(&store_dir).1;
    sample.metadata_bytes = stats.log_bytes + stats.index_bytes;
    sample.stored_bytes = stats.stored_bytes;
    sample.compression_only_bytes = stats.undeduplicated_bytes;
    sample.dedup_only_bytes = stats.unique_uncompressed_bytes;

    // Read everything back through a store that has nothing cached.
    let mut store = Store::open(&store_dir, config.options()?)?;
    let mut files: Vec<(u64, u64)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    store.walk(&mut |_, attr| {
        // A file with several names (hard links) is one file: read it once.
        if attr.kind == Kind::File && attr.size > 0 && seen.insert(attr.ino) {
            files.push((attr.ino, attr.size));
        }
        Ok(())
    })?;
    let (cpu_user, cpu_sys) = measure::own_cpu_ms();
    let started = Instant::now();
    let mut read = 0u64;
    for &(ino, size) in &files {
        store.open_file(ino).map_err(Error::from)?;
        let mut offset = 0;
        while offset < size {
            let chunk = store.read(ino, offset, 1 << 20).map_err(Error::from)?;
            if chunk.is_empty() {
                break;
            }
            offset += chunk.len() as u64;
        }
        read += offset;
        store.release(ino).map_err(Error::from)?;
    }
    sample.read_ms = started.elapsed().as_secs_f64() * 1000.0;
    let (user, sys) = measure::own_cpu_ms();
    sample.read_cpu_ms = user + sys - cpu_user - cpu_sys;
    if read != sample.logical_bytes {
        return Err(Error::Integrity(format!("read {read} bytes back, expected {}", sample.logical_bytes)));
    }
    store.close()?;

    // Access latency: small reads scattered over the whole corpus, cache empty at the start.
    let mut store = Store::open(&store_dir, config.options()?)?;
    let mut rng = Rng::new(0x5EED_0001);
    let mut micros = Vec::with_capacity(4000);
    if !files.is_empty() {
        for _ in 0..4000 {
            let (ino, size) = files[rng.below(files.len() as u64) as usize];
            let offset = rng.below(size.saturating_sub(4096).max(1));
            let started = Instant::now();
            store.open_file(ino).map_err(Error::from)?;
            let _ = store.read(ino, offset, 4096).map_err(Error::from)?;
            store.release(ino).map_err(Error::from)?;
            micros.push(started.elapsed().as_secs_f64() * 1e6);
        }
    }
    store.close()?;
    sample.random_read = stats::latency(&micros);
    sample.peak_rss_kib = measure::own_peak_rss_kib();
    std::fs::remove_dir_all(&store_dir).map_err(|e| Error::io(store_dir.display().to_string(), e))?;
    Ok(sample)
}

fn run_child(corpus: &Path, work: &Path, config: &StoreConfig) -> Result<Sample> {
    let exe = std::env::current_exe().map_err(|e| Error::io("current executable", e))?;
    let output = Command::new(exe)
        .arg("storage-one")
        .arg("--corpus")
        .arg(corpus)
        .arg("--work")
        .arg(work)
        .args(["--codec", &config.codec, "--level", &config.level.to_string(), "--block-kib", &config.block_kib.to_string()])
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| Error::io("benchmark child", e))?;
    if !output.status.success() {
        return Err(Error::Invalid(format!("the measurement process failed for {config:?}")));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| Error::Invalid(format!("unreadable measurement: {e}")))
}

fn aggregate(config: &StoreConfig, original_physical: u64, samples: Vec<Sample>) -> ConfigResult {
    let first = samples[0].clone();
    let of = |f: &dyn Fn(&Sample) -> f64| stats::summarize(&samples.iter().map(f).collect::<Vec<_>>());
    let written: Vec<f64> = samples.iter().filter_map(|s| s.written_bytes.map(|w| w as f64)).collect();
    ConfigResult {
        config: config.clone(),
        physical_bytes: first.physical_bytes,
        metadata_bytes: first.metadata_bytes,
        stored_bytes: first.stored_bytes,
        compression_only_bytes: first.compression_only_bytes,
        dedup_only_bytes: first.dedup_only_bytes,
        ratio: if first.physical_bytes == 0 { 0.0 } else { first.logical_bytes as f64 / first.physical_bytes as f64 },
        saved_percent: if original_physical == 0 { 0.0 } else { (1.0 - first.physical_bytes as f64 / original_physical as f64) * 100.0 },
        compress_mib_s: of(&|s| mib_per_s(s.logical_bytes, s.import_ms)),
        decompress_mib_s: of(&|s| mib_per_s(s.logical_bytes, s.read_ms)),
        import_cpu_ms: of(&|s| s.import_cpu_ms),
        read_cpu_ms: of(&|s| s.read_cpu_ms),
        peak_rss_mib: of(&|s| s.peak_rss_kib as f64 / 1024.0),
        write_amplification: (!written.is_empty() && first.physical_bytes > 0)
            .then(|| stats::summarize(&written).median / first.physical_bytes as f64),
        // The repetition whose median latency is the median one.
        random_read: {
            let mut by_median: Vec<&Sample> = samples.iter().collect();
            by_median.sort_by(|a, b| a.random_read.p50_us.total_cmp(&b.random_read.p50_us));
            by_median[by_median.len() / 2].random_read
        },
        samples,
    }
}

/// Measure one corpus under every configuration, `repeat` times each.
pub fn run_corpus(
    name: &str,
    description: &str,
    corpus: &Path,
    work: &Path,
    configs: &[StoreConfig],
    repeat: usize,
    log: &mut dyn FnMut(&str),
) -> Result<CorpusResult> {
    let (logical, physical, files) = measure::disk_usage(corpus);
    if files == 0 {
        return Err(Error::NotFound(format!("no files in corpus {}", corpus.display())));
    }
    // Read the corpus once so every configuration starts with it in the page cache.
    let _ = measure::disk_usage(corpus);
    let mut results = Vec::new();
    for config in configs {
        let mut samples = Vec::new();
        for _ in 0..repeat.max(1) {
            samples.push(run_child(corpus, work, config)?);
        }
        let result = aggregate(config, physical, samples);
        log(&format!(
            "  {name}: {} level {} block {} KiB → {:.1} MiB ({:.1} % saved), {:.0} MiB/s in, {:.0} MiB/s out",
            config.codec,
            config.level,
            config.block_kib,
            result.physical_bytes as f64 / 1_048_576.0,
            result.saved_percent,
            result.compress_mib_s.median,
            result.decompress_mib_s.median
        ));
        results.push(result);
    }
    Ok(CorpusResult {
        name: name.to_string(),
        description: description.to_string(),
        files,
        logical_bytes: logical,
        original_physical_bytes: physical,
        configs: results,
    })
}

/// `name=path` or `name=path=description`.
pub fn parse_corpus(spec: &str) -> Result<(String, PathBuf, String)> {
    let mut parts = spec.splitn(3, '=');
    match (parts.next(), parts.next()) {
        (Some(name), Some(path)) if !name.is_empty() && !path.is_empty() => {
            Ok((name.to_string(), PathBuf::from(path), parts.next().unwrap_or("").to_string()))
        }
        _ => Err(Error::Invalid(format!("expected name=path, got {spec:?}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corpus_is_measured_in_process_and_sizes_add_up() {
        let dir = tempfile::tempdir().expect("tempdir");
        let corpus = dir.path().join("corpus");
        std::fs::create_dir_all(corpus.join("a")).expect("mkdir");
        let text = "fn main() { println!(\"hello\"); }\n".repeat(4000);
        std::fs::write(corpus.join("a/one.rs"), &text).expect("write");
        std::fs::write(corpus.join("a/two.rs"), &text).expect("write");
        std::fs::hard_link(corpus.join("a/one.rs"), corpus.join("a/one-again.rs")).expect("link");
        std::fs::write(corpus.join("noise.bin"), (0..200_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect::<Vec<_>>())
            .expect("write");
        let config = StoreConfig { codec: "zstd".into(), level: 3, block_kib: 128 };
        let sample = run_one(&corpus, dir.path(), &config).expect("measure");
        assert_eq!(sample.files, 3);
        assert_eq!(sample.logical_bytes, 2 * text.len() as u64 + 200_000);
        // Two identical files: deduplication alone halves them, compression alone does not
        // know they are the same, and both together beat either.
        assert!(sample.dedup_only_bytes < sample.logical_bytes - text.len() as u64 / 2);
        assert!(sample.stored_bytes < sample.compression_only_bytes && sample.stored_bytes < sample.dedup_only_bytes);
        assert!(sample.physical_bytes >= sample.stored_bytes && sample.metadata_bytes > 0);
        assert_eq!(sample.random_read.samples, 4000);
        let result = aggregate(&config, 400_000, vec![sample.clone(), sample]);
        assert!(result.ratio > 1.0 && result.saved_percent > 0.0 && result.compress_mib_s.n == 2);
        assert_eq!(parse_corpus("js=/tmp/x=node_modules of a project").expect("parse").2, "node_modules of a project");
        assert!(parse_corpus("nothing").is_err());
    }
}
