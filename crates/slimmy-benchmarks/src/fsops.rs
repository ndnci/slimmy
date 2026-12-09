//! Filesystem micro-benchmarks: the primitive operations build tools are made of, measured
//! on each backend with identical, deterministic inputs.

use crate::backend::{Backend, Served};
use crate::measure;
use crate::stats::{self, Latency, Rng, Summary};
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::fs::{FileExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Instant;

const SMALL_FILES: usize = 5000;
const SMALL_DIRS: usize = 50;
const BIG_FILE: usize = 256 << 20;
const RANDOM_READS: usize = 5000;
const THREADS: usize = 8;
const LAUNCHES: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FsResult {
    pub backend: Backend,
    /// Operations per second.
    pub create_small: Summary,
    pub stat_small: Summary,
    pub read_small: Summary,
    pub read_small_parallel: Summary,
    pub delete_small: Summary,
    /// MiB per second, 1 MiB chunks, `fsync` included in the write.
    pub sequential_write: Summary,
    pub sequential_read_cold: Summary,
    pub sequential_read_warm: Summary,
    /// Per-operation latency of 4 KiB reads at random offsets, file evicted from the page
    /// cache and helper restarted first (cold), then the same offsets again (warm).
    pub random_read_cold: Latency,
    pub random_read_warm: Latency,
    /// First touch of random pages of a memory-mapped file, cold.
    pub mmap_random_cold: Latency,
    /// Starting a small executable stored on the backend.
    pub launch: Latency,
    pub error: Option<String>,
}

impl Default for Backend {
    fn default() -> Self {
        Backend::original()
    }
}

/// Text with the statistics of source code: compressible about three to one.
pub fn source_text(rng: &mut Rng, len: usize) -> Vec<u8> {
    const WORDS: [&str; 24] = [
        "function",
        "return",
        "const",
        "exports",
        "require",
        "module",
        "prototype",
        "undefined",
        "arguments",
        "length",
        "this",
        "typeof",
        "object",
        "string",
        "=>",
        "===",
        "{",
        "}",
        "(",
        ")",
        ";",
        "null",
        "await",
        "async",
    ];
    let mut out = Vec::with_capacity(len + 32);
    while out.len() < len {
        let r = rng.next();
        if r.is_multiple_of(7) {
            out.extend_from_slice(format!("_{:x}", r >> 40).as_bytes());
        } else {
            out.extend_from_slice(WORDS[(r >> 8) as usize % WORDS.len()].as_bytes());
        }
        out.push(if r.is_multiple_of(31) { b'\n' } else { b' ' });
    }
    out.truncate(len);
    out
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> Error + '_ {
    move |e| Error::io(path.display().to_string(), e)
}

fn small_paths(dir: &Path) -> Vec<PathBuf> {
    (0..SMALL_FILES).map(|i| dir.join(format!("d{:02}", i % SMALL_DIRS)).join(format!("f{i:05}.js"))).collect()
}

fn per_second(count: usize, started: Instant) -> f64 {
    count as f64 / started.elapsed().as_secs_f64().max(1e-9)
}

fn mib_per_second(bytes: usize, started: Instant) -> f64 {
    bytes as f64 / 1_048_576.0 / started.elapsed().as_secs_f64().max(1e-9)
}

struct Round {
    create: f64,
    stat: f64,
    read: f64,
    parallel: f64,
    delete: f64,
    write: f64,
    read_cold: f64,
    read_warm: f64,
    random_cold: Vec<f64>,
    random_warm: Vec<f64>,
    mmap: Vec<f64>,
    launch: Vec<f64>,
}

fn random_reads(path: &Path, seed: u64) -> Result<Vec<f64>> {
    let file = File::open(path).map_err(io(path))?;
    let mut rng = Rng::new(seed);
    let mut buffer = [0u8; 4096];
    let mut micros = Vec::with_capacity(RANDOM_READS);
    for _ in 0..RANDOM_READS {
        let offset = rng.below((BIG_FILE - 4096) as u64);
        let started = Instant::now();
        file.read_exact_at(&mut buffer, offset).map_err(io(path))?;
        micros.push(started.elapsed().as_secs_f64() * 1e6);
    }
    Ok(micros)
}

fn mmap_touches(path: &Path, seed: u64) -> Result<Vec<f64>> {
    use std::os::fd::AsRawFd;
    let file = File::open(path).map_err(io(path))?;
    let mut rng = Rng::new(seed);
    let mut micros = Vec::with_capacity(RANDOM_READS);
    // SAFETY: the mapping is private, read-only, of a file this function keeps open, and is
    // only read inside its bounds before being unmapped.
    unsafe {
        let base = libc::mmap(std::ptr::null_mut(), BIG_FILE, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0);
        if base == libc::MAP_FAILED {
            return Err(Error::io(path.display().to_string(), std::io::Error::last_os_error()));
        }
        libc::madvise(base, BIG_FILE, libc::MADV_RANDOM);
        let mut sum = 0u64;
        for _ in 0..RANDOM_READS {
            let page = rng.below((BIG_FILE / 4096) as u64) as usize;
            let started = Instant::now();
            sum += u64::from(std::ptr::read_volatile(base.cast::<u8>().add(page * 4096)));
            micros.push(started.elapsed().as_secs_f64() * 1e6);
        }
        std::hint::black_box(sum);
        libc::munmap(base, BIG_FILE);
    }
    Ok(micros)
}

fn evict_file(path: &Path) -> Result<()> {
    measure::evict(&File::open(path).map_err(io(path))?);
    Ok(())
}

fn round(served: &Served, seed: u64) -> Result<Round> {
    let dir = &served.dir;
    let mut rng = Rng::new(seed);
    let paths = small_paths(dir);
    let contents: Vec<Vec<u8>> = (0..SMALL_FILES)
        .map(|_| {
            let len = 1024 + rng.below(7 * 1024) as usize;
            source_text(&mut rng, len)
        })
        .collect();

    let started = Instant::now();
    for d in 0..SMALL_DIRS {
        let sub = dir.join(format!("d{d:02}"));
        fs::create_dir(&sub).map_err(io(&sub))?;
    }
    for (path, content) in paths.iter().zip(&contents) {
        fs::write(path, content).map_err(io(path))?;
    }
    let create = per_second(SMALL_FILES, started);

    let started = Instant::now();
    for path in &paths {
        fs::metadata(path).map_err(io(path))?;
    }
    let stat = per_second(SMALL_FILES, started);

    served.restart()?;
    let started = Instant::now();
    let mut buffer = Vec::with_capacity(16 << 10);
    for path in &paths {
        buffer.clear();
        File::open(path).map_err(io(path))?.read_to_end(&mut buffer).map_err(io(path))?;
    }
    let read = per_second(SMALL_FILES, started);

    served.restart()?;
    let started = Instant::now();
    std::thread::scope(|scope| -> Result<()> {
        let handles: Vec<_> = paths
            .chunks(SMALL_FILES / THREADS)
            .map(|chunk| {
                scope.spawn(move || -> Result<()> {
                    let mut buffer = Vec::with_capacity(16 << 10);
                    for path in chunk {
                        buffer.clear();
                        File::open(path).map_err(io(path))?.read_to_end(&mut buffer).map_err(io(path))?;
                    }
                    Ok(())
                })
            })
            .collect();
        handles.into_iter().try_for_each(|handle| handle.join().unwrap_or_else(|_| Err(Error::Invalid("a reader thread panicked".into()))))
    })?;
    let parallel = per_second(SMALL_FILES, started);

    let started = Instant::now();
    for path in &paths {
        fs::remove_file(path).map_err(io(path))?;
    }
    for d in 0..SMALL_DIRS {
        let sub = dir.join(format!("d{d:02}"));
        fs::remove_dir(&sub).map_err(io(&sub))?;
    }
    let delete = per_second(SMALL_FILES, started);

    // One large file of compressible, non-repeating text.
    let big = dir.join("big.bin");
    let chunk = source_text(&mut rng, 1 << 20);
    let started = Instant::now();
    let mut file = File::create(&big).map_err(io(&big))?;
    let mut block = chunk.clone();
    for index in 0..BIG_FILE >> 20 {
        // Vary every chunk so that neither deduplication nor a long match window gets a
        // repeated megabyte for free.
        for (position, byte) in (index as u64).to_le_bytes().iter().enumerate() {
            block[position * 4096] = *byte;
        }
        block.rotate_left(index % 4096 + 1);
        file.write_all(&block).map_err(io(&big))?;
    }
    file.sync_all().map_err(io(&big))?;
    drop(file);
    let write = mib_per_second(BIG_FILE, started);

    let read_all = |path: &Path| -> Result<f64> {
        let started = Instant::now();
        let mut file = File::open(path).map_err(io(path))?;
        let mut buffer = vec![0u8; 1 << 20];
        let mut total = 0;
        loop {
            let n = file.read(&mut buffer).map_err(io(path))?;
            if n == 0 {
                break;
            }
            total += n;
        }
        if total != BIG_FILE {
            return Err(Error::Integrity(format!("read {total} of {BIG_FILE} bytes")));
        }
        Ok(mib_per_second(BIG_FILE, started))
    };
    evict_file(&big)?;
    served.restart()?;
    let read_cold = read_all(&big)?;
    let read_warm = read_all(&big)?;

    evict_file(&big)?;
    served.restart()?;
    let random_cold = random_reads(&big, seed ^ 0xA5A5)?;
    // The same offsets again: now they come from the page cache.
    let random_warm = random_reads(&big, seed ^ 0xA5A5)?;

    evict_file(&big)?;
    served.restart()?;
    let mmap = mmap_touches(&big, seed ^ 0x1234)?;
    fs::remove_file(&big).map_err(io(&big))?;

    // A real executable, started from the backend.
    let source = ["/usr/bin/true", "/bin/true"].iter().map(Path::new).find(|p| p.exists()).ok_or_else(|| Error::NotFound("/usr/bin/true".into()))?;
    let program = dir.join("true");
    fs::copy(source, &program).map_err(io(&program))?;
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).map_err(io(&program))?;
    let mut launch = Vec::with_capacity(LAUNCHES);
    for _ in 0..LAUNCHES {
        let started = Instant::now();
        let status = std::process::Command::new(&program).status().map_err(io(&program))?;
        if !status.success() {
            return Err(Error::Invalid("the launched program failed".into()));
        }
        launch.push(started.elapsed().as_secs_f64() * 1e6);
    }
    fs::remove_file(&program).map_err(io(&program))?;

    Ok(Round { create, stat, read, parallel, delete, write, read_cold, read_warm, random_cold, random_warm, mmap, launch })
}

/// Measure one backend in `scratch` (a directory on the filesystem under test).
pub fn run_backend(backend: &Backend, scratch: &Path, helper: Option<&Path>, repeat: usize) -> FsResult {
    let mut result = FsResult { backend: backend.clone(), ..Default::default() };
    let outcome = (|| -> Result<Vec<Round>> {
        let dir = scratch.join(format!("fs-{}", backend.id));
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(io(&dir))?;
        }
        let work = scratch.join(format!("fs-{}-work", backend.id));
        fs::create_dir_all(&work).map_err(io(&work))?;
        let served = Served::start(backend, &dir, &work, helper)?;
        let mut rounds = Vec::new();
        for repetition in 0..repeat.max(1) {
            rounds.push(round(&served, 0xB0A7 + repetition as u64)?);
        }
        served.finish()?;
        let _ = fs::remove_dir_all(&work);
        Ok(rounds)
    })();
    match outcome {
        Ok(rounds) => {
            let of = |f: &dyn Fn(&Round) -> f64| stats::summarize(&rounds.iter().map(f).collect::<Vec<_>>());
            let all = |f: &dyn Fn(&Round) -> &Vec<f64>| stats::latency(&rounds.iter().flat_map(|r| f(r).iter().copied()).collect::<Vec<_>>());
            result.create_small = of(&|r| r.create);
            result.stat_small = of(&|r| r.stat);
            result.read_small = of(&|r| r.read);
            result.read_small_parallel = of(&|r| r.parallel);
            result.delete_small = of(&|r| r.delete);
            result.sequential_write = of(&|r| r.write);
            result.sequential_read_cold = of(&|r| r.read_cold);
            result.sequential_read_warm = of(&|r| r.read_warm);
            result.random_read_cold = all(&|r| &r.random_cold);
            result.random_read_warm = all(&|r| &r.random_warm);
            result.mmap_random_cold = all(&|r| &r.mmap);
            result.launch = all(&|r| &r.launch);
        }
        Err(e) => result.error = Some(e.to_string()),
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_text_is_deterministic_and_compressible() {
        let a = source_text(&mut Rng::new(7), 200_000);
        let b = source_text(&mut Rng::new(7), 200_000);
        assert_eq!(a, b);
        assert_eq!(a.len(), 200_000);
        let settings = slimmy_compression::Settings::default();
        let (_, packed) = slimmy_compression::compress(&settings, &a[..128 << 10]).expect("compress");
        let ratio = (128 << 10) as f64 / packed.len() as f64;
        assert!((2.0..6.0).contains(&ratio), "ratio {ratio}");
    }
}
