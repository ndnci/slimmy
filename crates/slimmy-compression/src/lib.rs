//! Block compression primitives and the sampling estimator.
//!
//! Every block is compressed on its own so that any part of a file can be read without
//! touching the rest. Decompression is always bounded by the expected block length, which
//! makes malformed or hostile input fail instead of exhausting memory.

pub mod estimate;

use slimmy_core::{Error, Result};
use std::borrow::Cow;
use std::cell::RefCell;

/// Largest block any Slimmy format stores. Decompression never allocates more than this.
pub const MAX_BLOCK: usize = 1024 * 1024;

/// Block sizes offered for stores, in bytes.
pub const BLOCK_SIZES: [usize; 3] = [64 * 1024, 128 * 1024, 256 * 1024];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Codec {
    /// Stored as is: the block did not shrink enough, or compression is turned off.
    None = 0,
    Zstd = 1,
    Lz4 = 2,
}

impl Codec {
    pub fn from_u8(value: u8) -> Result<Codec> {
        match value {
            0 => Ok(Codec::None),
            1 => Ok(Codec::Zstd),
            2 => Ok(Codec::Lz4),
            other => Err(Error::Integrity(format!("unknown codec {other}"))),
        }
    }

    pub fn from_name(name: &str) -> Result<Codec> {
        match name {
            "none" => Ok(Codec::None),
            "zstd" => Ok(Codec::Zstd),
            "lz4" => Ok(Codec::Lz4),
            other => Err(Error::Invalid(format!("unknown codec {other:?}"))),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Codec::None => "none",
            Codec::Zstd => "zstd",
            Codec::Lz4 => "lz4",
        }
    }
}

/// How blocks are compressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub codec: Codec,
    /// Zstandard level (1 to 19). Ignored by the other codecs.
    pub level: i32,
    /// A block must shrink by at least this percentage, otherwise it is stored raw so that
    /// reading it costs nothing.
    pub min_gain_percent: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { codec: Codec::Zstd, level: 3, min_gain_percent: 5 }
    }
}

thread_local! {
    static COMPRESSORS: RefCell<Vec<(i32, zstd::bulk::Compressor<'static>)>> = const { RefCell::new(Vec::new()) };
    static DECOMPRESSOR: RefCell<Option<zstd::bulk::Decompressor<'static>>> = const { RefCell::new(None) };
}

fn zstd_compress(level: i32, data: &[u8]) -> Result<Vec<u8>> {
    COMPRESSORS.with(|cell| {
        let mut pool = cell.borrow_mut();
        let index = match pool.iter().position(|(l, _)| *l == level) {
            Some(i) => i,
            None => {
                let ctx = zstd::bulk::Compressor::new(level).map_err(|e| Error::io("zstd", e))?;
                pool.push((level, ctx));
                pool.len() - 1
            }
        };
        pool[index].1.compress(data).map_err(|e| Error::io("zstd", e))
    })
}

fn zstd_decompress(data: &[u8], len: usize) -> Result<Vec<u8>> {
    DECOMPRESSOR.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            *slot = Some(zstd::bulk::Decompressor::new().map_err(|e| Error::io("zstd", e))?);
        }
        let ctx = slot.as_mut().ok_or_else(|| Error::Integrity("zstd context".into()))?;
        ctx.decompress(data, len).map_err(|e| Error::Integrity(format!("zstd block: {e}")))
    })
}

/// Compress one block. Returns the codec actually used, which is [`Codec::None`] (borrowing the
/// input) when compression does not pay off.
pub fn compress<'a>(settings: &Settings, data: &'a [u8]) -> Result<(Codec, Cow<'a, [u8]>)> {
    if data.len() > MAX_BLOCK {
        return Err(Error::Invalid(format!("block of {} bytes exceeds the {MAX_BLOCK} byte limit", data.len())));
    }
    let packed = match settings.codec {
        Codec::None => return Ok((Codec::None, Cow::Borrowed(data))),
        // Tiny blocks cannot repay their frame overhead.
        _ if data.len() < 64 => return Ok((Codec::None, Cow::Borrowed(data))),
        Codec::Zstd => zstd_compress(settings.level, data)?,
        Codec::Lz4 => lz4_flex::block::compress(data),
    };
    let budget = data.len() as u64 * (100 - settings.min_gain_percent.min(99)) as u64 / 100;
    if packed.len() as u64 <= budget { Ok((settings.codec, Cow::Owned(packed))) } else { Ok((Codec::None, Cow::Borrowed(data))) }
}

/// Decompress one block that must expand to exactly `len` bytes.
pub fn decompress(codec: Codec, data: &[u8], len: usize) -> Result<Vec<u8>> {
    if len > MAX_BLOCK {
        return Err(Error::Integrity(format!("block claims {len} bytes, above the {MAX_BLOCK} byte limit")));
    }
    let out = match codec {
        Codec::None => data.to_vec(),
        Codec::Zstd => zstd_decompress(data, len)?,
        Codec::Lz4 => lz4_flex::block::decompress(data, len).map_err(|e| Error::Integrity(format!("lz4 block: {e}")))?,
    };
    if out.len() != len {
        return Err(Error::Integrity(format!("block expanded to {} bytes instead of {len}", out.len())));
    }
    Ok(out)
}

/// BLAKE3 of a block: its identity in content-addressed stores and its integrity check.
pub fn hash(data: &[u8]) -> [u8; 32] {
    *blake3::hash(data).as_bytes()
}

/// Version of the Zstandard library compiled into this build.
pub fn zstd_version() -> String {
    zstd::zstd_safe::version_string().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn text(len: usize) -> Vec<u8> {
        b"fn main() { println!(\"hello, world\"); }\n".iter().cycle().take(len).copied().collect()
    }

    fn noise(len: usize) -> Vec<u8> {
        let mut state = 0x9E3779B97F4A7C15u64;
        (0..len)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    #[test]
    fn round_trips_every_codec() {
        let data = text(128 * 1024);
        for codec in [Codec::None, Codec::Zstd, Codec::Lz4] {
            let (used, packed) = compress(&Settings { codec, level: 3, min_gain_percent: 5 }, &data).unwrap();
            assert_eq!(used, codec);
            assert_eq!(decompress(used, &packed, data.len()).unwrap(), data);
        }
    }

    #[test]
    fn incompressible_blocks_are_stored_raw() {
        let data = noise(64 * 1024);
        let (used, packed) = compress(&Settings::default(), &data).unwrap();
        assert_eq!(used, Codec::None);
        assert_eq!(packed.len(), data.len());
    }

    #[test]
    fn malformed_input_is_rejected_without_overallocating() {
        let data = text(4096);
        let (codec, packed) = compress(&Settings::default(), &data).unwrap();
        assert_eq!(codec, Codec::Zstd);
        assert!(decompress(codec, &packed, 100).is_err(), "claims fewer bytes than it holds");
        assert!(decompress(codec, &packed, 8192).is_err(), "claims more bytes than it holds");
        assert!(decompress(codec, &packed[..packed.len() / 2], data.len()).is_err(), "truncated");
        assert!(decompress(codec, &noise(500), 4096).is_err(), "garbage");
        assert!(decompress(Codec::Lz4, &noise(500), 4096).is_err(), "garbage lz4");
        assert!(decompress(codec, &packed, MAX_BLOCK + 1).is_err(), "above the hard limit");
        assert!(Codec::from_u8(9).is_err());
    }

    proptest! {
        #[test]
        fn any_block_round_trips(data in proptest::collection::vec(any::<u8>(), 0..20_000), level in 1i32..10, lz4 in any::<bool>()) {
            let settings = Settings { codec: if lz4 { Codec::Lz4 } else { Codec::Zstd }, level, min_gain_percent: 5 };
            let (codec, packed) = compress(&settings, &data).unwrap();
            prop_assert!(packed.len() <= data.len().max(1) || codec != Codec::None);
            prop_assert_eq!(decompress(codec, &packed, data.len()).unwrap(), data);
        }

        #[test]
        fn decompressing_garbage_never_panics(data in proptest::collection::vec(any::<u8>(), 0..4096), len in 0usize..200_000, codec in 0u8..3) {
            let _ = decompress(Codec::from_u8(codec).unwrap(), &data, len);
        }
    }
}
