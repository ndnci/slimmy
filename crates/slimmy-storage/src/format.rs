//! On-disk format of a Slimmy store, version 1. The normative description is
//! `docs/reference/store-format.md`; this module is its implementation.
//!
//! ```text
//! <store>/FORMAT              parameters (JSON)
//! <store>/log/00000001.log    metadata log: the source of truth for the file tree
//! <store>/seg/00000001.seg    segments: append-only compressed, content-addressed blocks
//! <store>/index.db            SQLite index, derived from the two above and rebuildable
//! ```
//!
//! Everything needed to get files back is in `log/` and `seg/`, in formats simple enough to be
//! read without Slimmy: the log is checksummed JSON lines and segment records are
//! self-describing.

use serde::{Deserialize, Serialize};
use slimmy_compression::Codec;
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use std::path::{Path, PathBuf};

pub const FORMAT_NAME: &str = "slimstore";
pub const FORMAT_VERSION: u32 = 1;
pub const ROOT_INO: u64 = 1;
pub const MAX_NAME: usize = 255;

pub type Hash = [u8; 32];

/// Store parameters, fixed at creation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Params {
    pub format: String,
    pub version: u32,
    /// Random identifier, hex.
    pub id: String,
    pub block_size: u32,
    /// Seconds since the Unix epoch.
    pub created_at: i64,
}

impl Params {
    pub fn path(store: &Path) -> PathBuf {
        store.join("FORMAT")
    }

    pub fn read(store: &Path) -> Result<Params> {
        let path = Self::path(store);
        let text = std::fs::read_to_string(&path).at(&path)?;
        let params: Params = serde_json::from_str(&text).map_err(|e| Error::Integrity(format!("{}: {e}", path.display())))?;
        if params.format != FORMAT_NAME {
            return Err(Error::Integrity(format!("{} is not a Slimmy store", store.display())));
        }
        if params.version != FORMAT_VERSION {
            return Err(Error::Unsupported(format!("store format version {} (this build reads version {FORMAT_VERSION})", params.version)));
        }
        if !slimmy_compression::BLOCK_SIZES.contains(&(params.block_size as usize)) {
            return Err(Error::Integrity(format!("invalid block size {}", params.block_size)));
        }
        Ok(params)
    }
}

pub fn log_dir(store: &Path) -> PathBuf {
    store.join("log")
}

pub fn seg_dir(store: &Path) -> PathBuf {
    store.join("seg")
}

pub fn log_path(store: &Path, id: u64) -> PathBuf {
    log_dir(store).join(format!("{id:08}.log"))
}

pub fn seg_path(store: &Path, id: u64) -> PathBuf {
    seg_dir(store).join(format!("{id:08}.seg"))
}

/// Numbered files (`00000001.seg`) of a directory, ascending.
pub fn numbered(dir: &Path, extension: &str) -> Result<Vec<u64>> {
    let mut ids = Vec::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(ids),
        Err(e) => return Err(Error::io(dir.display().to_string(), e)),
    };
    for entry in entries {
        let name = entry.at(dir)?.file_name();
        let Some(name) = name.to_str() else { continue };
        if let Some(stem) = name.strip_suffix(extension).and_then(|s| s.strip_suffix('.'))
            && let Ok(id) = stem.parse::<u64>()
        {
            ids.push(id);
        }
    }
    ids.sort_unstable();
    Ok(ids)
}

// ---------------------------------------------------------------------------------------------
// Segment records
// ---------------------------------------------------------------------------------------------

pub const CHUNK_MAGIC: [u8; 4] = *b"SLMC";
/// magic(4) codec(1) reserved(3) ulen(4) clen(4) hash(32) check(4)
pub const CHUNK_HEADER: usize = 52;

/// Header of one block in a segment. `hash` is the BLAKE3 of the uncompressed block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkHeader {
    pub codec: Codec,
    pub ulen: u32,
    pub clen: u32,
    pub hash: Hash,
}

fn check4(bytes: &[u8]) -> [u8; 4] {
    let digest = blake3::hash(bytes);
    let mut out = [0u8; 4];
    out.copy_from_slice(&digest.as_bytes()[..4]);
    out
}

impl ChunkHeader {
    pub fn encode(&self) -> [u8; CHUNK_HEADER] {
        let mut out = [0u8; CHUNK_HEADER];
        out[..4].copy_from_slice(&CHUNK_MAGIC);
        out[4] = self.codec as u8;
        out[8..12].copy_from_slice(&self.ulen.to_le_bytes());
        out[12..16].copy_from_slice(&self.clen.to_le_bytes());
        out[16..48].copy_from_slice(&self.hash);
        let check = check4(&out[..48]);
        out[48..].copy_from_slice(&check);
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<ChunkHeader> {
        if bytes.len() < CHUNK_HEADER || bytes[..4] != CHUNK_MAGIC {
            return Err(Error::Integrity("not a block header".into()));
        }
        if check4(&bytes[..48]) != bytes[48..52] {
            return Err(Error::Integrity("block header checksum mismatch".into()));
        }
        let u32_at = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        let header = ChunkHeader { codec: Codec::from_u8(bytes[4])?, ulen: u32_at(8), clen: u32_at(12), hash: [0; 32] };
        if header.ulen as usize > slimmy_compression::MAX_BLOCK || header.clen > header.ulen.max(64) * 2 {
            return Err(Error::Integrity("block header has impossible lengths".into()));
        }
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&bytes[16..48]);
        Ok(ChunkHeader { hash, ..header })
    }

    /// Decompress `payload` and verify it against the header's hash.
    pub fn open(&self, payload: &[u8]) -> Result<Vec<u8>> {
        if payload.len() != self.clen as usize {
            return Err(Error::Integrity("block payload is truncated".into()));
        }
        let data = slimmy_compression::decompress(self.codec, payload, self.ulen as usize)?;
        if slimmy_compression::hash(&data) != self.hash {
            return Err(Error::Integrity(format!("block {} failed its integrity check", hex(&self.hash[..8]))));
        }
        Ok(data)
    }
}

// ---------------------------------------------------------------------------------------------
// Metadata log
// ---------------------------------------------------------------------------------------------

/// A byte string (file name, link target, attribute value). Written as plain text when it is
/// valid UTF-8 and as `{"x": "<hex>"}` otherwise, so any name the kernel accepts round-trips.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Bytes(pub Vec<u8>);

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum BytesRepr {
    Text(String),
    Hex { x: String },
}

impl Serialize for Bytes {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        match std::str::from_utf8(&self.0) {
            Ok(text) => BytesRepr::Text(text.to_string()).serialize(s),
            Err(_) => BytesRepr::Hex { x: hex(&self.0) }.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        match BytesRepr::deserialize(d)? {
            BytesRepr::Text(text) => Ok(Bytes(text.into_bytes())),
            BytesRepr::Hex { x } => unhex(&x).map(Bytes).ok_or_else(|| serde::de::Error::custom("invalid hex")),
        }
    }
}

impl From<&[u8]> for Bytes {
    fn from(b: &[u8]) -> Self {
        Bytes(b.to_vec())
    }
}

pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    out
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    text.as_bytes().chunks(2).map(|pair| Some(digit(pair[0])? << 4 | digit(pair[1])?)).collect()
}

pub fn hash_from_hex(text: &str) -> Option<Hash> {
    unhex(text)?.try_into().ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    #[serde(rename = "f")]
    File,
    #[serde(rename = "d")]
    Dir,
    #[serde(rename = "l")]
    Symlink,
    #[serde(rename = "c")]
    Char,
    #[serde(rename = "b")]
    Block,
    #[serde(rename = "p")]
    Fifo,
    #[serde(rename = "s")]
    Socket,
}

impl Kind {
    pub fn code(self) -> &'static str {
        match self {
            Kind::File => "f",
            Kind::Dir => "d",
            Kind::Symlink => "l",
            Kind::Char => "c",
            Kind::Block => "b",
            Kind::Fifo => "p",
            Kind::Socket => "s",
        }
    }

    pub fn from_code(code: &str) -> Option<Kind> {
        Some(match code {
            "f" => Kind::File,
            "d" => Kind::Dir,
            "l" => Kind::Symlink,
            "c" => Kind::Char,
            "b" => Kind::Block,
            "p" => Kind::Fifo,
            "s" => Kind::Socket,
            _ => return None,
        })
    }
}

/// One metadata operation. Times are nanoseconds since the Unix epoch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op")]
pub enum Op {
    /// Create an inode. It has no name until a `ln` follows.
    #[serde(rename = "mk")]
    Mk {
        ino: u64,
        kind: Kind,
        mode: u32,
        uid: u32,
        gid: u32,
        #[serde(default, skip_serializing_if = "is_zero")]
        rdev: u32,
        t: i64,
        /// Symbolic link target.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<Bytes>,
    },
    /// Add the name `n` in directory `p` for `ino`.
    #[serde(rename = "ln")]
    Ln { p: u64, n: Bytes, ino: u64 },
    /// Remove the name `n` from directory `p`.
    #[serde(rename = "ul")]
    Ul { p: u64, n: Bytes },
    /// Free an inode that has no name left, with its content.
    #[serde(rename = "rm")]
    Rm { ino: u64 },
    /// Rename, replacing the destination if it exists.
    #[serde(rename = "mv")]
    Mv { p: u64, n: Bytes, np: u64, nn: Bytes },
    /// Atomically exchange two names.
    #[serde(rename = "xc")]
    Xc { p: u64, n: Bytes, np: u64, nn: Bytes },
    /// Change attributes. A smaller `size` drops the blocks past it.
    #[serde(rename = "sa")]
    Sa {
        ino: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mode: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        uid: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gid: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        size: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mt: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ct: Option<i64>,
    },
    #[serde(rename = "xs")]
    Xs { ino: u64, k: Bytes, v: Bytes },
    #[serde(rename = "xr")]
    Xr { ino: u64, k: Bytes },
    /// Map blocks of a file: `b` lists `[block index, hash]`; an empty hash is a hole.
    #[serde(rename = "ex")]
    Ex { ino: u64, size: u64, mt: i64, b: Vec<(u64, String)> },
    /// First record of a checkpoint file: the records that follow recreate the whole tree, so
    /// older log files are obsolete.
    #[serde(rename = "cp")]
    Cp {},
    /// Everything before this point was synced to stable storage: the segment `seg` up to
    /// `off` bytes.
    #[serde(rename = "sp")]
    Sp { seg: u64, off: u64 },
}

fn is_zero(v: &u32) -> bool {
    *v == 0
}

/// Encode one log line: `<check> <seq> <json>\n`, where `check` is the first 4 bytes of the
/// BLAKE3 of `<seq> <json>`, in hex.
pub fn encode_line(seq: u64, op: &Op, out: &mut Vec<u8>) -> Result<()> {
    let body = format!("{seq} {}", serde_json::to_string(op)?);
    out.extend_from_slice(hex(&check4(body.as_bytes())).as_bytes());
    out.push(b' ');
    out.extend_from_slice(body.as_bytes());
    out.push(b'\n');
    Ok(())
}

/// Decode one log line (without its newline). Any damage is reported as an integrity error.
pub fn decode_line(line: &[u8]) -> Result<(u64, Op)> {
    let bad = || Error::Integrity("damaged log record".into());
    if line.len() < 10 || line[8] != b' ' {
        return Err(bad());
    }
    let body = &line[9..];
    if hex(&check4(body)).as_bytes() != &line[..8] {
        return Err(bad());
    }
    let text = std::str::from_utf8(body).map_err(|_| bad())?;
    let (seq, json) = text.split_once(' ').ok_or_else(bad)?;
    let seq = seq.parse().map_err(|_| bad())?;
    let op = serde_json::from_str(json).map_err(|_| bad())?;
    Ok((seq, op))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_header_round_trips_and_detects_damage() {
        let header = ChunkHeader { codec: Codec::Zstd, ulen: 131072, clen: 4000, hash: [7; 32] };
        let bytes = header.encode();
        assert_eq!(ChunkHeader::decode(&bytes).unwrap(), header);
        for i in 0..CHUNK_HEADER {
            let mut damaged = bytes;
            damaged[i] ^= 0x10;
            assert!(ChunkHeader::decode(&damaged).is_err(), "flip at byte {i} went unnoticed");
        }
        assert!(ChunkHeader::decode(&bytes[..40]).is_err());
    }

    #[test]
    fn log_lines_round_trip_including_non_utf8_names() {
        let ops = [
            Op::Mk {
                ino: 2,
                kind: Kind::Symlink,
                mode: 0o777,
                uid: 1000,
                gid: 1000,
                rdev: 0,
                t: 1_700_000_000_000_000_000,
                target: Some(Bytes(b"../x".to_vec())),
            },
            Op::Ln { p: 1, n: Bytes(vec![0xff, 0xfe, b'a']), ino: 2 },
            Op::Ln { p: 1, n: Bytes("naïve \"quoted\"\n".as_bytes().to_vec()), ino: 2 },
            Op::Sa { ino: 2, mode: Some(0o600), uid: None, gid: None, size: Some(10), at: None, mt: Some(5), ct: None },
            Op::Ex { ino: 3, size: 200_000, mt: 9, b: vec![(0, hex(&[1; 32])), (1, String::new())] },
            Op::Sp { seg: 4, off: 1234 },
        ];
        for (i, op) in ops.iter().enumerate() {
            let mut line = Vec::new();
            encode_line(i as u64 + 1, op, &mut line).unwrap();
            assert_eq!(line.last(), Some(&b'\n'));
            assert_eq!(line.iter().filter(|b| **b == b'\n').count(), 1, "one record per line");
            let (seq, decoded) = decode_line(&line[..line.len() - 1]).unwrap();
            assert_eq!(seq, i as u64 + 1);
            assert_eq!(&decoded, op);
        }
    }

    #[test]
    fn damaged_log_lines_are_rejected() {
        let mut line = Vec::new();
        encode_line(1, &Op::Rm { ino: 5 }, &mut line).unwrap();
        line.pop();
        for i in 0..line.len() {
            let mut damaged = line.clone();
            damaged[i] ^= 1;
            assert!(decode_line(&damaged).is_err(), "flip at byte {i} went unnoticed");
        }
        assert!(decode_line(&line[..line.len() - 3]).is_err());
        assert!(decode_line(b"").is_err());
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(unhex(&hex(&[0, 1, 0xab, 0xff])).unwrap(), vec![0, 1, 0xab, 0xff]);
        assert!(unhex("abc").is_none());
        assert!(unhex("zz").is_none());
    }
}
