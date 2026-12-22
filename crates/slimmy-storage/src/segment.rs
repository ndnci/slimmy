//! Segments: append-only files of self-describing compressed blocks.

use crate::format::{CHUNK_HEADER, ChunkHeader, numbered, seg_dir, seg_path};
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};

pub const DEFAULT_SEGMENT_SIZE: u64 = 64 * 1024 * 1024;

pub(crate) fn read_exact_at(file: &File, buf: &mut [u8], offset: u64) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::FileExt::read_exact_at(file, buf, offset)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < buf.len() {
            match file.seek_read(&mut buf[done..], offset + done as u64)? {
                0 => return Err(std::io::ErrorKind::UnexpectedEof.into()),
                n => done += n,
            }
        }
        Ok(())
    }
}

/// Appends blocks to the newest segment, starting a new one when it is full.
pub struct SegmentWriter {
    store: PathBuf,
    id: u64,
    file: File,
    /// Bytes handed to the operating system.
    flushed: u64,
    buffer: Vec<u8>,
    max_size: u64,
}

impl SegmentWriter {
    pub fn open(store: &Path, max_size: u64) -> Result<SegmentWriter> {
        let dir = seg_dir(store);
        std::fs::create_dir_all(&dir).at(&dir)?;
        let id = numbered(&dir, "seg")?.last().copied().unwrap_or(1);
        let (file, flushed) = Self::open_segment(store, id)?;
        Ok(SegmentWriter { store: store.to_path_buf(), id, file, flushed, buffer: Vec::with_capacity(1 << 20), max_size })
    }

    fn open_segment(store: &Path, id: u64) -> Result<(File, u64)> {
        let path = seg_path(store, id);
        let file = OpenOptions::new().create(true).append(true).open(&path).at(&path)?;
        let len = file.metadata().at(&path)?.len();
        Ok((file, len))
    }

    /// Current end of the segment, buffered bytes included.
    pub fn position(&self) -> (u64, u64) {
        (self.id, self.flushed + self.buffer.len() as u64)
    }

    /// Bytes of the active segment that reached the operating system.
    pub fn flushed(&self) -> (u64, u64) {
        (self.id, self.flushed)
    }

    /// Go on in a new segment, so that the current one can be compacted.
    pub fn rotate(&mut self) -> Result<()> {
        self.sync()?;
        let (file, flushed) = Self::open_segment(&self.store, self.id + 1)?;
        self.id += 1;
        self.file = file;
        self.flushed = flushed;
        slimmy_fsync_dir(&seg_dir(&self.store));
        Ok(())
    }

    /// Append one block and return where it starts.
    pub fn append(&mut self, header: &ChunkHeader, payload: &[u8]) -> Result<(u64, u64)> {
        if self.position().1 >= self.max_size {
            self.rotate()?;
        }
        let at = self.position();
        self.buffer.extend_from_slice(&header.encode());
        self.buffer.extend_from_slice(payload);
        if self.buffer.len() >= 4 << 20 {
            self.flush()?;
        }
        Ok(at)
    }

    pub fn flush(&mut self) -> Result<()> {
        if !self.buffer.is_empty() {
            if let Err(e) = self.file.write_all(&self.buffer) {
                // A full disk may take the beginning only: the next attempt starts over, from
                // the position every block was given.
                let _ = self.file.set_len(self.flushed);
                return Err(e).ctx("segment write");
            }
            self.flushed += self.buffer.len() as u64;
            self.buffer.clear();
        }
        Ok(())
    }

    pub fn sync(&mut self) -> Result<()> {
        self.flush()?;
        self.file.sync_data().ctx("segment sync")
    }
}

fn slimmy_fsync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(f) = File::open(dir) {
        let _ = f.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// Reads blocks by position, keeping segment files open.
pub struct SegmentReader {
    store: PathBuf,
    files: HashMap<u64, File>,
}

impl SegmentReader {
    pub fn new(store: &Path) -> SegmentReader {
        SegmentReader { store: store.to_path_buf(), files: HashMap::new() }
    }

    fn file(&mut self, seg: u64) -> Result<&File> {
        if !self.files.contains_key(&seg) {
            if self.files.len() >= 64 {
                self.files.clear();
            }
            let path = seg_path(&self.store, seg);
            self.files.insert(seg, File::open(&path).at(&path)?);
        }
        self.files.get(&seg).ok_or_else(|| Error::Integrity("segment handle".into()))
    }

    /// Forget a segment that is about to be deleted.
    pub fn forget(&mut self, seg: u64) {
        self.files.remove(&seg);
    }

    /// Read, decompress and verify the block stored at `(seg, off)`.
    pub fn read(&mut self, seg: u64, off: u64) -> Result<(ChunkHeader, Vec<u8>)> {
        let (header, payload) = self.read_raw(seg, off)?;
        let data = header.open(&payload)?;
        Ok((header, data))
    }

    /// Read a block without decompressing it (used when compacting segments).
    pub fn read_raw(&mut self, seg: u64, off: u64) -> Result<(ChunkHeader, Vec<u8>)> {
        let file = self.file(seg)?;
        let context = |e| Error::io(format!("segment {seg} at {off}"), e);
        let mut head = [0u8; CHUNK_HEADER];
        read_exact_at(file, &mut head, off).map_err(context)?;
        let header = ChunkHeader::decode(&head)?;
        let mut payload = vec![0u8; header.clen as usize];
        read_exact_at(file, &mut payload, off + CHUNK_HEADER as u64).map_err(context)?;
        Ok((header, payload))
    }
}

/// Result of walking a segment record by record.
#[derive(Debug)]
pub struct Scan {
    /// `(offset, header)` of every intact record.
    pub records: Vec<(u64, ChunkHeader)>,
    /// End of the last intact record. Anything after it is a torn write.
    pub valid_end: u64,
    pub file_len: u64,
}

/// Walk a segment from `from`, stopping at the first record that is incomplete or damaged.
/// With `verify`, every payload is decompressed and checked against its hash.
pub fn scan(path: &Path, from: u64, verify: bool) -> Result<Scan> {
    let file = File::open(path).at(path)?;
    let file_len = file.metadata().at(path)?.len();
    let mut reader = BufReader::with_capacity(1 << 20, file);
    if from > 0 {
        std::io::Seek::seek(&mut reader, std::io::SeekFrom::Start(from)).at(path)?;
    }
    let mut records = Vec::new();
    let mut offset = from;
    let mut payload = Vec::new();
    loop {
        let mut head = [0u8; CHUNK_HEADER];
        if offset + CHUNK_HEADER as u64 > file_len || reader.read_exact(&mut head).is_err() {
            break;
        }
        let Ok(header) = ChunkHeader::decode(&head) else { break };
        let end = offset + CHUNK_HEADER as u64 + header.clen as u64;
        if end > file_len {
            break;
        }
        payload.resize(header.clen as usize, 0);
        if reader.read_exact(&mut payload).is_err() {
            break;
        }
        if verify && header.open(&payload).is_err() {
            break;
        }
        records.push((offset, header));
        offset = end;
    }
    Ok(Scan { records, valid_end: offset, file_len })
}

#[cfg(test)]
mod tests {
    use super::*;
    use slimmy_compression::{Settings, compress, hash};

    fn block(seed: u8, len: usize) -> Vec<u8> {
        (0..len).map(|i| seed.wrapping_add((i % 7) as u8)).collect()
    }

    fn append(writer: &mut SegmentWriter, data: &[u8]) -> (u64, u64) {
        let (codec, packed) = compress(&Settings::default(), data).unwrap();
        let header = ChunkHeader { codec, ulen: data.len() as u32, clen: packed.len() as u32, hash: hash(data) };
        writer.append(&header, &packed).unwrap()
    }

    #[test]
    fn appends_reads_and_rolls_over() {
        let dir = tempfile::tempdir().unwrap();
        let mut writer = SegmentWriter::open(dir.path(), 300).unwrap();
        let blocks: Vec<Vec<u8>> = (0..6).map(|i| block(i, 4000)).collect();
        let places: Vec<_> = blocks.iter().map(|b| append(&mut writer, b)).collect();
        writer.sync().unwrap();
        assert!(places.last().unwrap().0 > 1, "a full segment is followed by a new one");
        let mut reader = SegmentReader::new(dir.path());
        for (b, (seg, off)) in blocks.iter().zip(&places) {
            assert_eq!(&reader.read(*seg, *off).unwrap().1, b);
        }
        // Reopening continues in the newest segment.
        let mut writer = SegmentWriter::open(dir.path(), 1 << 20).unwrap();
        assert_eq!(writer.position().0, places.last().unwrap().0);
        let (seg, off) = append(&mut writer, &block(99, 100));
        writer.sync().unwrap();
        assert_eq!(reader.read(seg, off).unwrap().1, block(99, 100));
    }

    #[test]
    fn scan_stops_at_a_torn_tail_and_at_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let mut writer = SegmentWriter::open(dir.path(), 1 << 20).unwrap();
        for i in 0..4 {
            append(&mut writer, &block(i, 3000));
        }
        writer.sync().unwrap();
        let path = seg_path(dir.path(), 1);
        let full = scan(&path, 0, true).unwrap();
        assert_eq!(full.records.len(), 4);
        assert_eq!(full.valid_end, full.file_len);

        // A torn final record.
        let bytes = std::fs::read(&path).unwrap();
        std::fs::write(&path, &bytes[..bytes.len() - 5]).unwrap();
        let torn = scan(&path, 0, true).unwrap();
        assert_eq!(torn.records.len(), 3);
        assert!(torn.valid_end < torn.file_len);

        // A flipped payload bit in the second record is caught when verifying.
        let mut damaged = bytes.clone();
        let second = full.records[1].0 as usize + CHUNK_HEADER + 3;
        damaged[second] ^= 0x40;
        std::fs::write(&path, &damaged).unwrap();
        assert_eq!(scan(&path, 0, true).unwrap().records.len(), 1);
        let mut reader = SegmentReader::new(dir.path());
        assert!(matches!(reader.read(1, full.records[1].0), Err(Error::Integrity(_))));
        assert!(reader.read(1, full.records[0].0).is_ok());
    }
}
