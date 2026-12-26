//! Bloom filter using Kirsch-Mitzenmacher double hashing.
//!
//! Provides probabilistic set membership with configurable bit capacity
//! and number of hash probes. False positives are possible; false negatives
//! cannot occur for inserted keys.

/// A space-efficient probabilistic set membership filter.
pub struct BloomFilter {
    bits: Vec<u64>,
    num_bits: usize,
    num_hashes: usize,
}

impl BloomFilter {
    /// Creates a new Bloom filter with at least `num_bits` bits and `num_hashes` probes.
    ///
    /// # Panics
    /// Panics if `num_bits == 0` or `num_hashes == 0`.
    pub fn new(num_bits: usize, num_hashes: usize) -> Self {
        assert!(num_bits > 0, "num_bits must be positive");
        assert!(num_hashes > 0, "num_hashes must be positive");
        let words = num_bits.div_ceil(64);
        Self {
            bits: vec![0u64; words],
            num_bits,
            num_hashes,
        }
    }

    /// Inserts a byte slice into the filter.
    pub fn insert(&mut self, item: &[u8]) {
        let (h1, h2) = Self::hash_pair(item);
        for i in 0..self.num_hashes {
            let idx = self.probe(h1, h2, i);
            self.bits[idx / 64] |= 1u64 << (idx % 64);
        }
    }

    /// Returns `true` if `item` may be in the set, or `false` if it is definitely absent.
    pub fn contains(&self, item: &[u8]) -> bool {
        let (h1, h2) = Self::hash_pair(item);
        for i in 0..self.num_hashes {
            let idx = self.probe(h1, h2, i);
            if (self.bits[idx / 64] & (1u64 << (idx % 64))) == 0 {
                return false;
            }
        }
        true
    }

    /// Clears all bits in the filter.
    pub fn clear(&mut self) {
        self.bits.fill(0);
    }

    /// Returns the total bit capacity.
    pub fn bit_len(&self) -> usize {
        self.num_bits
    }

    fn probe(&self, h1: u64, h2: u64, i: usize) -> usize {
        let combined = h1.wrapping_add((i as u64).wrapping_mul(h2));
        (combined as usize) % self.num_bits
    }

    fn hash_pair(data: &[u8]) -> (u64, u64) {
        // FNV-1a 64-bit
        let mut h1: u64 = 0xcbf29ce484222325;
        for &b in data {
            h1 ^= b as u64;
            h1 = h1.wrapping_mul(0x100000001b3);
        }
        // SplitMix64 avalanche for an independent second hash
        let mut z = h1.wrapping_add(0x9e3779b97f4a7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        let h2 = (z ^ (z >> 31)) | 1;
        (h1, h2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserted_items_are_present() {
        let mut bf = BloomFilter::new(1024, 4);
        let words = ["rust", "bloom", "filter", "hashing", "algorithm"];
        for w in words {
            bf.insert(w.as_bytes());
        }
        for w in words {
            assert!(bf.contains(w.as_bytes()));
        }
    }

    #[test]
    fn low_false_positive_rate() {
        let mut bf = BloomFilter::new(4096, 5);
        for i in 0..200u32 {
            bf.insert(&i.to_le_bytes());
        }
        let mut fps = 0;
        for i in 1000..1500u32 {
            if bf.contains(&i.to_le_bytes()) {
                fps += 1;
            }
        }
        assert!(fps < 15, "unexpectedly high false positives: {fps}");
    }

    #[test]
    fn clear_resets_filter() {
        let mut bf = BloomFilter::new(256, 3);
        bf.insert(b"alpha");
        assert!(bf.contains(b"alpha"));
        bf.clear();
        assert!(!bf.contains(b"alpha"));
    }
}
