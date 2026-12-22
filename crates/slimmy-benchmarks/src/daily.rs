//! What Slimmy costs from one day to the next, beside the single operations: folders that
//! nobody uses, folders that are rebuilt again and again, and several threads reading at once.

use crate::backend::{Backend, Served};
use crate::fsops::source_text;
use crate::measure;
use crate::stats::{self, Latency, Rng, Summary};
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use slimmy_storage::Store;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Files in each folder of the idle benchmark. Nothing reads them: they give the store an index.
const IDLE_FILES: usize = 200;
/// Between the last mount and the first measurement, for what starting up leaves to write.
const SETTLE: Duration = Duration::from_secs(12);
/// Pause between two writes of the program whose syncs are timed.
const PROBE_PAUSE: Duration = Duration::from_millis(50);
/// A build output: this many files of this size, all of them rewritten by each rebuild.
const OBJECTS: usize = 400;
const OBJECT_BYTES: usize = 160 << 10;
const READ_FILES: usize = 5000;
const READ_DIRS: usize = 50;
const THREADS: [usize; 4] = [1, 2, 4, 8];

fn io(path: &Path) -> impl Fn(std::io::Error) -> Error + '_ {
    move |e| Error::io(path.display().to_string(), e)
}

fn fresh(dir: &Path) -> Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(io(dir))?;
    }
    fs::create_dir_all(dir).map_err(io(dir))
}

// ───────────────────────────── Folders nobody uses ─────────────────────────────

/// A number of mounted folders that nobody touches. Everything but the last two is the sum over
/// the processes that serve them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct IdleResult {
    pub folders: usize,
    pub seconds: u64,
    /// Written to storage, as the kernel accounts it (`/proc/<pid>/io`).
    pub written_kib_s: Summary,
    pub wakeups_s: Summary,
    pub cpu_percent: Summary,
    /// Proportional resident memory: shared pages are divided among their users.
    pub memory_mib: Summary,
    /// Flushes of the whole disk, whoever asked for them, when the kernel counts them.
    pub disk_flushes_s: Summary,
    /// Another program writing 4 KiB and calling `fsync`, again and again, meanwhile.
    pub sync: Latency,
    pub error: Option<String>,
}

#[derive(Default, Clone, Copy)]
struct Activity {
    written: u64,
    wakeups: u64,
    cpu_ticks: u64,
    pss_kib: u64,
}

/// The number after `name` in a `/proc` file made of `name: value` lines.
fn field(text: &str, name: &str) -> Option<u64> {
    text.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(':')?.split_whitespace().next()?.parse().ok())
}

fn activity(pid: u32) -> Option<Activity> {
    let read = |name: &str| fs::read_to_string(format!("/proc/{pid}/{name}")).ok();
    let wakeups = fs::read_dir(format!("/proc/{pid}/task"))
        .ok()?
        .flatten()
        .filter_map(|task| field(&fs::read_to_string(task.path().join("status")).ok()?, "voluntary_ctxt_switches"))
        .sum();
    // The name of the program, in brackets, may hold spaces: count the fields after it.
    let stat = read("stat")?;
    let ticks: Vec<u64> = stat.rsplit_once(") ")?.1.split(' ').skip(11).take(2).filter_map(|v| v.parse().ok()).collect();
    Some(Activity {
        written: field(&read("io")?, "write_bytes")?,
        wakeups,
        cpu_ticks: ticks.iter().sum(),
        pss_kib: read("smaps_rollup").and_then(|text| field(&text, "Pss")).unwrap_or(0),
    })
}

fn total_activity(pids: &[u32]) -> Result<Activity> {
    pids.iter().try_fold(Activity::default(), |sum, &pid| {
        let one = activity(pid).ok_or_else(|| Error::Unsupported("the activity of a process (/proc) cannot be read here".into()))?;
        Ok(Activity {
            written: sum.written + one.written,
            wakeups: sum.wakeups + one.wakeups,
            cpu_ticks: sum.cpu_ticks + one.cpu_ticks,
            pss_kib: sum.pss_kib + one.pss_kib,
        })
    })
}

/// Flush requests completed so far by the disk that holds `path`.
#[cfg(target_os = "linux")]
fn disk_flushes(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    let dev = fs::metadata(path).ok()?.dev();
    let mut device = fs::canonicalize(format!("/sys/dev/block/{}:{}", libc::major(dev), libc::minor(dev))).ok()?;
    if device.join("partition").exists() {
        device.pop();
    }
    fs::read_to_string(device.join("stat")).ok()?.split_whitespace().nth(15)?.parse().ok()
}

#[cfg(not(target_os = "linux"))]
fn disk_flushes(_: &Path) -> Option<u64> {
    None
}

fn sync_probe(file: &Path, length: Duration) -> Result<Vec<f64>> {
    let mut out = File::create(file).map_err(io(file))?;
    let block = [0x5Au8; 4096];
    let mut micros = Vec::new();
    let end = Instant::now() + length;
    while Instant::now() < end {
        let started = Instant::now();
        out.write_all(&block).and_then(|()| out.sync_all()).map_err(io(file))?;
        micros.push(started.elapsed().as_secs_f64() * 1e6);
        std::thread::sleep(PROBE_PAUSE);
    }
    fs::remove_file(file).map_err(io(file))?;
    Ok(micros)
}

/// `folders` mounted folders, each with a store of its own, left alone for `seconds`.
pub fn idle(folders: usize, seconds: u64, scratch: &Path, helper: Option<&Path>, repeat: usize) -> IdleResult {
    let mut result = IdleResult { folders, seconds, ..Default::default() };
    let outcome = (|| -> Result<()> {
        let base = scratch.join("idle");
        fresh(&base)?;
        let mut served = Vec::new();
        for index in 0..folders {
            let work = base.join(format!("work-{index}"));
            fs::create_dir_all(&work).map_err(io(&work))?;
            let one = Served::start(&Backend::fuse("zstd", 3), &base.join(format!("folder-{index}")), &work, helper)?;
            let mut rng = Rng::new(0x1D7E + index as u64);
            for file in 0..IDLE_FILES {
                let path = one.dir.join(format!("f{file:03}.js"));
                fs::write(&path, source_text(&mut rng, 4096)).map_err(io(&path))?;
            }
            served.push(one);
        }
        let pids: Vec<u32> = served.iter().filter_map(Served::pid).collect();
        std::thread::sleep(SETTLE);
        let length = Duration::from_secs(seconds.max(1));
        // SAFETY: sysconf only reads a constant of the system.
        let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as f64;
        let (mut written, mut wakeups, mut cpu, mut memory, mut flushes, mut syncs) = (vec![], vec![], vec![], vec![], vec![], vec![]);
        for _ in 0..repeat.max(1) {
            let (before, flushed, started) = (total_activity(&pids)?, disk_flushes(&base), Instant::now());
            std::thread::sleep(length);
            let (after, taken) = (total_activity(&pids)?, started.elapsed().as_secs_f64());
            written.push((after.written - before.written) as f64 / 1024.0 / taken);
            wakeups.push(after.wakeups.saturating_sub(before.wakeups) as f64 / taken);
            cpu.push((after.cpu_ticks - before.cpu_ticks) as f64 / ticks_per_second / taken * 100.0);
            memory.push(after.pss_kib as f64 / 1024.0);
            flushes.extend(disk_flushes(&base).zip(flushed).map(|(now, then)| now.saturating_sub(then) as f64 / taken));
            // Apart from the figures above, which the probe would disturb.
            syncs.extend(sync_probe(&base.join("probe"), length)?);
        }
        result.written_kib_s = stats::summarize(&written);
        result.wakeups_s = stats::summarize(&wakeups);
        result.cpu_percent = stats::summarize(&cpu);
        result.memory_mib = stats::summarize(&memory);
        result.disk_flushes_s = stats::summarize(&flushes);
        result.sync = stats::latency(&syncs);
        for one in served {
            one.finish()?;
        }
        fs::remove_dir_all(&base).map_err(io(&base))
    })();
    result.error = outcome.err().map(|e| e.to_string());
    result
}

// ───────────────────────────── Folders rebuilt again and again ─────────────────────────────

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Rebuild {
    pub wall_ms: f64,
    pub disk_bytes: u64,
    /// Sent to storage by the process that serves the folder, or by the rebuild itself on the
    /// original filesystem.
    pub written_bytes: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ChurnResult {
    pub backend: Backend,
    pub files: usize,
    pub logical_bytes: u64,
    /// The first one fills an empty folder.
    pub rebuilds: Vec<Rebuild>,
    pub compact_ms: Option<f64>,
    pub compacted_bytes: Option<u64>,
    pub error: Option<String>,
}

/// Rewrite the same files `rebuilds` times with new content, as a compiler does with its output
/// after a change that reaches everything, then compact the store.
pub fn churn(backend: &Backend, rebuilds: usize, scratch: &Path, helper: Option<&Path>) -> ChurnResult {
    let mut result =
        ChurnResult { backend: backend.clone(), files: OBJECTS, logical_bytes: (OBJECTS * OBJECT_BYTES) as u64, ..Default::default() };
    let outcome = (|| -> Result<()> {
        let base = scratch.join(format!("churn-{}", backend.id));
        fresh(&base)?;
        let served = Served::start(backend, &base.join("target"), &base, helper)?;
        let written = || match served.pid() {
            Some(pid) => activity(pid).map(|a| a.written),
            None => measure::own_written_bytes(),
        };
        let mut rng = Rng::new(0xC0DE);
        for _ in 0..rebuilds.max(1) {
            let contents: Vec<Vec<u8>> = (0..OBJECTS).map(|_| source_text(&mut rng, OBJECT_BYTES)).collect();
            let (before, started) = (written(), Instant::now());
            for (index, content) in contents.iter().enumerate() {
                let path = served.dir.join(format!("unit-{index:03}.o"));
                fs::write(&path, content).map_err(io(&path))?;
            }
            let wall_ms = started.elapsed().as_secs_f64() * 1000.0;
            for index in 0..OBJECTS {
                let path = served.dir.join(format!("unit-{index:03}.o"));
                File::open(&path).and_then(|file| file.sync_all()).map_err(io(&path))?;
            }
            result.rebuilds.push(Rebuild {
                wall_ms,
                disk_bytes: served.physical_bytes(),
                written_bytes: written().zip(before).map(|(after, before)| after.saturating_sub(before)),
            });
        }
        if let Some((store_dir, config)) = served.release() {
            let started = Instant::now();
            let mut store = Store::open(&store_dir, config.options()?)?;
            store.gc()?;
            store.close()?;
            result.compact_ms = Some(started.elapsed().as_secs_f64() * 1000.0);
            result.compacted_bytes = Some(measure::disk_usage(&store_dir).1);
        }
        served.finish()?;
        fs::remove_dir_all(&base).map_err(io(&base))
    })();
    result.error = outcome.err().map(|e| e.to_string());
    result
}

// ───────────────────────────── Several threads reading ─────────────────────────────

/// Reading many small files with a number of threads, in files per second.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ThreadsResult {
    pub backend: Backend,
    pub threads: usize,
    /// Just after the folder was mounted: every read reaches the process that serves it. The
    /// original filesystem answers from the page cache.
    pub first: Summary,
    /// The same files once more.
    pub again: Summary,
    pub error: Option<String>,
}

fn read_all(paths: &[PathBuf], threads: usize) -> Result<f64> {
    let started = Instant::now();
    std::thread::scope(|scope| -> Result<()> {
        let readers: Vec<_> = paths
            .chunks(paths.len().div_ceil(threads))
            .map(|share| {
                scope.spawn(move || -> Result<()> {
                    let mut buffer = Vec::with_capacity(16 << 10);
                    for path in share {
                        buffer.clear();
                        File::open(path).and_then(|mut file| file.read_to_end(&mut buffer)).map_err(io(path))?;
                    }
                    Ok(())
                })
            })
            .collect();
        readers.into_iter().try_for_each(|reader| reader.join().unwrap_or_else(|_| Err(Error::Invalid("a reader thread panicked".into()))))
    })?;
    Ok(paths.len() as f64 / started.elapsed().as_secs_f64().max(1e-9))
}

pub fn threads(backend: &Backend, scratch: &Path, helper: Option<&Path>, repeat: usize) -> Vec<ThreadsResult> {
    let mut results: Vec<ThreadsResult> =
        THREADS.iter().map(|&threads| ThreadsResult { backend: backend.clone(), threads, ..Default::default() }).collect();
    let outcome = (|| -> Result<()> {
        let base = scratch.join(format!("threads-{}", backend.id));
        fresh(&base)?;
        let served = Served::start(backend, &base.join("folder"), &base, helper)?;
        let mut rng = Rng::new(0x7EAD);
        let mut paths = Vec::with_capacity(READ_FILES);
        for index in 0..READ_FILES {
            let dir = served.dir.join(format!("d{:02}", index % READ_DIRS));
            fs::create_dir_all(&dir).map_err(io(&dir))?;
            let path = dir.join(format!("f{index:05}.js"));
            let length = 1024 + rng.below(7 * 1024) as usize;
            fs::write(&path, source_text(&mut rng, length)).map_err(io(&path))?;
            paths.push(path);
        }
        for result in &mut results {
            let (mut first, mut again) = (vec![], vec![]);
            for _ in 0..repeat.max(1) {
                served.restart()?;
                first.push(read_all(&paths, result.threads)?);
                again.push(read_all(&paths, result.threads)?);
            }
            result.first = stats::summarize(&first);
            result.again = stats::summarize(&again);
        }
        served.finish()?;
        fs::remove_dir_all(&base).map_err(io(&base))
    })();
    if let Err(error) = outcome {
        for result in results.iter_mut().filter(|r| r.first.n == 0) {
            result.error = Some(error.to_string());
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_original_filesystem_goes_through_every_benchmark() {
        let scratch = tempfile::tempdir().expect("tempdir");
        let churned = churn(&Backend::original(), 2, scratch.path(), None);
        assert_eq!((churned.rebuilds.len(), churned.error, churned.compact_ms), (2, None, None));
        let read = threads(&Backend::original(), scratch.path(), None, 1);
        assert!(read.iter().all(|r| r.error.is_none() && r.first.median > 0.0 && r.again.n == 1), "{read:?}");
        assert_eq!(fs::read_dir(scratch.path()).expect("scratch").count(), 0, "nothing is left behind");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn the_activity_of_a_process_is_read() {
        // A program that has just started may not have slept yet: without this, no wake-up to count.
        std::thread::sleep(std::time::Duration::from_millis(1));
        let own = activity(std::process::id()).expect("own activity");
        assert!(own.wakeups > 0 && own.pss_kib > 0, "wake-ups: {}, memory: {} KiB", own.wakeups, own.pss_kib);
        assert_eq!(field("read_bytes: 12\nwrite_bytes: 34\n", "write_bytes"), Some(34));
        assert_eq!(field("Pss_Dirty: 1 kB\nPss:   7 kB\n", "Pss"), Some(7));
    }
}
