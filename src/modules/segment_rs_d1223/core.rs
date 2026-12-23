use crate::types::Affine;

pub struct SegTreeAffine {
    n: usize,
    tr: Vec<Affine>,
}

fn compose(first: Affine, second: Affine) -> Affine {
    Affine { mul: first.mul * second.mul, add: second.mul * first.add + second.add }
}

impl SegTreeAffine {
    pub fn new(items: &[Affine]) -> Self {
        let n = items.len().next_power_of_two();
        let id = Affine { mul: 1, add: 0 };
        let mut tr = vec![id; 2 * n];
        tr[n..n + items.len()].copy_from_slice(items);
        for i in (1..n).rev() { tr[i] = compose(tr[2 * i], tr[2 * i + 1]); }
        Self { n, tr }
    }
    pub fn fold(&self, mut l: usize, mut r: usize) -> Affine {
        let id = Affine { mul: 1, add: 0 };
        let (mut left_acc, mut right_acc) = (id, id);
        l += self.n; r += self.n;
        while l < r {
            if (l & 1) == 1 { left_acc = compose(left_acc, self.tr[l]); l += 1; }
            if (r & 1) == 1 { r -= 1; right_acc = compose(self.tr[r], right_acc); }
            l >>= 1; r >>= 1;
        }
        compose(left_acc, right_acc)
    }
}
