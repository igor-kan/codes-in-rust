use crate::types::{CritBitNode, PrefixMatch};

const NONE: usize = usize::MAX;

pub struct CritBitTree {
    nodes: Vec<CritBitNode>,
    root: usize,
    size: usize,
}

fn bit_at(key: &str, bit_index: usize) -> bool {
    let byte_index = bit_index >> 3;
    let byte = if byte_index < key.len() {
        key.as_bytes()[byte_index]
    } else {
        0
    };
    byte & (0x80u8 >> (bit_index & 7)) != 0
}

fn valid_key(key: &str) -> bool {
    !key.as_bytes().contains(&0)
}

fn first_diff(a: &str, b: &str) -> usize {
    let mut i = 0;
    while bit_at(a, i) == bit_at(b, i) {
        i += 1;
    }
    i
}

impl CritBitTree {
    pub fn new() -> Self {
        Self { nodes: Vec::new(), root: NONE, size: 0 }
    }

    fn add_node(&mut self, node: CritBitNode) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    fn join(&mut self, crit: usize, a: usize, b: usize) -> usize {
        let new_key = self.nodes[b].key.clone().expect("join needs a leaf");
        let bit = 0x80u8 >> (crit & 7);
        let byte_index = crit >> 3;
        let goes_right = byte_index < new_key.len() && new_key.as_bytes()[byte_index] & bit != 0;
        let (left, right) = if goes_right { (a, b) } else { (b, a) };
        self.add_node(CritBitNode { crit, left, right, key: None, val: 0 })
    }

    fn insert_at(&mut self, node: usize, leaf: usize, crit: usize) -> usize {
        if node == NONE {
            return leaf;
        }
        if self.nodes[node].key.is_some() || crit < self.nodes[node].crit {
            return self.join(crit, node, leaf);
        }
        let pos = self.nodes[node].crit;
        let leaf_key = self.nodes[leaf].key.clone().expect("insert needs a leaf");
        if bit_at(&leaf_key, pos) {
            let right = self.nodes[node].right;
            let child = self.insert_at(right, leaf, crit);
            self.nodes[node].right = child;
        } else {
            let left = self.nodes[node].left;
            let child = self.insert_at(left, leaf, crit);
            self.nodes[node].left = child;
        }
        node
    }

    pub fn put(&mut self, key: &str, val: i64) -> bool {
        if !valid_key(key) {
            return false;
        }
        let leaf = self.add_node(CritBitNode {
            crit: 0,
            left: NONE,
            right: NONE,
            key: Some(key.to_string()),
            val,
        });
        if self.root == NONE {
            self.root = leaf;
            self.size += 1;
            return true;
        }
        let mut found = self.root;
        while self.nodes[found].key.is_none() {
            let pos = self.nodes[found].crit;
            found = if bit_at(key, pos) {
                self.nodes[found].right
            } else {
                self.nodes[found].left
            };
        }
        if self.nodes[found].key.as_deref() == Some(key) {
            self.nodes[found].val = val;
            self.nodes.pop();
            return true;
        }
        let crit = first_diff(key, self.nodes[found].key.as_deref().expect("leaf key"));
        let root = self.insert_at(self.root, leaf, crit);
        self.root = root;
        self.size += 1;
        true
    }

    pub fn get(&self, key: &str) -> Option<i64> {
        if self.root == NONE {
            return None;
        }
        let mut node = self.root;
        while self.nodes[node].key.is_none() {
            let pos = self.nodes[node].crit;
            node = if bit_at(key, pos) {
                self.nodes[node].right
            } else {
                self.nodes[node].left
            };
        }
        match &self.nodes[node].key {
            Some(stored) if stored == key => Some(self.nodes[node].val),
            _ => None,
        }
    }

    fn collect(&self, node: usize, prefix: &str, out: &mut Vec<PrefixMatch>) {
        match &self.nodes[node].key {
            Some(key) => {
                if key.starts_with(prefix) {
                    out.push(PrefixMatch { key: key.clone(), val: self.nodes[node].val });
                }
            }
            None => {
                self.collect(self.nodes[node].left, prefix, out);
                self.collect(self.nodes[node].right, prefix, out);
            }
        }
    }

    fn walk_prefix(&self, node: usize, prefix: &str, prefix_bits: usize, out: &mut Vec<PrefixMatch>) {
        if self.nodes[node].key.is_some() || self.nodes[node].crit >= prefix_bits {
            self.collect(node, prefix, out);
            return;
        }
        let pos = self.nodes[node].crit;
        if bit_at(prefix, pos) {
            self.walk_prefix(self.nodes[node].right, prefix, prefix_bits, out);
        } else {
            self.walk_prefix(self.nodes[node].left, prefix, prefix_bits, out);
        }
    }

    pub fn with_prefix(&self, prefix: &str) -> Vec<PrefixMatch> {
        let mut out = Vec::new();
        if self.root == NONE {
            return out;
        }
        self.walk_prefix(self.root, prefix, prefix.len() * 8, &mut out);
        out.sort_by(|a, b| a.key.cmp(&b.key));
        out
    }

    pub fn size(&self) -> usize {
        self.size
    }
}
