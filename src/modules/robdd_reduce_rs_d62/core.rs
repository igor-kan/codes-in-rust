use std::collections::HashMap;

use crate::types::BddStats;

const OP_AND: u8 = 0;
const OP_OR: u8 = 1;
const OP_XOR: u8 = 2;

#[derive(Debug, Clone, Copy)]
struct Node {
    variable: usize,
    low: usize,
    high: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct NodeKey {
    variable: usize,
    low: usize,
    high: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ApplyKey {
    op: u8,
    a: usize,
    b: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct SatKey {
    node: usize,
    level: usize,
}

pub struct Robdd {
    n: usize,
    nodes: Vec<Node>,
    unique: HashMap<NodeKey, usize>,
    apply_memo: HashMap<ApplyKey, usize>,
    not_memo: HashMap<usize, usize>,
    sat_memo: HashMap<SatKey, u64>,
}

impl Robdd {
    pub fn new(n: usize) -> Self {
        Self {
            n,
            nodes: vec![Node { variable: n, low: 0, high: 0 }, Node { variable: n, low: 0, high: 0 }],
            unique: HashMap::new(),
            apply_memo: HashMap::new(),
            not_memo: HashMap::new(),
            sat_memo: HashMap::new(),
        }
    }

    fn var_of(&self, id: usize) -> usize {
        if id == crate::types::BDD_FALSE || id == crate::types::BDD_TRUE {
            self.n
        } else {
            self.nodes[id].variable
        }
    }

    fn mk(&mut self, variable: usize, low: usize, high: usize) -> usize {
        if low == high {
            return low;
        }
        let key = NodeKey { variable, low, high };
        if let Some(&id) = self.unique.get(&key) {
            return id;
        }
        let id = self.nodes.len();
        self.nodes.push(Node { variable, low, high });
        self.unique.insert(key, id);
        id
    }

    pub fn variable(&mut self, i: usize) -> usize {
        if i >= self.n {
            return crate::types::BDD_FALSE;
        }
        self.mk(i, crate::types::BDD_FALSE, crate::types::BDD_TRUE)
    }

    pub fn not(&mut self, a: usize) -> usize {
        if a == crate::types::BDD_FALSE {
            return crate::types::BDD_TRUE;
        }
        if a == crate::types::BDD_TRUE {
            return crate::types::BDD_FALSE;
        }
        if let Some(&id) = self.not_memo.get(&a) {
            return id;
        }
        let node = self.nodes[a];
        let low = self.not(node.low);
        let high = self.not(node.high);
        let res = self.mk(node.variable, low, high);
        self.not_memo.insert(a, res);
        res
    }

    fn apply(&mut self, op: u8, a: usize, b: usize) -> usize {
        if op == OP_AND {
            if a == crate::types::BDD_FALSE || b == crate::types::BDD_FALSE {
                return crate::types::BDD_FALSE;
            }
            if a == crate::types::BDD_TRUE {
                return b;
            }
            if b == crate::types::BDD_TRUE {
                return a;
            }
        } else if op == OP_OR {
            if a == crate::types::BDD_TRUE || b == crate::types::BDD_TRUE {
                return crate::types::BDD_TRUE;
            }
            if a == crate::types::BDD_FALSE {
                return b;
            }
            if b == crate::types::BDD_FALSE {
                return a;
            }
        } else {
            if a == crate::types::BDD_FALSE {
                return b;
            }
            if b == crate::types::BDD_FALSE {
                return a;
            }
            if a == crate::types::BDD_TRUE {
                return self.not(b);
            }
            if b == crate::types::BDD_TRUE {
                return self.not(a);
            }
        }
        let key = ApplyKey { op, a, b };
        if let Some(&id) = self.apply_memo.get(&key) {
            return id;
        }
        let va = self.var_of(a);
        let vb = self.var_of(b);
        let v = va.min(vb);
        let (a_low, a_high) = if va == v {
            (self.nodes[a].low, self.nodes[a].high)
        } else {
            (a, a)
        };
        let (b_low, b_high) = if vb == v {
            (self.nodes[b].low, self.nodes[b].high)
        } else {
            (b, b)
        };
        let low = self.apply(op, a_low, b_low);
        let high = self.apply(op, a_high, b_high);
        let res = self.mk(v, low, high);
        self.apply_memo.insert(key, res);
        res
    }

    pub fn and(&mut self, a: usize, b: usize) -> usize {
        self.apply(OP_AND, a, b)
    }

    pub fn or(&mut self, a: usize, b: usize) -> usize {
        self.apply(OP_OR, a, b)
    }

    pub fn xor(&mut self, a: usize, b: usize) -> usize {
        self.apply(OP_XOR, a, b)
    }

    pub fn evaluate(&self, root: usize, assignment: &[bool]) -> bool {
        let mut node = root;
        while node != crate::types::BDD_FALSE && node != crate::types::BDD_TRUE {
            let v = self.nodes[node].variable;
            if v >= assignment.len() {
                return false;
            }
            node = if assignment[v] {
                self.nodes[node].high
            } else {
                self.nodes[node].low
            };
        }
        node == crate::types::BDD_TRUE
    }

    fn sat(&mut self, node: usize, level: usize) -> u64 {
        if node == crate::types::BDD_FALSE {
            return 0;
        }
        if node == crate::types::BDD_TRUE {
            if level >= self.n {
                return 1;
            }
            return 1u64 << (self.n - level);
        }
        let key = SatKey { node, level };
        if let Some(&value) = self.sat_memo.get(&key) {
            return value;
        }
        let current = self.nodes[node];
        let free = current.variable.saturating_sub(level);
        let low = self.sat(current.low, current.variable + 1);
        let high = self.sat(current.high, current.variable + 1);
        let res = (low + high) << free;
        self.sat_memo.insert(key, res);
        res
    }

    pub fn sat_count(&mut self, root: usize) -> u64 {
        self.sat(root, 0)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn stats(&self) -> BddStats {
        BddStats { nodes: self.nodes.len(), vars: self.n }
    }
}
