pub struct FenwickTree {
    n: usize,
    bit: Vec<i64>,
}

impl FenwickTree {
    pub fn new(n: usize) -> Self { Self { n, bit: vec![0; n + 1] } }
    pub fn add(&mut self, mut i: usize, delta: i64) {
        i += 1;
        while i <= self.n { self.bit[i] += delta; i += i & i.wrapping_neg(); }
    }
    pub fn prefix_sum(&self, i: usize) -> i64 {
        let mut s = 0;
        let mut k = (i + 1).min(self.n);
        while k > 0 { s += self.bit[k]; k -= k & k.wrapping_neg(); }
        s
    }
    pub fn lower_bound(&self, mut target: i64) -> usize {
        let mut pos = 0usize;
        let mut pw = 1usize;
        while pw <= self.n { pw <<= 1; }
        while pw > 0 {
            if pos + pw <= self.n && self.bit[pos + pw] < target {
                target -= self.bit[pos + pw];
                pos += pw;
            }
            pw >>= 1;
        }
        pos
    }
}
