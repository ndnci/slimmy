//! Estimates what compression would save by compressing a sample of real blocks. Nothing is
//! written; whole files are never loaded.

use crate::{Settings, compress};
use slimmy_core::Result;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sample {
    /// Bytes read and compressed.
    pub sampled: u64,
    /// Size of those bytes once compressed.
    pub compressed: u64,
}

impl Sample {
    pub fn add(&mut self, other: Sample) {
        self.sampled += other.sampled;
        self.compressed += other.compressed;
    }

    /// Compressed size as a fraction of the original (1.0 when nothing was sampled).
    pub fn ratio(&self) -> f64 {
        if self.sampled == 0 { 1.0 } else { self.compressed as f64 / self.sampled as f64 }
    }

    /// Project the sampled ratio onto `physical` bytes.
    pub fn savings_for(&self, physical: u64) -> u64 {
        if self.sampled == 0 {
            return 0;
        }
        (physical as f64 * (1.0 - self.ratio()).max(0.0)) as u64
    }
}

/// Compress up to `max_blocks` blocks spread evenly over the file.
pub fn sample_file(path: &Path, len: u64, block_size: usize, max_blocks: u64, settings: &Settings) -> Result<Sample> {
    let mut sample = Sample::default();
    if len == 0 || max_blocks == 0 {
        return Ok(sample);
    }
    let mut file = File::open(path).map_err(|e| slimmy_core::Error::io(path.display().to_string(), e))?;
    let blocks = len.div_ceil(block_size as u64);
    let step = blocks.div_ceil(max_blocks).max(1);
    let mut buffer = vec![0u8; block_size];
    let mut index = 0;
    while index < blocks {
        let offset = index * block_size as u64;
        file.seek(SeekFrom::Start(offset)).map_err(|e| slimmy_core::Error::io(path.display().to_string(), e))?;
        let mut filled = 0;
        while filled < block_size {
            match file.read(&mut buffer[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(slimmy_core::Error::io(path.display().to_string(), e)),
            }
        }
        if filled == 0 {
            break;
        }
        let (_, packed) = compress(settings, &buffer[..filled])?;
        sample.sampled += filled as u64;
        sample.compressed += packed.len() as u64;
        index += step;
    }
    Ok(sample)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_a_bounded_number_of_blocks() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("big");
        let data: Vec<u8> = b"abcdefgh".iter().cycle().take(10 * 4096).copied().collect();
        std::fs::write(&path, &data).unwrap();
        let s = sample_file(&path, data.len() as u64, 4096, 3, &Settings::default()).unwrap();
        assert!(s.sampled <= 3 * 4096, "sampled {} bytes", s.sampled);
        assert!(s.ratio() < 0.2);
        assert!(s.savings_for(1000) > 800);
        let all = sample_file(&path, data.len() as u64, 4096, 100, &Settings::default()).unwrap();
        assert_eq!(all.sampled, data.len() as u64);
    }

    #[test]
    fn nothing_sampled_means_no_claimed_savings() {
        assert_eq!(Sample::default().savings_for(1_000_000), 0);
    }
}
