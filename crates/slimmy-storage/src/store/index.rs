//! The SQLite index. It implements exactly the semantics of [`crate::tree::MemTree`] and can
//! always be rebuilt from the log and the segments.

use super::{Attr, db_err};
use crate::format::{CHUNK_HEADER, Hash, Kind, Op, hash_from_hex};
use rusqlite::{Connection, OptionalExtension, params};
use slimmy_core::{Error, Result};
use std::path::Path;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value INTEGER NOT NULL) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS inodes(
    ino INTEGER PRIMARY KEY, kind TEXT NOT NULL, mode INTEGER NOT NULL, uid INTEGER NOT NULL, gid INTEGER NOT NULL,
    rdev INTEGER NOT NULL, size INTEGER NOT NULL, nlink INTEGER NOT NULL, atime INTEGER NOT NULL, mtime INTEGER NOT NULL,
    ctime INTEGER NOT NULL, target BLOB);
CREATE TABLE IF NOT EXISTS dirents(parent INTEGER NOT NULL, name BLOB NOT NULL, ino INTEGER NOT NULL, PRIMARY KEY(parent, name)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS extents(ino INTEGER NOT NULL, idx INTEGER NOT NULL, hash BLOB NOT NULL, PRIMARY KEY(ino, idx)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS chunks(hash BLOB PRIMARY KEY, seg INTEGER NOT NULL, off INTEGER NOT NULL, clen INTEGER NOT NULL,
    ulen INTEGER NOT NULL, refs INTEGER NOT NULL) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS chunks_by_place ON chunks(seg, off);
CREATE TABLE IF NOT EXISTS xattrs(ino INTEGER NOT NULL, name BLOB NOT NULL, value BLOB NOT NULL, PRIMARY KEY(ino, name)) WITHOUT ROWID;
";

pub const TABLES: [&str; 5] = ["inodes", "dirents", "extents", "chunks", "xattrs"];

pub fn path(dir: &Path) -> std::path::PathBuf {
    dir.join("index.db")
}

/// Open the index and start the transaction every later statement runs in.
pub fn open(dir: &Path) -> Result<Connection> {
    let db = Connection::open(path(dir)).map_err(db_err)?;
    db.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA locking_mode=EXCLUSIVE; PRAGMA temp_store=MEMORY;
         PRAGMA cache_size=-8192; PRAGMA wal_autocheckpoint=4000;",
    )
    .map_err(db_err)?;
    db.set_prepared_statement_cache_capacity(64);
    db.execute_batch(SCHEMA).map_err(db_err)?;
    db.execute_batch("BEGIN").map_err(db_err)?;
    Ok(db)
}

pub fn set_meta(db: &Connection, key: &str, value: i64) -> Result<()> {
    db.prepare_cached("INSERT OR REPLACE INTO meta(key, value) VALUES(?1, ?2)").and_then(|mut s| s.execute(params![key, value])).map_err(db_err)?;
    Ok(())
}

pub fn get_meta(db: &Connection, key: &str) -> Result<Option<i64>> {
    db.prepare_cached("SELECT value FROM meta WHERE key = ?1").and_then(|mut s| s.query_row([key], |r| r.get(0)).optional()).map_err(db_err)
}

fn inconsistent(what: &str) -> Error {
    Error::Integrity(format!("log is inconsistent with the tree: {what}"))
}

fn exec(db: &Connection, sql: &str, p: impl rusqlite::Params) -> Result<usize> {
    db.prepare_cached(sql).and_then(|mut s| s.execute(p)).map_err(db_err)
}

fn kind_of(db: &Connection, ino: u64) -> Result<Option<Kind>> {
    let code: Option<String> = db
        .prepare_cached("SELECT kind FROM inodes WHERE ino = ?1")
        .and_then(|mut s| s.query_row([ino as i64], |r| r.get(0)).optional())
        .map_err(db_err)?;
    Ok(code.and_then(|c| Kind::from_code(&c)))
}

fn require_dir(db: &Connection, ino: u64) -> Result<()> {
    match kind_of(db, ino)? {
        Some(Kind::Dir) => Ok(()),
        _ => Err(inconsistent("not a directory")),
    }
}

/// Release the block references of a file from block `from` onwards and forget those blocks.
fn drop_extents(db: &Connection, ino: u64, from: u64) -> Result<()> {
    exec(
        db,
        "UPDATE chunks SET refs = refs - (SELECT COUNT(*) FROM extents e WHERE e.ino = ?1 AND e.idx >= ?2 AND e.hash = chunks.hash)
         WHERE hash IN (SELECT hash FROM extents WHERE ino = ?1 AND idx >= ?2)",
        params![ino as i64, from as i64],
    )?;
    exec(db, "DELETE FROM extents WHERE ino = ?1 AND idx >= ?2", params![ino as i64, from as i64])?;
    Ok(())
}

fn unref_inode(db: &Connection, ino: u64) -> Result<()> {
    exec(db, "UPDATE inodes SET nlink = MAX(nlink - 1, 0) WHERE ino = ?1", [ino as i64])?;
    Ok(())
}

fn set_block(db: &Connection, ino: u64, index: u64, hash: Option<&Hash>) -> Result<()> {
    let old = extent(db, ino, index)?;
    if old.as_ref() == hash {
        return Ok(());
    }
    if let Some(old) = old {
        exec(db, "UPDATE chunks SET refs = refs - 1 WHERE hash = ?1", [&old[..]])?;
    }
    match hash {
        Some(hash) => {
            if exec(db, "UPDATE chunks SET refs = refs + 1 WHERE hash = ?1", [&hash[..]])? == 0 {
                return Err(inconsistent("a block is referenced but was never stored"));
            }
            exec(db, "INSERT OR REPLACE INTO extents(ino, idx, hash) VALUES(?1, ?2, ?3)", params![ino as i64, index as i64, &hash[..]])?;
        }
        None => {
            exec(db, "DELETE FROM extents WHERE ino = ?1 AND idx = ?2", params![ino as i64, index as i64])?;
        }
    }
    Ok(())
}

/// Apply one log operation to the index.
pub fn apply(db: &Connection, block_size: u64, op: &Op) -> Result<()> {
    match op {
        Op::Cp {} | Op::Sp { .. } => {}
        Op::Mk { ino, kind, mode, uid, gid, rdev, t, target } => {
            let target = target.as_ref().map(|b| b.0.as_slice());
            let size = target.map(|t| t.len() as i64).unwrap_or(0);
            exec(
                db,
                "INSERT INTO inodes(ino, kind, mode, uid, gid, rdev, size, nlink, atime, mtime, ctime, target)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8, ?8, ?8, ?9)",
                params![*ino as i64, kind.code(), mode, uid, gid, rdev, size, t, target],
            )
            .map_err(|_| inconsistent("inode created twice"))?;
        }
        Op::Ln { p, n, ino } => {
            require_dir(db, *p)?;
            if exec(db, "UPDATE inodes SET nlink = CASE WHEN kind = 'd' THEN 1 ELSE nlink + 1 END WHERE ino = ?1", [*ino as i64])? == 0 {
                return Err(inconsistent("link to an unknown inode"));
            }
            exec(db, "INSERT INTO dirents(parent, name, ino) VALUES(?1, ?2, ?3)", params![*p as i64, &n.0[..], *ino as i64])
                .map_err(|_| inconsistent("name linked twice"))?;
        }
        Op::Ul { p, n } => {
            let ino = lookup(db, *p, &n.0)?.ok_or_else(|| inconsistent("unlink of a missing name"))?;
            exec(db, "DELETE FROM dirents WHERE parent = ?1 AND name = ?2", params![*p as i64, &n.0[..]])?;
            unref_inode(db, ino)?;
        }
        Op::Rm { ino } => {
            drop_extents(db, *ino, 0)?;
            if exec(db, "DELETE FROM inodes WHERE ino = ?1", [*ino as i64])? == 0 {
                return Err(inconsistent("removal of an unknown inode"));
            }
            exec(db, "DELETE FROM xattrs WHERE ino = ?1", [*ino as i64])?;
            exec(db, "DELETE FROM dirents WHERE parent = ?1", [*ino as i64])?;
        }
        Op::Mv { p, n, np, nn } => {
            let ino = lookup(db, *p, &n.0)?.ok_or_else(|| inconsistent("rename of a missing name"))?;
            require_dir(db, *np)?;
            exec(db, "DELETE FROM dirents WHERE parent = ?1 AND name = ?2", params![*p as i64, &n.0[..]])?;
            if let Some(replaced) = lookup(db, *np, &nn.0)? {
                unref_inode(db, replaced)?;
            }
            exec(db, "INSERT OR REPLACE INTO dirents(parent, name, ino) VALUES(?1, ?2, ?3)", params![*np as i64, &nn.0[..], ino as i64])?;
        }
        Op::Xc { p, n, np, nn } => {
            let a = lookup(db, *p, &n.0)?.ok_or_else(|| inconsistent("exchange of a missing name"))?;
            let b = lookup(db, *np, &nn.0)?.ok_or_else(|| inconsistent("exchange of a missing name"))?;
            exec(db, "UPDATE dirents SET ino = ?3 WHERE parent = ?1 AND name = ?2", params![*p as i64, &n.0[..], b as i64])?;
            exec(db, "UPDATE dirents SET ino = ?3 WHERE parent = ?1 AND name = ?2", params![*np as i64, &nn.0[..], a as i64])?;
        }
        Op::Sa { ino, mode, uid, gid, size, at, mt, ct } => {
            let current: Option<i64> = db
                .prepare_cached("SELECT size FROM inodes WHERE ino = ?1")
                .and_then(|mut s| s.query_row([*ino as i64], |r| r.get(0)).optional())
                .map_err(db_err)?;
            let current = current.ok_or_else(|| inconsistent("attributes of an unknown inode"))? as u64;
            if let Some(size) = size
                && *size < current
            {
                drop_extents(db, *ino, size.div_ceil(block_size.max(1)))?;
            }
            exec(
                db,
                "UPDATE inodes SET mode = COALESCE(?2, mode), uid = COALESCE(?3, uid), gid = COALESCE(?4, gid), size = COALESCE(?5, size),
                 atime = COALESCE(?6, atime), mtime = COALESCE(?7, mtime), ctime = COALESCE(?8, ctime) WHERE ino = ?1",
                params![*ino as i64, mode, uid, gid, size.map(|s| s as i64), at, mt, ct],
            )?;
        }
        Op::Xs { ino, k, v } => {
            if kind_of(db, *ino)?.is_none() {
                return Err(inconsistent("attribute on an unknown inode"));
            }
            exec(db, "INSERT OR REPLACE INTO xattrs(ino, name, value) VALUES(?1, ?2, ?3)", params![*ino as i64, &k.0[..], &v.0[..]])?;
        }
        Op::Xr { ino, k } => {
            if kind_of(db, *ino)?.is_none() {
                return Err(inconsistent("attribute on an unknown inode"));
            }
            exec(db, "DELETE FROM xattrs WHERE ino = ?1 AND name = ?2", params![*ino as i64, &k.0[..]])?;
        }
        Op::Ex { ino, size, mt, b } => {
            let current: Option<i64> = db
                .prepare_cached("SELECT size FROM inodes WHERE ino = ?1")
                .and_then(|mut s| s.query_row([*ino as i64], |r| r.get(0)).optional())
                .map_err(db_err)?;
            let current = current.ok_or_else(|| inconsistent("blocks of an unknown inode"))? as u64;
            for (index, hash) in b {
                if hash.is_empty() {
                    set_block(db, *ino, *index, None)?;
                } else {
                    let hash = hash_from_hex(hash).ok_or_else(|| inconsistent("invalid block hash"))?;
                    set_block(db, *ino, *index, Some(&hash))?;
                }
            }
            if *size < current {
                drop_extents(db, *ino, size.div_ceil(block_size.max(1)))?;
            }
            exec(db, "UPDATE inodes SET size = ?2, mtime = ?3, ctime = ?3 WHERE ino = ?1", params![*ino as i64, *size as i64, mt])?;
        }
    }
    Ok(())
}

/// The segment recorded for a block the log names but no segment holds. Real segments start at 1.
pub const MISSING_SEGMENT: u64 = 0;

/// Apply an operation while the index is rebuilt from the whole log. The log still names blocks
/// that compaction removed because the files using them had changed or gone: such a block is
/// noted under [`MISSING_SEGMENT`] and only matters if a file still uses it at the end.
pub fn apply_rebuilding(db: &Connection, block_size: u64, op: &Op) -> Result<()> {
    if let Op::Ex { b, .. } = op {
        for (_, hash) in b.iter().filter(|(_, hash)| !hash.is_empty()) {
            let hash = hash_from_hex(hash).ok_or_else(|| inconsistent("invalid block hash"))?;
            insert_chunk(db, &hash, MISSING_SEGMENT, 0, 0, 0)?;
        }
    }
    apply(db, block_size, op)
}

pub fn attr(db: &Connection, ino: u64) -> Result<Option<Attr>> {
    db.prepare_cached("SELECT kind, mode, uid, gid, rdev, size, nlink, atime, mtime, ctime FROM inodes WHERE ino = ?1")
        .and_then(|mut s| {
            s.query_row([ino as i64], |r| {
                let kind: String = r.get(0)?;
                Ok(Attr {
                    ino,
                    kind: Kind::from_code(&kind).unwrap_or(Kind::File),
                    mode: r.get(1)?,
                    uid: r.get(2)?,
                    gid: r.get(3)?,
                    rdev: r.get(4)?,
                    size: r.get::<_, i64>(5)? as u64,
                    nlink: r.get(6)?,
                    atime: r.get(7)?,
                    mtime: r.get(8)?,
                    ctime: r.get(9)?,
                })
            })
            .optional()
        })
        .map_err(db_err)
}

pub fn lookup(db: &Connection, parent: u64, name: &[u8]) -> Result<Option<u64>> {
    db.prepare_cached("SELECT ino FROM dirents WHERE parent = ?1 AND name = ?2")
        .and_then(|mut s| s.query_row(params![parent as i64, name], |r| r.get::<_, i64>(0)).optional())
        .map(|o| o.map(|i| i as u64))
        .map_err(db_err)
}

pub fn list(db: &Connection, parent: u64) -> Result<Vec<(Vec<u8>, u64, Kind)>> {
    let mut stmt = db
        .prepare_cached("SELECT d.name, d.ino, i.kind FROM dirents d JOIN inodes i ON i.ino = d.ino WHERE d.parent = ?1 ORDER BY d.name")
        .map_err(db_err)?;
    let rows = stmt
        .query_map([parent as i64], |r| {
            let kind: String = r.get(2)?;
            Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, i64>(1)? as u64, Kind::from_code(&kind).unwrap_or(Kind::File)))
        })
        .map_err(db_err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
}

pub fn has_children(db: &Connection, parent: u64) -> Result<bool> {
    db.prepare_cached("SELECT 1 FROM dirents WHERE parent = ?1 LIMIT 1")
        .and_then(|mut s| s.query_row([parent as i64], |_| Ok(())).optional())
        .map(|o| o.is_some())
        .map_err(db_err)
}

pub fn target(db: &Connection, ino: u64) -> Result<Option<Vec<u8>>> {
    db.prepare_cached("SELECT target FROM inodes WHERE ino = ?1")
        .and_then(|mut s| s.query_row([ino as i64], |r| r.get::<_, Option<Vec<u8>>>(0)).optional())
        .map(|o| o.flatten())
        .map_err(db_err)
}

pub fn xattr(db: &Connection, ino: u64, name: &[u8]) -> Result<Option<Vec<u8>>> {
    db.prepare_cached("SELECT value FROM xattrs WHERE ino = ?1 AND name = ?2")
        .and_then(|mut s| s.query_row(params![ino as i64, name], |r| r.get(0)).optional())
        .map_err(db_err)
}

pub fn xattr_names(db: &Connection, ino: u64) -> Result<Vec<Vec<u8>>> {
    let mut stmt = db.prepare_cached("SELECT name FROM xattrs WHERE ino = ?1 ORDER BY name").map_err(db_err)?;
    let rows = stmt.query_map([ino as i64], |r| r.get(0)).map_err(db_err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
}

fn to_hash(bytes: Vec<u8>) -> Result<Hash> {
    bytes.try_into().map_err(|_| Error::Integrity("index holds a malformed block hash".into()))
}

pub fn extent(db: &Connection, ino: u64, index: u64) -> Result<Option<Hash>> {
    let found: Option<Vec<u8>> = db
        .prepare_cached("SELECT hash FROM extents WHERE ino = ?1 AND idx = ?2")
        .and_then(|mut s| s.query_row(params![ino as i64, index as i64], |r| r.get(0)).optional())
        .map_err(db_err)?;
    found.map(to_hash).transpose()
}

pub fn extents(db: &Connection, ino: u64) -> Result<Vec<(u64, Hash)>> {
    let mut stmt = db.prepare_cached("SELECT idx, hash FROM extents WHERE ino = ?1 ORDER BY idx").map_err(db_err)?;
    let rows = stmt.query_map([ino as i64], |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, Vec<u8>>(1)?))).map_err(db_err)?;
    let mut out = Vec::new();
    for row in rows {
        let (index, hash) = row.map_err(db_err)?;
        out.push((index, to_hash(hash)?));
    }
    Ok(out)
}

pub fn chunk_location(db: &Connection, hash: &Hash) -> Result<Option<(u64, u64)>> {
    db.prepare_cached("SELECT seg, off FROM chunks WHERE hash = ?1")
        .and_then(|mut s| s.query_row([&hash[..]], |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, i64>(1)? as u64))).optional())
        .map_err(db_err)
}

pub fn insert_chunk(db: &Connection, hash: &Hash, seg: u64, off: u64, clen: u32, ulen: u32) -> Result<bool> {
    let n = exec(
        db,
        "INSERT OR IGNORE INTO chunks(hash, seg, off, clen, ulen, refs) VALUES(?1, ?2, ?3, ?4, ?5, 0)",
        params![&hash[..], seg as i64, off as i64, clen, ulen],
    )?;
    Ok(n > 0)
}

/// Bytes one stored block occupies in a segment.
pub const fn stored_len(clen: u64) -> u64 {
    clen + CHUNK_HEADER as u64
}

pub fn count(db: &Connection, sql: &str) -> Result<u64> {
    db.query_row(sql, [], |r| r.get::<_, Option<i64>>(0)).map(|v| v.unwrap_or(0) as u64).map_err(db_err)
}
