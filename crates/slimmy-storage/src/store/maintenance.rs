//! Statistics, integrity verification, garbage collection and log checkpoints.

use super::{Attr, FsResult, Store, db_err, index};
use crate::format::{Bytes, Hash, Kind, Op, ROOT_INO, hex, log_dir, numbered, seg_dir, seg_path};
use crate::tree::{Node, node_ops};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub files: u64,
    pub dirs: u64,
    /// Sum of file sizes.
    pub logical_bytes: u64,
    /// Bytes of blocks in use, headers included.
    pub stored_bytes: u64,
    /// What the same blocks would take without sharing identical ones (compression only).
    pub undeduplicated_bytes: u64,
    /// Uncompressed size of the distinct blocks in use (deduplication only).
    pub unique_uncompressed_bytes: u64,
    /// Blocks no file refers to any more, waiting for garbage collection.
    pub garbage_bytes: u64,
    pub blocks: u64,
    /// Everything the store occupies on disk: segments, log and index.
    pub disk_bytes: u64,
    pub segment_bytes: u64,
    pub log_bytes: u64,
    pub index_bytes: u64,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Sums {
    content: u64,
    live: u64,
}

/// See [`Store::space`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Space {
    /// Sum of the current file sizes.
    pub content_bytes: u64,
    pub segment_bytes: u64,
    /// Part of the segments that no file uses any more.
    pub waste_bytes: u64,
    /// Everything the store occupies on disk.
    pub disk_bytes: u64,
}

impl Space {
    /// Whether at least `percent` % of the blocks, and at least `bytes`, are waste.
    pub fn is_wasteful(&self, percent: u8, bytes: u64) -> bool {
        self.waste_bytes > 0 && self.waste_bytes >= bytes && self.waste_bytes.saturating_mul(100) >= self.segment_bytes.saturating_mul(percent.into())
    }
}

impl Stats {
    /// Bytes saved against storing the files as they are, all overhead included.
    pub fn saved(&self) -> u64 {
        self.logical_bytes.saturating_sub(self.disk_bytes)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyReport {
    pub blocks_checked: u64,
    pub bytes_checked: u64,
    /// Hashes (hex) of blocks that could not be read back intact.
    pub damaged_blocks: Vec<String>,
    /// Paths of files using a damaged block.
    pub damaged_files: Vec<String>,
    /// Structural problems in the index (which a rebuild fixes).
    pub inconsistencies: Vec<String>,
}

impl VerifyReport {
    pub fn is_ok(&self) -> bool {
        self.damaged_blocks.is_empty() && self.inconsistencies.is_empty()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GcReport {
    pub segments_removed: u64,
    pub blocks_moved: u64,
    pub bytes_reclaimed: u64,
}

/// Part of a segment that must be garbage for a compaction to rewrite it, unless told otherwise.
pub const DEFAULT_MIN_WASTE_PERCENT: u8 = 50;

/// Bounds of one [`Store::gc_step`], so that a mounted store is never held for long.
const STEP_COPY_BYTES: u64 = 16 << 20;
const STEP_ROWS: usize = 20_000;
const STEP_SEGMENTS: usize = 64;
/// Empty pages below which the index is not worth rewriting.
const MIN_INDEX_WASTE: u64 = 4 << 20;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GcProgress {
    /// Garbage given back so far, and in all the segments to compact.
    pub done_bytes: u64,
    pub total_bytes: u64,
}

struct Segment {
    id: u64,
    size: u64,
    live: u64,
}

/// A compaction in progress: see [`Store::gc_start`].
pub struct Compaction {
    /// Still to do, the next one last.
    segments: Vec<Segment>,
    moved_bytes: u64,
    removed_bytes: u64,
    total_bytes: u64,
    /// Blocks in use that could not be read back intact: `(segment, offset)`.
    damaged: HashSet<(u64, i64)>,
    report: GcReport,
}

impl Compaction {
    pub fn progress(&self) -> GcProgress {
        let left: u64 = self.segments.iter().map(|segment| segment.size - segment.live).sum();
        GcProgress { done_bytes: self.total_bytes - left, total_bytes: self.total_bytes }
    }
}

fn dir_size(dir: &std::path::Path) -> u64 {
    std::fs::read_dir(dir).map(|entries| entries.flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum()).unwrap_or(0)
}

/// Emit the operations recreating the whole tree held by the index.
fn dump(db: &Connection, emit: &mut dyn FnMut(&Op) -> Result<()>) -> Result<()> {
    let inos: Vec<i64> = {
        let mut stmt = db.prepare("SELECT ino FROM inodes ORDER BY ino").map_err(db_err)?;
        let rows = stmt.query_map([], |r| r.get(0)).map_err(db_err)?;
        rows.collect::<rusqlite::Result<_>>().map_err(db_err)?
    };
    for ino in inos {
        let ino = ino as u64;
        let attr = index::attr(db, ino)?.ok_or_else(|| Error::Integrity("inode vanished during checkpoint".into()))?;
        let mut xattrs = BTreeMap::new();
        for name in index::xattr_names(db, ino)? {
            if let Some(value) = index::xattr(db, ino, &name)? {
                xattrs.insert(name, value);
            }
        }
        let node = Node {
            kind: attr.kind,
            mode: attr.mode,
            uid: attr.uid,
            gid: attr.gid,
            rdev: attr.rdev,
            size: attr.size,
            nlink: attr.nlink,
            atime: attr.atime,
            mtime: attr.mtime,
            ctime: attr.ctime,
            target: index::target(db, ino)?,
            blocks: index::extents(db, ino)?.into_iter().collect(),
            xattrs,
        };
        for op in node_ops(ino, &node) {
            emit(&op)?;
        }
    }
    let mut stmt = db.prepare("SELECT parent, name, ino FROM dirents ORDER BY parent, name").map_err(db_err)?;
    let mut rows = stmt.query([]).map_err(db_err)?;
    while let Some(row) = rows.next().map_err(db_err)? {
        let (p, n, ino): (i64, Vec<u8>, i64) = (row.get(0).map_err(db_err)?, row.get(1).map_err(db_err)?, row.get(2).map_err(db_err)?);
        emit(&Op::Ln { p: p as u64, n: Bytes(n), ino: ino as u64 })?;
    }
    Ok(())
}

/// Callback of [`Store::walk`]: the entry's path as components, and its attributes.
pub type Visitor<'a> = dyn FnMut(&[Vec<u8>], &Attr) -> Result<()> + 'a;

impl Store {
    /// The number of entries (files, directories, links): one cheap query, nothing flushed.
    pub fn entry_count(&self) -> Result<u64> {
        index::count(&self.db, "SELECT COUNT(*) FROM inodes")
    }

    /// What the store holds and takes, cheap enough to ask for regularly. Writes nothing, so
    /// what was written in the last seconds may be missing.
    pub fn space(&self) -> Result<Space> {
        let sums = match self.sums.get() {
            Some(sums) => sums,
            None => Sums {
                content: index::count(&self.db, "SELECT SUM(size) FROM inodes WHERE kind = 'f'")?,
                live: index::count(&self.db, "SELECT SUM(clen + 52) FROM chunks WHERE refs > 0")?,
            },
        };
        self.sums.set(Some(sums));
        let segment_bytes = dir_size(&seg_dir(&self.dir));
        let index_bytes: u64 = ["index.db", "index.db-wal"].iter().filter_map(|f| std::fs::metadata(self.dir.join(f)).ok()).map(|m| m.len()).sum();
        Ok(Space {
            content_bytes: sums.content,
            segment_bytes,
            waste_bytes: segment_bytes.saturating_sub(sums.live),
            disk_bytes: segment_bytes + dir_size(&log_dir(&self.dir)) + index_bytes,
        })
    }

    /// Sum of the file sizes below a directory. A file with several names counts once.
    pub fn content_below(&self, dir: u64) -> Result<u64> {
        let sql = "WITH RECURSIVE below(ino) AS (
                       SELECT ?1 UNION SELECT d.ino FROM dirents d JOIN below b ON d.parent = b.ino
                   ) SELECT COALESCE(SUM(i.size), 0) FROM below b JOIN inodes i ON i.ino = b.ino WHERE i.kind = 'f'";
        self.db.query_row(sql, [dir as i64], |r| r.get::<_, i64>(0)).map(|n| n.max(0) as u64).map_err(db_err)
    }

    pub fn stats(&mut self) -> Result<Stats> {
        self.seg.flush()?;
        self.log.flush()?;
        let db = &self.db;
        let segment_bytes = dir_size(&seg_dir(&self.dir));
        let log_bytes = dir_size(&log_dir(&self.dir));
        let index_bytes = ["index.db", "index.db-wal"].iter().filter_map(|f| std::fs::metadata(self.dir.join(f)).ok()).map(|m| m.len()).sum();
        let unflushed: u64 = self.files.values().map(|s| s.size).sum::<u64>();
        let flushed_of_open: u64 = {
            let mut total = 0;
            for ino in self.files.keys() {
                total += index::attr(db, *ino)?.map(|a| a.size).unwrap_or(0);
            }
            total
        };
        Ok(Stats {
            files: index::count(db, "SELECT COUNT(*) FROM inodes WHERE kind != 'd'")?,
            dirs: index::count(db, "SELECT COUNT(*) FROM inodes WHERE kind = 'd'")?,
            logical_bytes: index::count(db, "SELECT SUM(size) FROM inodes WHERE kind = 'f'")? + unflushed - flushed_of_open.min(unflushed),
            stored_bytes: index::count(db, "SELECT SUM(clen + 52) FROM chunks WHERE refs > 0")?,
            undeduplicated_bytes: index::count(db, "SELECT SUM(c.clen + 52) FROM extents e JOIN chunks c ON c.hash = e.hash")?,
            unique_uncompressed_bytes: index::count(db, "SELECT SUM(ulen) FROM chunks WHERE refs > 0")?,
            garbage_bytes: index::count(db, "SELECT SUM(clen + 52) FROM chunks WHERE refs <= 0")?,
            blocks: index::count(db, "SELECT COUNT(*) FROM chunks WHERE refs > 0")?,
            disk_bytes: segment_bytes + log_bytes + index_bytes,
            segment_bytes,
            log_bytes,
            index_bytes,
        })
    }

    /// Visit every entry of the tree, parents before children. The path is given as components.
    pub fn walk(&self, visit: &mut Visitor<'_>) -> Result<()> {
        self.walk_from(ROOT_INO, visit)
    }

    /// Visit `root` and everything below it, parents before children. Paths are relative to
    /// `root`, which itself is visited with an empty path.
    pub fn walk_from(&self, root: u64, visit: &mut Visitor<'_>) -> Result<()> {
        let mut stack: Vec<(Vec<Vec<u8>>, u64)> = vec![(Vec::new(), root)];
        while let Some((path, ino)) = stack.pop() {
            let attr = self.getattr(ino).map_err(Error::from)?;
            visit(&path, &attr)?;
            if attr.kind == Kind::Dir {
                for (name, child, _) in index::list(&self.db, ino)?.into_iter().rev() {
                    let mut child_path = path.clone();
                    child_path.push(name);
                    stack.push((child_path, child));
                }
            }
        }
        Ok(())
    }

    /// Read every block in use back from disk and check the index for structural problems.
    /// `progress` receives `(bytes checked, bytes to check)` and may stop the run with an error.
    pub fn verify(&mut self, progress: &mut dyn FnMut(u64, u64) -> Result<()>) -> Result<VerifyReport> {
        self.sync()?;
        let mut report = VerifyReport::default();
        let total = index::count(&self.db, "SELECT SUM(clen + 52) FROM chunks WHERE refs > 0")?;
        let mut cursor = (0i64, -1i64);
        let mut damaged: HashSet<Hash> = HashSet::new();
        loop {
            let page: Vec<(Vec<u8>, i64, i64, i64)> = {
                let mut stmt = self
                    .db
                    .prepare_cached("SELECT hash, seg, off, clen FROM chunks WHERE refs > 0 AND (seg, off) > (?1, ?2) ORDER BY seg, off LIMIT 2000")
                    .map_err(db_err)?;
                let rows = stmt.query_map([cursor.0, cursor.1], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(db_err)?;
                rows.collect::<rusqlite::Result<_>>().map_err(db_err)?
            };
            let Some(last) = page.last() else { break };
            cursor = (last.1, last.2);
            for (hash, seg, off, clen) in page {
                let ok = matches!(self.reader.read(seg as u64, off as u64), Ok((header, _)) if header.hash[..] == hash[..]);
                if !ok {
                    report.damaged_blocks.push(hex(&hash));
                    if let Ok(h) = hash.try_into() {
                        damaged.insert(h);
                    }
                }
                report.blocks_checked += 1;
                report.bytes_checked += index::stored_len(clen as u64);
            }
            progress(report.bytes_checked, total)?;
        }
        if !damaged.is_empty() {
            let mut affected: HashSet<u64> = HashSet::new();
            for hash in &damaged {
                let mut stmt = self.db.prepare_cached("SELECT DISTINCT ino FROM extents WHERE hash = ?1").map_err(db_err)?;
                let rows = stmt.query_map([&hash[..]], |r| r.get::<_, i64>(0)).map_err(db_err)?;
                affected.extend(rows.filter_map(|r| r.ok()).map(|i| i as u64));
            }
            let mut files = Vec::new();
            self.walk(&mut |path, attr| {
                if affected.contains(&attr.ino) {
                    files.push(path.iter().map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("/"));
                }
                Ok(())
            })?;
            report.damaged_files = files;
        }
        let checks = [
            ("file blocks pointing to unknown data", "SELECT COUNT(*) FROM extents e LEFT JOIN chunks c ON c.hash = e.hash WHERE c.hash IS NULL"),
            (
                "blocks with a wrong reference count",
                "SELECT COUNT(*) FROM chunks c LEFT JOIN (SELECT hash, COUNT(*) AS used FROM extents GROUP BY hash) e ON e.hash = c.hash
                 WHERE c.refs != COALESCE(e.used, 0)",
            ),
            ("names pointing to unknown inodes", "SELECT COUNT(*) FROM dirents d LEFT JOIN inodes i ON i.ino = d.ino WHERE i.ino IS NULL"),
            (
                "files with a wrong link count",
                "SELECT COUNT(*) FROM inodes i WHERE kind != 'd' AND nlink != (SELECT COUNT(*) FROM dirents d WHERE d.ino = i.ino)",
            ),
            ("blocks past the end of their file", "SELECT COUNT(*) FROM extents e JOIN inodes i ON i.ino = e.ino WHERE e.idx * ?1 >= i.size"),
        ];
        for (what, sql) in checks {
            let n: i64 = if sql.contains("?1") {
                self.db.query_row(sql, [self.params.block_size as i64], |r| r.get(0)).map_err(db_err)?
            } else {
                self.db.query_row(sql, [], |r| r.get(0)).map_err(db_err)?
            };
            // Open-but-unlinked files legitimately have no name.
            let open_orphans = self.files.values().filter(|s| s.handles > 0).count() as i64;
            if n > 0 && !(what.starts_with("files with a wrong link") && n <= open_orphans) {
                report.inconsistencies.push(format!("{n} {what}"));
            }
        }
        Ok(report)
    }

    /// Reclaim the space of blocks nothing refers to, all at once. See [`Store::gc_start`].
    pub fn gc(&mut self) -> Result<GcReport> {
        self.gc_with(DEFAULT_MIN_WASTE_PERCENT, &mut |_| Ok(()))
    }

    /// Like [`Store::gc`] for the segments of which at least `min_waste_percent` is garbage.
    /// `progress` is called between batches and may stop the pass with an error: what was
    /// done until then stays done, and another pass goes on from there.
    pub fn gc_with(&mut self, min_waste_percent: u8, progress: &mut dyn FnMut(&GcProgress) -> Result<()>) -> Result<GcReport> {
        let mut pass = self.gc_start(min_waste_percent)?;
        progress(&pass.progress())?;
        while self.gc_step(&mut pass)? {
            progress(&pass.progress())?;
        }
        self.gc_finish(pass)
    }

    /// Plan a compaction: the segments of which at least `min_waste_percent` is garbage. Then
    /// call [`Store::gc_step`] until it returns false, and [`Store::gc_finish`]. Nothing is lost
    /// if the pass is given up in between, or if the store is used between the steps.
    ///
    /// Live blocks are copied forward, the copies and the updated index are made durable, and
    /// only then is the old segment deleted. A block that is still referenced is therefore never
    /// removed.
    pub fn gc_start(&mut self, min_waste_percent: u8) -> Result<Compaction> {
        self.sync()?;
        let mut live: HashMap<u64, u64> = HashMap::new();
        {
            let mut stmt = self.db.prepare("SELECT seg, SUM(clen + 52) FROM chunks WHERE refs > 0 GROUP BY seg").map_err(db_err)?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).map_err(db_err)?;
            for row in rows {
                let (seg, bytes) = row.map_err(db_err)?;
                live.insert(seg as u64, bytes as u64);
            }
        }
        let mut segments = Vec::new();
        for id in numbered(&seg_dir(&self.dir), "seg")? {
            let size = std::fs::metadata(seg_path(&self.dir, id)).map(|m| m.len()).unwrap_or(0);
            let live = live.get(&id).copied().unwrap_or(0).min(size);
            if size > 0 && (size - live) * 100 >= size * u64::from(min_waste_percent.clamp(1, 100)) {
                segments.push(Segment { id, size, live });
            }
        }
        // Blocks are appended to the newest segment: go on in another one to give it back too.
        if segments.iter().any(|segment| segment.id == self.seg.position().0) {
            self.seg.rotate()?;
        }
        // The emptiest first. Those with nothing left cost no copy, which matters on a full disk:
        // they make the room that the copies of the others need.
        segments.sort_by_key(|segment| std::cmp::Reverse((segment.live * 1000 / segment.size, segment.id)));
        let total_bytes = segments.iter().map(|segment| segment.size - segment.live).sum();
        Ok(Compaction { segments, moved_bytes: 0, removed_bytes: 0, total_bytes, damaged: HashSet::new(), report: GcReport::default() })
    }

    /// Do one bounded part of a compaction, durable when this returns. False when nothing is
    /// left to do.
    pub fn gc_step(&mut self, pass: &mut Compaction) -> Result<bool> {
        let (mut copied, mut forgotten, mut emptied) = (0u64, 0usize, Vec::new());
        while copied < STEP_COPY_BYTES && forgotten < STEP_ROWS && emptied.len() < STEP_SEGMENTS {
            let Some(segment) = pass.segments.last() else { break };
            let id = segment.id;
            let moved = self.move_blocks(id, STEP_COPY_BYTES - copied, pass)?;
            copied += moved;
            if moved > 0 {
                continue; // Until a look at the segment finds no block in use.
            }
            let gone = self.forget_garbage(id, STEP_ROWS - forgotten)?;
            forgotten += gone;
            if gone == 0 {
                emptied.push(id);
                pass.segments.pop();
            }
        }
        // The copies and the index must be durable before any old segment disappears.
        self.sync()?;
        self.commit()?;
        self.checkpoint_index()?;
        for id in emptied {
            let left = self.db.query_row("SELECT EXISTS(SELECT 1 FROM chunks WHERE seg = ?1)", [id as i64], |r| r.get(0)).map_err(db_err)?;
            if left {
                continue; // A damaged block that a file still uses.
            }
            self.reader.forget(id);
            let path = seg_path(&self.dir, id);
            let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            if std::fs::remove_file(&path).is_ok() {
                pass.report.segments_removed += 1;
                pass.removed_bytes += size;
            }
        }
        Ok(!pass.segments.is_empty())
    }

    /// Copy blocks in use out of a segment, up to about `budget` bytes. Returns the bytes copied.
    fn move_blocks(&mut self, id: u64, budget: u64, pass: &mut Compaction) -> Result<u64> {
        let blocks: Vec<(Vec<u8>, i64, i64)> = {
            let sql = "SELECT hash, off, clen + 52 FROM chunks WHERE seg = ?1 AND refs > 0 ORDER BY off";
            let mut stmt = self.db.prepare_cached(sql).map_err(db_err)?;
            let mut rows = stmt.query([id as i64]).map_err(db_err)?;
            let (mut page, mut bytes) = (Vec::new(), 0);
            while bytes < budget
                && let Some(row) = rows.next().map_err(db_err)?
            {
                let block: (Vec<u8>, i64, i64) = (row.get(0).map_err(db_err)?, row.get(1).map_err(db_err)?, row.get(2).map_err(db_err)?);
                bytes += block.2 as u64;
                page.push(block);
            }
            page
        };
        let mut copied = 0;
        for (hash, off, stored) in blocks {
            // Never propagate a damaged block as if it were good: it stays, and so does its segment.
            let intact = self.reader.read_raw(id, off as u64).and_then(|(header, payload)| header.open(&payload).map(|_| (header, payload)));
            let (header, payload) = match intact {
                Ok(block) => block,
                Err(error) => {
                    if pass.damaged.insert((id, off)) {
                        tracing::error!(segment = id, offset = off, %error, "a damaged block was left where it is");
                    }
                    continue;
                }
            };
            self.mark_unsynced();
            let (seg, new_off) = self.seg.append(&header, &payload)?;
            self.db
                .prepare_cached("UPDATE chunks SET seg = ?1, off = ?2 WHERE hash = ?3")
                .and_then(|mut stmt| stmt.execute(rusqlite::params![seg as i64, new_off as i64, hash]))
                .map_err(db_err)?;
            copied += stored as u64;
            pass.report.blocks_moved += 1;
        }
        pass.moved_bytes += copied;
        Ok(copied)
    }

    /// Drop up to `limit` index entries of blocks nothing refers to in a segment.
    fn forget_garbage(&mut self, id: u64, limit: usize) -> Result<usize> {
        self.db
            .prepare_cached("DELETE FROM chunks WHERE hash IN (SELECT hash FROM chunks WHERE seg = ?1 AND refs <= 0 LIMIT ?2)")
            .and_then(|mut stmt| stmt.execute([id as i64, limit as i64]))
            .map_err(db_err)
    }

    /// End a compaction: shrink the log and the index, which described what is gone.
    pub fn gc_finish(&mut self, pass: Compaction) -> Result<GcReport> {
        let Compaction { mut report, moved_bytes, removed_bytes, damaged, .. } = pass;
        report.bytes_reclaimed = removed_bytes.saturating_sub(moved_bytes);
        if report.segments_removed > 0 {
            let before = self.metadata_bytes();
            // Neither is needed for the store to be right, and a full disk may have no room for
            // the new copy: the next pass tries again.
            // Rewriting the log takes time that file operations spend waiting: only for a gain.
            let rewritten = self.log_exceeds(1 << 20, 2).and_then(|worth| if worth { self.checkpoint_log() } else { Ok(()) });
            if let Err(error) = rewritten {
                tracing::warn!(%error, "the metadata log could not be rewritten after a compaction");
            }
            if let Err(error) = self.shrink_index() {
                tracing::warn!(%error, "the index could not be made smaller after a compaction");
            }
            report.bytes_reclaimed += before.saturating_sub(self.metadata_bytes());
        }
        if !damaged.is_empty() {
            return Err(Error::Integrity(format!("{} damaged blocks were left in place; run a verification to see the files", damaged.len())));
        }
        Ok(report)
    }

    fn metadata_bytes(&self) -> u64 {
        let index: u64 = ["index.db", "index.db-wal"].iter().filter_map(|f| std::fs::metadata(self.dir.join(f)).ok()).map(|m| m.len()).sum();
        index + dir_size(&log_dir(&self.dir))
    }

    /// Give back the pages of the index that hold nothing, when they are most of it.
    fn shrink_index(&mut self) -> Result<()> {
        let pragma = |name: &str| index::count(&self.db, &format!("SELECT * FROM pragma_{name}"));
        let (free, pages, page_size) = (pragma("freelist_count")?, pragma("page_count")?, pragma("page_size")?);
        if free * page_size < MIN_INDEX_WASTE || free * 2 < pages {
            return Ok(());
        }
        self.commit()?;
        self.db.execute_batch("COMMIT").map_err(db_err)?;
        let shrunk = self.db.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE)").map_err(db_err);
        self.db.execute_batch("BEGIN").map_err(db_err)?;
        shrunk
    }

    /// Make the index durable: committed, and in the database file itself.
    fn checkpoint_index(&mut self) -> Result<()> {
        self.db.execute_batch("COMMIT").map_err(db_err)?;
        let busy = self.db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get::<_, i64>(0)).map_err(db_err);
        self.db.execute_batch("BEGIN").map_err(db_err)?;
        if busy? != 0 {
            return Err(Error::Db("the index could not be written out".into()));
        }
        Ok(())
    }

    /// Whether the log takes more than `floor` bytes and `times` what it needs (an estimate).
    pub(super) fn log_exceeds(&self, floor: u64, times: u64) -> Result<bool> {
        let log_bytes = dir_size(&log_dir(&self.dir));
        let inodes = index::count(&self.db, "SELECT COUNT(*) FROM inodes")?;
        let extents = index::count(&self.db, "SELECT COUNT(*) FROM extents")?;
        let compact = inodes * 300 + extents * 80;
        Ok(log_bytes > floor && log_bytes > compact * times)
    }

    /// Rewrite the log as a compact description of the current tree.
    pub fn checkpoint_log(&mut self) -> Result<()> {
        self.commit()?;
        // The index must be durable before the log that could rebuild older states goes away.
        self.checkpoint_index()?;
        let db = &self.db;
        self.log.checkpoint(|emit| dump(db, emit))?;
        Ok(())
    }

    /// Hash of the current content of a file, for comparisons that do not trust the index.
    pub fn content_hash(&mut self, ino: u64) -> FsResult<Hash> {
        let size = self.getattr(ino)?.size;
        let mut hasher = blake3::Hasher::new();
        let step = self.block_size() * 4;
        let mut offset = 0;
        while offset < size {
            let data = self.read(ino, offset, step as usize)?;
            if data.is_empty() {
                break;
            }
            hasher.update(&data);
            offset += data.len() as u64;
        }
        Ok(*hasher.finalize().as_bytes())
    }
}
