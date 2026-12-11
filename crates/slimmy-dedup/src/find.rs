use slimmy_core::progress::{CancelToken, Progress, ProgressSink, Throttle};
use slimmy_core::{Error, Result};
use slimmy_platform::fsmeta::{FileId, FileMeta};
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// A regular file to consider. One candidate per inode: several names of the same inode are
/// one file, not duplicates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub path: PathBuf,
    pub id: FileId,
    pub size: u64,
    /// Bytes allocated on disk.
    pub physical: u64,
    pub uid: u32,
    /// Modification time when the candidate was recorded; a file that changed since is dropped.
    pub mtime: i64,
    /// Files can only ever share storage inside one domain (a volume that supports clones, or
    /// one compressed store). Assigned by the caller.
    pub domain: u32,
}

/// Files with identical content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub hash: [u8; 32],
    pub size: u64,
    pub files: Vec<Candidate>,
}

impl Group {
    pub fn hash_hex(&self) -> String {
        self.hash.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Files of the group by sharing domain, keeping only domains with something to merge.
    pub fn by_domain(&self) -> Vec<Vec<&Candidate>> {
        let mut domains: BTreeMap<u32, Vec<&Candidate>> = BTreeMap::new();
        for file in &self.files {
            domains.entry(file.domain).or_default().push(file);
        }
        domains.into_values().filter(|files| files.len() > 1).collect()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FindOptions {
    /// Smaller files are ignored: merging them saves less than it costs.
    pub min_size: u64,
    /// Bytes hashed at each end of a file by the filtering pass.
    pub partial_bytes: u64,
    pub workers: usize,
}

impl Default for FindOptions {
    fn default() -> Self {
        FindOptions { min_size: 64 * 1024, partial_bytes: 64 * 1024, workers: 4 }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FindReport {
    pub groups: Vec<Group>,
    /// Files hashed in full, and their bytes.
    pub files_hashed: u64,
    pub bytes_hashed: u64,
    /// Candidates dropped because they could not be read or changed while being examined.
    pub unreadable: u64,
    pub changed: u64,
}

fn io(path: &std::path::Path, e: std::io::Error) -> Error {
    Error::io(path.display().to_string(), e)
}

/// BLAKE3 of the first and last `partial` bytes. Cheap, and enough to tell most same-sized
/// files apart without reading them whole.
fn partial_hash(candidate: &Candidate, partial: u64) -> Result<[u8; 32]> {
    let mut file = slimmy_platform::fsmeta::open_unnoticed(&candidate.path).map_err(|e| io(&candidate.path, e))?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; partial as usize];
    let mut take = |file: &mut File, hasher: &mut blake3::Hasher| -> Result<()> {
        let mut filled = 0;
        while filled < buffer.len() {
            match file.read(&mut buffer[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(io(&candidate.path, e)),
            }
        }
        hasher.update(&buffer[..filled]);
        Ok(())
    };
    take(&mut file, &mut hasher)?;
    file.seek(SeekFrom::Start(candidate.size - partial)).map_err(|e| io(&candidate.path, e))?;
    take(&mut file, &mut hasher)?;
    Ok(*hasher.finalize().as_bytes())
}

fn full_hash(candidate: &Candidate, cancel: &CancelToken, done: &AtomicU64) -> Result<[u8; 32]> {
    let mut file = slimmy_platform::fsmeta::open_unnoticed(&candidate.path).map_err(|e| io(&candidate.path, e))?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        cancel.checkpoint()?;
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                hasher.update(&buffer[..n]);
                total += n as u64;
                done.fetch_add(n as u64, Ordering::Relaxed);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(io(&candidate.path, e)),
        }
    }
    if total != candidate.size {
        return Err(Error::Refused("the file changed while it was being read".into()));
    }
    Ok(*hasher.finalize().as_bytes())
}

/// The file is still the one that was recorded.
fn unchanged(candidate: &Candidate) -> bool {
    FileMeta::of(&candidate.path).is_ok_and(|md| md.is_file && md.id == candidate.id && md.logical == candidate.size && md.mtime == candidate.mtime)
}

enum Hashed {
    Ok([u8; 32]),
    Unreadable,
    Changed,
}

/// Run `hash` over `items` on a few threads, preserving order.
fn parallel<F>(items: &[Candidate], workers: usize, cancel: &CancelToken, hash: F) -> Result<Vec<Hashed>>
where
    F: Fn(&Candidate) -> Result<[u8; 32]> + Sync,
{
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Hashed>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    let cancelled = Mutex::new(false);
    std::thread::scope(|scope| {
        for _ in 0..workers.clamp(1, 32).min(items.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(index) else { break };
                    if cancel.checkpoint().is_err() {
                        *cancelled.lock().unwrap_or_else(|e| e.into_inner()) = true;
                        break;
                    }
                    let outcome = match hash(item) {
                        Ok(digest) if unchanged(item) => Hashed::Ok(digest),
                        Ok(_) | Err(Error::Refused(_)) => Hashed::Changed,
                        Err(Error::Cancelled) => {
                            *cancelled.lock().unwrap_or_else(|e| e.into_inner()) = true;
                            break;
                        }
                        Err(_) => Hashed::Unreadable,
                    };
                    results.lock().unwrap_or_else(|e| e.into_inner())[index] = Some(outcome);
                }
            });
        }
    });
    if *cancelled.lock().unwrap_or_else(|e| e.into_inner()) {
        return Err(Error::Cancelled);
    }
    Ok(results.into_inner().unwrap_or_else(|e| e.into_inner()).into_iter().map(|r| r.unwrap_or(Hashed::Unreadable)).collect())
}

/// Find groups of identical files among `candidates`.
///
/// Files of different owners are never grouped: sharing storage across users would let one
/// user observe (through timing and space accounting) what another one stores.
pub fn find(candidates: Vec<Candidate>, options: &FindOptions, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<FindReport> {
    let mut report = FindReport::default();
    let throttle = Throttle::new(sink);
    let mut progress = Progress { phase: "scan.duplicates".into(), ..Default::default() };
    let partial = options.partial_bytes.max(4096);

    // One candidate per inode, then by (owner, size): only same-sized files can be identical.
    let mut seen: HashSet<FileId> = HashSet::new();
    let mut by_size: BTreeMap<(u32, u64), Vec<Candidate>> = BTreeMap::new();
    for candidate in candidates {
        if candidate.size >= options.min_size.max(1) && seen.insert(candidate.id) {
            by_size.entry((candidate.uid, candidate.size)).or_default().push(candidate);
        }
    }
    drop(seen);
    by_size.retain(|_, files| files.len() > 1);

    // Partial hash, only where it is cheaper than reading everything.
    let mut survivors: Vec<Vec<Candidate>> = Vec::new();
    for ((_, size), files) in by_size {
        cancel.checkpoint()?;
        if size <= partial * 4 {
            survivors.push(files);
            continue;
        }
        let digests = parallel(&files, options.workers, cancel, |c| partial_hash(c, partial))?;
        let mut by_partial: BTreeMap<[u8; 32], Vec<Candidate>> = BTreeMap::new();
        for (file, digest) in files.into_iter().zip(digests) {
            match digest {
                Hashed::Ok(digest) => by_partial.entry(digest).or_default().push(file),
                Hashed::Unreadable => report.unreadable += 1,
                Hashed::Changed => report.changed += 1,
            }
        }
        survivors.extend(by_partial.into_values().filter(|files| files.len() > 1));
        progress.files_scanned += 1;
        throttle.tick(&mut progress);
    }

    // Full hash of what is left. The amount of work is known exactly from here on.
    let total: u64 = survivors.iter().flatten().map(|c| c.size).sum();
    progress.bytes_total = Some(total);
    let done = AtomicU64::new(0);
    let mut base = 0u64;
    for files in survivors {
        let digests = parallel(&files, options.workers, cancel, |c| full_hash(c, cancel, &done))?;
        base += files.iter().map(|c| c.size).sum::<u64>();
        // Count whole files towards progress even when a read stopped short.
        done.store(base, Ordering::Relaxed);
        let size = files[0].size;
        let mut by_hash: BTreeMap<[u8; 32], Vec<Candidate>> = BTreeMap::new();
        for (file, digest) in files.into_iter().zip(digests) {
            match digest {
                Hashed::Ok(digest) => {
                    report.files_hashed += 1;
                    report.bytes_hashed += file.size;
                    by_hash.entry(digest).or_default().push(file);
                }
                Hashed::Unreadable => report.unreadable += 1,
                Hashed::Changed => report.changed += 1,
            }
        }
        report.groups.extend(by_hash.into_iter().filter(|(_, files)| files.len() > 1).map(|(hash, files)| Group { hash, size, files }));
        progress.bytes_processed = base;
        progress.files_processed = report.files_hashed;
        throttle.tick(&mut progress);
    }
    // Biggest potential first; ties broken deterministically.
    report.groups.sort_by(|a, b| (b.size * (b.files.len() as u64 - 1)).cmp(&(a.size * (a.files.len() as u64 - 1))).then(a.hash.cmp(&b.hash)));
    progress.bytes_processed = total;
    throttle.force(&mut progress);
    Ok(report)
}
