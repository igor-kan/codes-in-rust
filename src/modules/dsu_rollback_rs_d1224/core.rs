use crate::types::UndoOp;

pub struct RollbackDsu {
    parent: Vec<usize>,
    rank: Vec<usize>,
    hist: Vec<UndoOp>,
    comps: usize,
}

impl RollbackDsu {
    pub fn new(n: usize) -> Self {
        Self { parent: (0..n).collect(), rank: vec![0; n], hist: Vec::new(), comps: n }
    }
    pub fn find(&self, mut x: usize) -> usize {
        while self.parent[x] != x { x = self.parent[x]; }
        x
    }
    pub fn snapshot(&self) -> usize { self.hist.len() }
    pub fn components(&self) -> usize { self.comps }
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb { return false; }
        if self.rank[ra] < self.rank[rb] { std::mem::swap(&mut ra, &mut rb); }
        self.hist.push(UndoOp { child: rb, root: ra, prev_rank: self.rank[ra] });
        self.parent[rb] = ra;
        if self.rank[ra] == self.rank[rb] { self.rank[ra] += 1; }
        self.comps -= 1;
        true
    }
    pub fn rollback(&mut self, snap: usize) {
        while self.hist.len() > snap {
            let op = self.hist.pop().unwrap();
            self.parent[op.child] = op.child;
            self.rank[op.root] = op.prev_rank;
            self.comps += 1;
        }
    }
}
