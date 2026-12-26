//! Deterministic XorShift64 PRNG and Fisher-Yates (Knuth) slice shuffle.

/// A fast, deterministic XorShift64 pseudorandom number generator.
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// Creates a new generator from a non-zero seed (0 falls back to a fixed constant).
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9e37_79b9_7f4a_7c15 } else { seed },
        }
    }

    /// Generates the next pseudorandom `u64`.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Returns a uniformly-reduced index in `0..upper` (requires `upper > 0`).
    pub fn next_range(&mut self, upper: usize) -> usize {
        assert!(upper > 0, "upper bound must be positive");
        (self.next_u64() as usize) % upper
    }
}

/// Randomly permutes `slice` in place using the Fisher-Yates algorithm.
pub fn fisher_yates_shuffle<T>(slice: &mut [T], rng: &mut XorShift64) {
    let n = slice.len();
    for i in (1..n).rev() {
        let j = rng.next_range(i + 1);
        slice.swap(i, j);
    }
}

/// Performs a partial shuffle selecting `k` elements into `slice[..k]`.
pub fn partial_shuffle<T>(slice: &mut [T], k: usize, rng: &mut XorShift64) {
    let n = slice.len();
    let count = k.min(n);
    for i in 0..count {
        let j = i + rng.next_range(n - i);
        slice.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffle_preserves_multiset_and_is_deterministic() {
        let mut a: Vec<i32> = (0..20).collect();
        let mut b = a.clone();
        fisher_yates_shuffle(&mut a, &mut XorShift64::new(42));
        fisher_yates_shuffle(&mut b, &mut XorShift64::new(42));
        assert_eq!(a, b);
        assert_ne!(a, (0..20).collect::<Vec<_>>());
        a.sort();
        assert_eq!(a, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn partial_shuffle_keeps_elements_unique() {
        let mut deck: Vec<i32> = (0..52).collect();
        partial_shuffle(&mut deck, 5, &mut XorShift64::new(12345));
        let mut hand = deck[..5].to_vec();
        hand.sort();
        hand.dedup();
        assert_eq!(hand.len(), 5);
    }
}
