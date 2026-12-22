//! The metadata log: checksummed JSON lines describing every change to the file tree.

use crate::format::{Op, decode_line, encode_line, log_dir, log_path, numbered};
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

pub struct LogWriter {
    store: PathBuf,
    id: u64,
    file: File,
    buffer: Vec<u8>,
    seq: u64,
}

impl LogWriter {
    /// Continue the newest log file. `last_seq` is the sequence number of the last record.
    pub fn open(store: &Path, last_seq: u64) -> Result<LogWriter> {
        let dir = log_dir(store);
        std::fs::create_dir_all(&dir).at(&dir)?;
        let id = numbered(&dir, "log")?.last().copied().unwrap_or(1);
        let path = log_path(store, id);
        let file = OpenOptions::new().create(true).append(true).open(&path).at(&path)?;
        Ok(LogWriter { store: store.to_path_buf(), id, file, buffer: Vec::new(), seq: last_seq })
    }

    pub fn seq(&self) -> u64 {
        self.seq
    }

    pub fn file_id(&self) -> u64 {
        self.id
    }

    /// Queue one record. It reaches the file on the next [`LogWriter::flush`].
    pub fn append(&mut self, op: &Op) -> Result<u64> {
        self.seq += 1;
        encode_line(self.seq, op, &mut self.buffer)?;
        Ok(self.seq)
    }

    pub fn flush(&mut self) -> Result<()> {
        if !self.buffer.is_empty() {
            let end = self.file.metadata().ctx("log write")?.len();
            if let Err(e) = self.file.write_all(&self.buffer) {
                // A full disk may take the beginning only. A torn record in the middle of the log
                // would hide every later one: take it back.
                let _ = self.file.set_len(end);
                return Err(e).ctx("log write");
            }
            self.buffer.clear();
        }
        Ok(())
    }

    pub fn sync(&mut self) -> Result<()> {
        self.flush()?;
        self.file.sync_data().ctx("log sync")
    }

    /// Replace the whole log by a checkpoint: `write` emits the operations that recreate the
    /// current tree. The new file becomes visible atomically, then older files are removed.
    pub fn checkpoint(&mut self, write: impl FnOnce(&mut dyn FnMut(&Op) -> Result<()>) -> Result<()>) -> Result<()> {
        self.flush()?;
        let next = self.id + 1;
        let path = log_path(&self.store, next);
        let tmp = path.with_extension("log.tmp");
        let seq = self.seq;
        let written = (|| {
            let mut out = std::io::BufWriter::new(File::create(&tmp).at(&tmp)?);
            let mut line = Vec::new();
            let mut emit = |op: &Op| -> Result<()> {
                line.clear();
                encode_line(seq, op, &mut line)?;
                out.write_all(&line).ctx("checkpoint write")
            };
            emit(&Op::Cp {})?;
            write(&mut emit)?;
            let file = out.into_inner().map_err(|e| Error::io("checkpoint write", e.into_error()))?;
            file.sync_all().at(&tmp)?;
            std::fs::rename(&tmp, &path).at(&path)
        })();
        if written.is_err() {
            let _ = std::fs::remove_file(&tmp);
            return written;
        }
        let dir = log_dir(&self.store);
        if let Ok(d) = File::open(&dir) {
            let _ = d.sync_all();
        }
        for old in numbered(&dir, "log")?.into_iter().filter(|id| *id < next) {
            let _ = std::fs::remove_file(log_path(&self.store, old));
        }
        self.file = OpenOptions::new().append(true).open(&path).at(&path)?;
        self.id = next;
        Ok(())
    }
}

/// Where reading a log stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEnd {
    pub last_seq: u64,
    pub records: u64,
    /// First damaged record, if any: `(file id, byte offset)`. Everything before it is valid.
    pub damaged: Option<(u64, u64)>,
}

/// Replay the log from its newest checkpoint. `apply` receives each operation and may return
/// `Ok(false)` to stop early; an error from `apply` stops the replay and is reported as damage
/// at that record, because a record that cannot be applied means the log is inconsistent from
/// there on.
pub fn replay(store: &Path, mut apply: impl FnMut(u64, &Op) -> Result<bool>) -> Result<LogEnd> {
    let dir = log_dir(store);
    let ids = numbered(&dir, "log")?;
    // Start at the newest file that begins with a checkpoint marker.
    let mut start = 0;
    for (i, id) in ids.iter().enumerate() {
        if first_op(&log_path(store, *id)).is_some_and(|op| matches!(op, Op::Cp {})) {
            start = i;
        }
    }
    let mut end = LogEnd { last_seq: 0, records: 0, damaged: None };
    'files: for id in &ids[start.min(ids.len())..] {
        let path = log_path(store, *id);
        let mut reader = BufReader::with_capacity(1 << 20, File::open(&path).at(&path)?);
        let mut line = Vec::new();
        let mut offset = 0u64;
        loop {
            line.clear();
            let read = reader.read_until(b'\n', &mut line).at(&path)?;
            if read == 0 {
                break;
            }
            let complete = line.last() == Some(&b'\n');
            let parsed = if complete { decode_line(&line[..line.len() - 1]) } else { Err(Error::Integrity("torn record".into())) };
            let keep_going = match parsed {
                Ok((seq, op)) => match apply(seq, &op) {
                    Ok(more) => {
                        end.last_seq = end.last_seq.max(seq);
                        end.records += 1;
                        more
                    }
                    Err(_) => {
                        end.damaged = Some((*id, offset));
                        break 'files;
                    }
                },
                Err(_) => {
                    end.damaged = Some((*id, offset));
                    break 'files;
                }
            };
            offset += read as u64;
            if !keep_going {
                break 'files;
            }
        }
    }
    Ok(end)
}

fn first_op(path: &Path) -> Option<Op> {
    let mut reader = BufReader::new(File::open(path).ok()?);
    let mut line = Vec::new();
    reader.read_until(b'\n', &mut line).ok()?;
    if line.last() == Some(&b'\n') {
        line.pop();
    }
    decode_line(&line).ok().map(|(_, op)| op)
}

/// Cut the log at a damaged record so that new records append after the last valid one.
pub fn truncate_at(store: &Path, file_id: u64, offset: u64) -> Result<()> {
    let dir = log_dir(store);
    for id in numbered(&dir, "log")?.into_iter().filter(|id| *id > file_id) {
        let path = log_path(store, id);
        std::fs::remove_file(&path).at(&path)?;
    }
    let path = log_path(store, file_id);
    let file = OpenOptions::new().write(true).open(&path).at(&path)?;
    file.set_len(offset).at(&path)?;
    file.sync_all().at(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(store: &Path) -> (Vec<(u64, Op)>, LogEnd) {
        let mut ops = Vec::new();
        let end = replay(store, |seq, op| {
            ops.push((seq, op.clone()));
            Ok(true)
        })
        .unwrap();
        (ops, end)
    }

    #[test]
    fn appends_and_replays_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let mut log = LogWriter::open(dir.path(), 0).unwrap();
        for ino in 2..7 {
            log.append(&Op::Rm { ino }).unwrap();
        }
        log.sync().unwrap();
        let (ops, end) = collect(dir.path());
        assert_eq!(ops.iter().map(|(s, _)| *s).collect::<Vec<_>>(), vec![1, 2, 3, 4, 5]);
        assert_eq!(end, LogEnd { last_seq: 5, records: 5, damaged: None });
    }

    #[test]
    fn a_torn_tail_is_reported_and_can_be_cut() {
        let dir = tempfile::tempdir().unwrap();
        let mut log = LogWriter::open(dir.path(), 0).unwrap();
        for ino in 2..5 {
            log.append(&Op::Rm { ino }).unwrap();
        }
        log.sync().unwrap();
        drop(log);
        let path = log_path(dir.path(), 1);
        let bytes = std::fs::read(&path).unwrap();
        std::fs::write(&path, &bytes[..bytes.len() - 4]).unwrap();
        let (ops, end) = collect(dir.path());
        assert_eq!(ops.len(), 2);
        let (file, offset) = end.damaged.expect("damage is reported");
        truncate_at(dir.path(), file, offset).unwrap();
        let mut log = LogWriter::open(dir.path(), end.last_seq).unwrap();
        log.append(&Op::Rm { ino: 9 }).unwrap();
        log.sync().unwrap();
        let (ops, end) = collect(dir.path());
        assert_eq!(ops.len(), 3);
        assert_eq!(ops[2], (3, Op::Rm { ino: 9 }));
        assert!(end.damaged.is_none());
    }

    #[test]
    fn a_checkpoint_supersedes_older_files() {
        let dir = tempfile::tempdir().unwrap();
        let mut log = LogWriter::open(dir.path(), 0).unwrap();
        for ino in 2..50 {
            log.append(&Op::Rm { ino }).unwrap();
        }
        log.checkpoint(|emit| emit(&Op::Rm { ino: 1000 })).unwrap();
        log.append(&Op::Rm { ino: 1001 }).unwrap();
        log.sync().unwrap();
        let (ops, _) = collect(dir.path());
        assert_eq!(ops.iter().map(|(_, op)| op.clone()).collect::<Vec<_>>(), vec![Op::Cp {}, Op::Rm { ino: 1000 }, Op::Rm { ino: 1001 }]);
        assert_eq!(ops[2].0, 49, "sequence numbers continue after a checkpoint");
        assert_eq!(numbered(&log_dir(dir.path()), "log").unwrap(), vec![2]);
        // An interrupted checkpoint leaves a .tmp file that is ignored.
        std::fs::write(log_dir(dir.path()).join("00000003.log.tmp"), b"garbage").unwrap();
        assert_eq!(collect(dir.path()).0.len(), 3);
    }
}
