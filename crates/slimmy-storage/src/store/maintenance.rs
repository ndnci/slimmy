//! Statistics, integrity verification, garbage collection and log checkpoints.

use super::{Attr, FsResult, Store, db_err, index};
use crate::format::{Bytes, Hash, Kind, Op, ROOT_INO, hex, log_dir, numbered, seg_dir, seg_path};
use crate::tree::{Node, node_ops};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::collections::{BTreeMap, HashSet};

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
                "SELECT COUNT(*) FROM chunks c WHERE refs != (SELECT COUNT(*) FROM extents e WHERE e.hash = c.hash)",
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

    /// Reclaim the space of blocks nothing refers to. Segments that are mostly garbage are
    /// compacted: their live blocks are copied forward, the copies and the updated index are
    /// made durable, and only then is the old segment deleted. A block that is still referenced
    /// is therefore never removed.
    pub fn gc(&mut self) -> Result<GcReport> {
        self.sync()?;
        let mut report = GcReport::default();
        let (active, _) = self.seg.position();
        let mut removable = Vec::new();
        for id in numbered(&seg_dir(&self.dir), "seg")?.into_iter().filter(|id| *id != active) {
            let size = std::fs::metadata(seg_path(&self.dir, id)).map(|m| m.len()).unwrap_or(0);
            let live: u64 = self
                .db
                .query_row("SELECT SUM(clen + 52) FROM chunks WHERE seg = ?1 AND refs > 0", [id as i64], |r| r.get::<_, Option<i64>>(0))
                .map_err(db_err)?
                .unwrap_or(0) as u64;
            if size == 0 || live * 2 >= size {
                continue;
            }
            let moving: Vec<(Vec<u8>, i64)> = {
                let mut stmt = self.db.prepare("SELECT hash, off FROM chunks WHERE seg = ?1 AND refs > 0 ORDER BY off").map_err(db_err)?;
                let rows = stmt.query_map([id as i64], |r| Ok((r.get(0)?, r.get(1)?))).map_err(db_err)?;
                rows.collect::<rusqlite::Result<_>>().map_err(db_err)?
            };
            for (hash, off) in moving {
                let (header, payload) = self.reader.read_raw(id, off as u64)?;
                // Never propagate a damaged block as if it were good.
                header.open(&payload)?;
                self.mark_unsynced();
                let (seg, new_off) = self.seg.append(&header, &payload)?;
                self.db
                    .execute("UPDATE chunks SET seg = ?1, off = ?2 WHERE hash = ?3", rusqlite::params![seg as i64, new_off as i64, hash])
                    .map_err(db_err)?;
                report.blocks_moved += 1;
            }
            self.db.execute("DELETE FROM chunks WHERE seg = ?1 AND refs <= 0", [id as i64]).map_err(db_err)?;
            removable.push((id, size - live));
        }
        if removable.is_empty() {
            return Ok(report);
        }
        // Make the copies and the index durable before any old segment disappears, and rewrite
        // the log, which still names the blocks about to go.
        self.sync()?;
        self.checkpoint_log()?;
        for (id, reclaimed) in removable {
            let still_used: i64 = self.db.query_row("SELECT COUNT(*) FROM chunks WHERE seg = ?1", [id as i64], |r| r.get(0)).map_err(db_err)?;
            if still_used > 0 {
                continue;
            }
            self.reader.forget(id);
            if std::fs::remove_file(seg_path(&self.dir, id)).is_ok() {
                report.segments_removed += 1;
                report.bytes_reclaimed += reclaimed;
            }
        }
        Ok(report)
    }

    pub(super) fn log_needs_checkpoint(&self) -> Result<bool> {
        let log_bytes = dir_size(&log_dir(&self.dir));
        let inodes = index::count(&self.db, "SELECT COUNT(*) FROM inodes")?;
        let extents = index::count(&self.db, "SELECT COUNT(*) FROM extents")?;
        let compact = inodes * 300 + extents * 80;
        Ok(log_bytes > 8 << 20 && log_bytes > compact * 4)
    }

    /// Rewrite the log as a compact description of the current tree.
    pub fn checkpoint_log(&mut self) -> Result<()> {
        self.commit()?;
        // The index must be durable before the log that could rebuild older states goes away.
        self.db.execute_batch("COMMIT; PRAGMA wal_checkpoint(TRUNCATE); BEGIN").map_err(db_err)?;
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
