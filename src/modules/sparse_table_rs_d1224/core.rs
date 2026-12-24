pub struct SparseRmq {
    lg: Vec<usize>,
    st: Vec<Vec<i64>>,
}

impl SparseRmq {
    pub fn new(a: &[i64]) -> Self {
        let n = a.len();
        let mut lg = vec![0usize; n + 1];
        for i in 2..=n { lg[i] = lg[i >> 1] + 1; }
        let levels = lg[n] + 1;
        let mut st = vec![vec![0i64; n]; levels];
        st[0].copy_from_slice(a);
        for k in 1..levels {
            let half = 1 << (k - 1);
            for i in 0..=(n - (1 << k)) {
                st[k][i] = st[k - 1][i].min(st[k - 1][i + half]);
            }
        }
        Self { lg, st }
    }
    pub fn query(&self, l: usize, r: usize) -> i64 {
        let k = self.lg[r - l + 1];
        self.st[k][l].min(self.st[k][r + 1 - (1 << k)])
    }
}
