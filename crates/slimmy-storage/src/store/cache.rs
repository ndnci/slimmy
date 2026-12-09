//! Bounded cache of decompressed blocks, least recently used first out.

use crate::format::Hash;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

pub struct BlockCache {
    blocks: HashMap<Hash, (Arc<Vec<u8>>, u64)>,
    order: BTreeMap<u64, Hash>,
    tick: u64,
    bytes: usize,
    capacity: usize,
}

impl BlockCache {
    pub fn new(capacity: usize) -> BlockCache {
        BlockCache { blocks: HashMap::new(), order: BTreeMap::new(), tick: 0, bytes: 0, capacity }
    }

    pub fn get(&mut self, hash: &Hash) -> Option<Arc<Vec<u8>>> {
        let (data, tick) = self.blocks.get_mut(hash)?;
        self.order.remove(tick);
        self.tick += 1;
        *tick = self.tick;
        self.order.insert(self.tick, *hash);
        Some(data.clone())
    }

    pub fn insert(&mut self, hash: Hash, data: Arc<Vec<u8>>) {
        if data.len() > self.capacity {
            return;
        }
        if let Some((old, tick)) = self.blocks.remove(&hash) {
            self.order.remove(&tick);
            self.bytes -= old.len();
        }
        self.tick += 1;
        self.bytes += data.len();
        self.blocks.insert(hash, (data, self.tick));
        self.order.insert(self.tick, hash);
        while self.bytes > self.capacity {
            let Some((_, oldest)) = self.order.pop_first() else { break };
            if let Some((evicted, _)) = self.blocks.remove(&oldest) {
                self.bytes -= evicted.len();
            }
        }
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_the_least_recently_used_block_and_stays_bounded() {
        let mut cache = BlockCache::new(300);
        for i in 0..3u8 {
            cache.insert([i; 32], Arc::new(vec![i; 100]));
        }
        assert!(cache.get(&[0; 32]).is_some(), "touching block 0 makes block 1 the oldest");
        cache.insert([3; 32], Arc::new(vec![3; 100]));
        assert!(cache.get(&[1; 32]).is_none());
        assert!(cache.get(&[0; 32]).is_some() && cache.get(&[2; 32]).is_some() && cache.get(&[3; 32]).is_some());
        assert_eq!(cache.bytes(), 300);
        cache.insert([9; 32], Arc::new(vec![0; 1000]));
        assert!(cache.get(&[9; 32]).is_none(), "a block larger than the cache is not kept");
        cache.insert([0; 32], Arc::new(vec![0; 50]));
        assert_eq!(cache.bytes(), 250, "replacing a block adjusts the accounting");
    }
}
