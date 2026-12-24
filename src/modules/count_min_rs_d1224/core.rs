pub struct CountMin {
    width: usize,
    seeds: Vec<u64>,
    rows: Vec<Vec<u64>>,
}

impl CountMin {
    pub fn new(depth: usize, width: usize) -> Self {
        let seeds = (0..depth).map(|r| 0x9e3779b97f4a7c15u64 ^ ((r as u64 + 1) * 1315423911)).collect();
        Self { width, seeds, rows: vec![vec![0; width]; depth] }
    }
    fn bucket(&self, row: usize, key: u64) -> usize {
        let mut x = key ^ self.seeds[row];
        x ^= x >> 33; x = x.wrapping_mul(0xff51afd7ed558ccd); x ^= x >> 33;
        (x as usize) % self.width
    }
    pub fn add(&mut self, key: u64, cnt: u64) {
        for r in 0..self.seeds.len() { let c = self.bucket(r, key); self.rows[r][c] += cnt; }
    }
    pub fn estimate(&self, key: u64) -> u64 {
        (0..self.seeds.len()).map(|r| self.rows[r][self.bucket(r, key)]).min().unwrap_or(0)
    }
}
