//! Measuring one target: what it holds, what it costs on disk, what it shares with the rest of
//! the machine. Metadata only, except for the bounded content samples taken by `estimate`.

use crate::shared::{Shared, io_code};
use crate::walk::{Boundaries, Crossing};
use slimmy_core::Result;
use slimmy_core::model::{Blocked, CachePart, SizeInfo};
use slimmy_dedup::Candidate as DuplicateCandidate;
use slimmy_platform::fsmeta::{FileId, FileMeta, is_precompressed_name};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

/// Files below this size are not asked for their extent map: the call costs more than the
/// answer is worth.
const EXTENT_PROBE_MIN: u64 = 128 * 1024;

/// A point in a target's data, chosen so that every byte is equally likely to be picked.
#[derive(Debug, Clone)]
pub struct SamplePoint {
    pub path: PathBuf,
    pub offset: u64,
    /// Length of the file the point falls in.
    #[cfg_attr(not(test), allow(dead_code))]
    pub len: u64,
}

/// Byte-weighted systematic sampling with a bounded memory footprint: one point every `step`
/// bytes of content; when too many points accumulate, the step doubles and every other point
/// is dropped. The surviving points stay evenly spread over everything seen.
pub struct Sampler {
    budget: usize,
    step: u64,
    next: u64,
    position: u64,
    pub points: Vec<SamplePoint>,
}

impl Sampler {
    pub fn new(budget: usize, block: u64) -> Sampler {
        Sampler { budget: budget.max(1), step: block.max(1), next: 0, position: 0, points: Vec::new() }
    }

    pub fn offer(&mut self, path: &Path, len: u64) {
        let end = self.position + len;
        while self.next < end {
            self.points.push(SamplePoint { path: path.to_path_buf(), offset: self.next - self.position, len });
            self.next += self.step;
            if self.points.len() >= self.budget * 2 {
                let mut keep = false;
                self.points.retain(|_| {
                    keep = !keep;
                    keep
                });
                // An even number of points was held, the first of each pair kept: the next
                // point of the coarser grid falls exactly where the finer one was heading.
                self.step *= 2;
            }
        }
        self.position = end;
    }
}

#[derive(Debug, Default)]
pub struct Measured {
    pub size: SizeInfo,
    pub newest_mtime: Option<i64>,
    /// Inodes of this target that also have names outside it, with their allocated size.
    pub linked_outside: Vec<(FileId, u64)>,
    pub samples: Vec<SamplePoint>,
    pub duplicates: Vec<DuplicateCandidate>,
    /// The walk was interrupted; figures are partial.
    pub partial: bool,
    /// The tool caches found inside, measured on their own (also counted in `size`).
    pub caches: Vec<CachePart>,
    /// The first entry this user could neither move nor delete.
    pub blocked: Option<Blocked>,
}

pub struct Measure<'a> {
    pub shared: &'a Shared<'a>,
    pub boundaries: &'a Boundaries,
    /// Ask the filesystem which extents are shared (clones). Only useful where clones exist.
    pub probe_extents: bool,
    pub sample_budget: usize,
    pub block_size: u64,
    /// Collect duplicate candidates at least this large; `None` collects nothing.
    pub duplicate_min_size: Option<u64>,
    pub uid: u32,
    /// Cache directories the target's rule declares (`*/incremental`).
    pub caches: &'a [String],
}

impl Measure<'_> {
    pub fn run(&self, root: &Path) -> Result<Measured> {
        let mut out = Measured::default();
        let mut sampler = (self.sample_budget > 0).then(|| Sampler::new(self.sample_budget, self.block_size));
        // Inodes with several names: how many of those names were met inside this tree.
        let mut links: HashMap<FileId, (u64, u64, u64)> = HashMap::new();
        let Ok(root_md) = FileMeta::of(root) else { return Ok(out) };
        if !root_md.is_dir {
            return Ok(out);
        }
        out.size.dirs = 1;
        out.size.physical = root_md.physical;
        // Each directory with its device, its depth below the root and the cache it lies in.
        let mut stack: Vec<(PathBuf, u64, usize, Option<usize>)> = vec![(root.to_path_buf(), root_md.id.dev, 0, None)];
        while let Some((dir, dev, depth, cache)) = stack.pop() {
            if self.shared.cancel.checkpoint().is_err() {
                out.partial = true;
                break;
            }
            let entries = match std::fs::read_dir(&dir) {
                Ok(entries) => entries,
                Err(e) => {
                    self.shared.warn(io_code(&e), &dir);
                    if e.kind() == std::io::ErrorKind::PermissionDenied && out.blocked.is_none() {
                        out.blocked = Some(Blocked { path: dir.clone(), owner: None });
                    }
                    continue;
                }
            };
            let mut files = 0u64;
            let mut bytes = 0u64;
            for entry in entries {
                let Ok(entry) = entry else { continue };
                let path = entry.path();
                // DirEntry::metadata does not follow symbolic links.
                let md = match entry.metadata() {
                    Ok(md) => FileMeta::from_metadata(&path, &md),
                    Err(e) => {
                        self.shared.warn(io_code(&e), &path);
                        continue;
                    }
                };
                if md.is_dir {
                    if md.id.dev != dev && !matches!(self.boundaries.crossing(&path), Crossing::Allowed) {
                        self.shared.warn("skipped-mount", &path);
                        continue;
                    }
                    out.size.dirs += 1;
                    out.size.physical += md.physical;
                    // Root reads and deletes everything; anyone else cannot empty another
                    // user's directory.
                    if md.uid != self.uid && self.uid != 0 && out.blocked.is_none() {
                        out.blocked = Some(Blocked { path: path.clone(), owner: Some(md.uid) });
                    }
                    let cache = cache.or_else(|| {
                        let relative = path.strip_prefix(root).ok()?;
                        (depth < 3 && slimmy_ecosystems::is_cache(self.caches, relative)).then(|| {
                            out.caches.push(CachePart { path: path.clone(), ..CachePart::default() });
                            out.caches.len() - 1
                        })
                    });
                    if let Some(index) = cache {
                        out.caches[index].reclaimable += md.physical;
                    }
                    stack.push((path, md.id.dev, depth + 1, cache));
                    continue;
                }
                if md.is_symlink {
                    // The link itself is content of the tree; what it points to is not.
                    out.size.physical += md.physical;
                    if let Some(index) = cache {
                        out.caches[index].reclaimable += md.physical;
                    }
                    continue;
                }
                if !md.is_file {
                    continue;
                }
                if md.nlink > 1 {
                    let seen = links.entry(md.id).or_insert((0, md.nlink, md.physical));
                    seen.0 += 1;
                    if seen.0 > 1 {
                        continue; // another name of a file already counted
                    }
                }
                if let Some(part) = cache.map(|index| &mut out.caches[index]) {
                    part.files += 1;
                    part.newest_mtime = Some(part.newest_mtime.map_or(md.mtime, |newest| newest.max(md.mtime)));
                    // A file with other names stays on disk when this one goes.
                    if md.nlink == 1 {
                        part.reclaimable += md.physical;
                    }
                }
                files += 1;
                bytes += md.logical;
                out.size.files += 1;
                out.size.logical += md.logical;
                out.size.physical += md.physical;
                out.newest_mtime = Some(out.newest_mtime.map_or(md.mtime, |newest| newest.max(md.mtime)));
                let name = entry.file_name();
                if name.to_str().is_some_and(is_precompressed_name) {
                    out.size.precompressed += md.logical;
                }
                if self.probe_extents && md.nlink == 1 && md.logical >= EXTENT_PROBE_MIN {
                    let shared = std::fs::File::open(&path).ok().and_then(|f| slimmy_platform::extents::shared_bytes(&f)).unwrap_or(0);
                    out.size.shared += shared.min(md.physical);
                }
                if md.logical > 0 {
                    if let Some(sampler) = sampler.as_mut() {
                        sampler.offer(&path, md.logical);
                    }
                    if self.duplicate_min_size.is_some_and(|min| md.logical >= min) && md.uid == self.uid {
                        out.duplicates.push(DuplicateCandidate {
                            path,
                            id: md.id,
                            size: md.logical,
                            physical: md.physical,
                            uid: md.uid,
                            mtime: md.mtime,
                            domain: 0,
                        });
                    }
                }
            }
            self.shared.files.fetch_add(files, Ordering::Relaxed);
            self.shared.bytes.fetch_add(bytes, Ordering::Relaxed);
            self.shared.dir_seen(&dir);
        }
        for (id, (inside, nlink, physical)) in links {
            if inside < nlink {
                // Names elsewhere keep the data alive: removing this tree would not free it.
                out.size.shared += physical;
                out.linked_outside.push((id, physical));
            }
        }
        out.size.shared = out.size.shared.min(out.size.physical);
        out.samples = sampler.map(|s| s.points).unwrap_or_default();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampling_is_bounded_and_spread_over_all_content() {
        let mut sampler = Sampler::new(16, 1000);
        // 400 files of 10 000 bytes: 4 MB of content, far more than 16 points at the first step.
        for i in 0..400 {
            sampler.offer(Path::new(&format!("f{i:03}")), 10_000);
        }
        assert!(sampler.points.len() >= 16 && sampler.points.len() <= 32, "{}", sampler.points.len());
        assert!(sampler.points.iter().all(|p| p.offset < p.len));
        let index = |p: &SamplePoint| p.path.to_str().and_then(|s| s[1..].parse::<u32>().ok()).unwrap_or(0);
        let first = index(&sampler.points[0]);
        let last = index(&sampler.points[sampler.points.len() - 1]);
        assert!(first < 40 && last > 340, "points cover the beginning and the end: {first}..{last}");
        // Consecutive points are evenly spaced in the byte stream.
        let positions: Vec<u64> = sampler.points.iter().map(|p| index(p) as u64 * 10_000 + p.offset).collect();
        let gaps: Vec<u64> = positions.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.iter().all(|g| *g == gaps[0]), "{gaps:?}");
    }

    #[test]
    fn a_large_file_gets_several_points_and_empty_files_none() {
        let mut sampler = Sampler::new(64, 100);
        sampler.offer(Path::new("empty"), 0);
        sampler.offer(Path::new("big"), 1000);
        assert_eq!(sampler.points.len(), 10);
        assert!(sampler.points.iter().all(|p| p.path == Path::new("big")));
    }
}
