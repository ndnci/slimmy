//! Bringing a store back to a consistent state when it is opened.

use super::{Store, db_err, index};
use crate::format::{ROOT_INO, numbered, seg_dir, seg_path};
use crate::log::{self, LogWriter};
use crate::segment::{self, SegmentWriter};
use serde::{Deserialize, Serialize};
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};

/// What had to be repaired when the store was opened.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryReport {
    /// The previous session closed the store properly.
    pub clean: bool,
    /// The index was rebuilt from the log and the segments.
    pub rebuilt_index: bool,
    /// Log records applied to an index that was behind.
    pub replayed_ops: u64,
    /// Bytes of incomplete block writes removed from the end of a segment.
    pub torn_segment_bytes: u64,
    /// The log ended with a damaged record, which was cut off.
    pub truncated_log: bool,
    /// The log was behind the index and was rewritten from it.
    pub rewrote_log: bool,
    /// Blocks written shortly before a power loss that never reached the disk. The affected
    /// ranges read as zeros.
    pub lost_blocks: u64,
    pub damaged_inodes: Vec<u64>,
    /// Files that had been deleted while open and were freed now.
    pub orphans_removed: u64,
}

impl RecoveryReport {
    pub fn lost_data(&self) -> bool {
        self.lost_blocks > 0
    }
}

impl Store {
    pub(super) fn recover(&mut self) -> Result<()> {
        let was_clean = index::get_meta(&self.db, "clean")?.unwrap_or(1) == 1;
        self.recovery = RecoveryReport { clean: was_clean, ..Default::default() };
        index::set_meta(&self.db, "clean", 0)?;
        self.db.execute_batch("COMMIT; BEGIN").map_err(db_err)?;

        self.scan_segments(!was_clean)?;
        if !was_clean {
            self.drop_lost_chunks()?;
        }

        let last_seq = index::get_meta(&self.db, "last_seq")?.unwrap_or(0) as u64;
        let empty = index::count(&self.db, "SELECT COUNT(*) FROM inodes")? == 0;
        let block_size = self.params.block_size as u64;
        let mut replayed = 0u64;
        let mut failed = false;
        let end = log::replay(&self.dir, |seq, op| {
            if empty || seq > last_seq {
                let applied = if empty { index::apply_rebuilding(&self.db, block_size, op) } else { index::apply(&self.db, block_size, op) };
                if let Err(e) = applied {
                    failed = true;
                    return Err(e);
                }
                replayed += 1;
            }
            Ok(true)
        })?;
        if failed && !empty {
            // The tail does not apply to this index: rebuild from scratch instead of trusting it.
            self.rebuild_index()?;
        } else {
            if let Some((file, offset)) = end.damaged {
                log::truncate_at(&self.dir, file, offset)?;
                self.recovery.truncated_log = true;
            }
            if empty {
                self.settle_missing_chunks()?;
            }
            self.recovery.replayed_ops = if empty { 0 } else { replayed };
            self.recovery.rebuilt_index = empty && replayed > 0;
            let seq = end.last_seq.max(last_seq);
            self.log = LogWriter::open(&self.dir, seq)?;
            if end.last_seq < last_seq {
                // The index survived a power loss that the end of the log did not.
                self.checkpoint_log()?;
                self.recovery.rewrote_log = true;
            }
        }
        self.seg = SegmentWriter::open(&self.dir, self.opts.segment_size)?;
        self.next_ino = index::count(&self.db, "SELECT MAX(ino) FROM inodes")?.max(ROOT_INO) + 1;

        // Files deleted while still open in the previous session.
        let orphans: Vec<u64> = {
            let mut stmt = self.db.prepare("SELECT ino FROM inodes WHERE nlink = 0 AND ino != ?1").map_err(db_err)?;
            let rows = stmt.query_map([ROOT_INO as i64], |r| r.get::<_, i64>(0)).map_err(db_err)?;
            rows.filter_map(|r| r.ok()).map(|i| i as u64).collect()
        };
        for ino in &orphans {
            self.record(crate::format::Op::Rm { ino: *ino }).map_err(Error::from)?;
        }
        self.recovery.orphans_removed = orphans.len() as u64;
        self.commit()
    }

    /// Index the blocks appended since the last commit and cut off any torn write.
    fn scan_segments(&mut self, verify: bool) -> Result<()> {
        let hw_seg = index::get_meta(&self.db, "seg_id")?.unwrap_or(1) as u64;
        let hw_off = index::get_meta(&self.db, "seg_off")?.unwrap_or(0) as u64;
        let ids = numbered(&seg_dir(&self.dir), "seg")?;
        let newest = ids.last().copied();
        for id in ids.into_iter().filter(|id| *id >= hw_seg) {
            let path = seg_path(&self.dir, id);
            let from = if id == hw_seg { hw_off } else { 0 };
            let len = std::fs::metadata(&path).at(&path)?.len();
            if from >= len {
                continue;
            }
            let scan = segment::scan(&path, from, verify)?;
            for (offset, header) in &scan.records {
                index::insert_chunk(&self.db, &header.hash, id, *offset, header.clen, header.ulen)?;
            }
            if scan.valid_end < scan.file_len && Some(id) == newest {
                let file = std::fs::OpenOptions::new().write(true).open(&path).at(&path)?;
                file.set_len(scan.valid_end).at(&path)?;
                file.sync_all().at(&path)?;
                self.recovery.torn_segment_bytes += scan.file_len - scan.valid_end;
            }
        }
        Ok(())
    }

    /// After an unclean shutdown, drop index entries for blocks that never reached the disk and
    /// turn the file ranges that used them into holes.
    fn drop_lost_chunks(&mut self) -> Result<()> {
        let per_segment: Vec<(u64, u64)> = {
            let mut stmt = self.db.prepare("SELECT seg, MAX(off + clen + 52) FROM chunks GROUP BY seg").map_err(db_err)?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, i64>(1)? as u64))).map_err(db_err)?;
            rows.collect::<rusqlite::Result<_>>().map_err(db_err)?
        };
        for (seg, needed) in per_segment {
            let len = std::fs::metadata(seg_path(&self.dir, seg)).map(|m| m.len()).unwrap_or(0);
            if needed <= len {
                continue;
            }
            let lost: Vec<Vec<u8>> = {
                let mut stmt = self.db.prepare("SELECT hash FROM chunks WHERE seg = ?1 AND off + clen + 52 > ?2").map_err(db_err)?;
                let rows = stmt.query_map([seg as i64, len as i64], |r| r.get(0)).map_err(db_err)?;
                rows.collect::<rusqlite::Result<_>>().map_err(db_err)?
            };
            self.lose_chunks(&lost)?;
        }
        Ok(())
    }

    /// Turn the file ranges that use these blocks into holes, and report the files.
    fn lose_chunks(&mut self, lost: &[Vec<u8>]) -> Result<()> {
        for hash in lost {
            let mut stmt = self.db.prepare("SELECT DISTINCT ino FROM extents WHERE hash = ?1").map_err(db_err)?;
            let inodes: Vec<i64> = stmt.query_map([hash], |r| r.get(0)).map_err(db_err)?.filter_map(|r| r.ok()).collect();
            drop(stmt);
            self.recovery.damaged_inodes.extend(inodes.iter().map(|i| *i as u64));
            self.db.execute("DELETE FROM extents WHERE hash = ?1", [hash]).map_err(db_err)?;
            self.db.execute("DELETE FROM chunks WHERE hash = ?1", [hash]).map_err(db_err)?;
            self.recovery.lost_blocks += 1;
        }
        self.recovery.damaged_inodes.sort_unstable();
        self.recovery.damaged_inodes.dedup();
        Ok(())
    }

    /// After a rebuild: forget the blocks that only past states of the tree used (compaction
    /// removed them on purpose); one a file still uses is lost.
    fn settle_missing_chunks(&mut self) -> Result<()> {
        let missing = index::MISSING_SEGMENT as i64;
        self.db.execute("DELETE FROM chunks WHERE seg = ?1 AND refs <= 0", [missing]).map_err(db_err)?;
        let lost: Vec<Vec<u8>> = {
            let mut stmt = self.db.prepare("SELECT hash FROM chunks WHERE seg = ?1").map_err(db_err)?;
            let rows = stmt.query_map([missing], |r| r.get(0)).map_err(db_err)?;
            rows.collect::<rusqlite::Result<_>>().map_err(db_err)?
        };
        self.lose_chunks(&lost)
    }

    /// Throw the index away and rebuild it from the segments and the log.
    pub fn rebuild_index(&mut self) -> Result<()> {
        for table in index::TABLES {
            self.db.execute(&format!("DELETE FROM {table}"), []).map_err(db_err)?;
        }
        for id in numbered(&seg_dir(&self.dir), "seg")? {
            let scan = segment::scan(&seg_path(&self.dir, id), 0, false)?;
            for (offset, header) in &scan.records {
                index::insert_chunk(&self.db, &header.hash, id, *offset, header.clen, header.ulen)?;
            }
        }
        let block_size = self.params.block_size as u64;
        let end = log::replay(&self.dir, |_, op| index::apply_rebuilding(&self.db, block_size, op).map(|_| true))?;
        self.settle_missing_chunks()?;
        if let Some((file, offset)) = end.damaged {
            log::truncate_at(&self.dir, file, offset)?;
            self.recovery.truncated_log = true;
        }
        self.recovery.rebuilt_index = true;
        self.log = LogWriter::open(&self.dir, end.last_seq)?;
        self.next_ino = index::count(&self.db, "SELECT MAX(ino) FROM inodes")?.max(ROOT_INO) + 1;
        self.cache = super::cache::BlockCache::new(self.opts.cache_bytes);
        self.commit()
    }
}
