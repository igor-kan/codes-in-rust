//! Basic binary-tree Rope data structure for string concatenation and indexing.
//!
//! Stores text chunks in leaf nodes and caches subtree byte lengths in internal
//! nodes, supporting O(log n) indexing on balanced trees and O(1) concat.

/// A node in the rope binary tree.
#[derive(Clone, Debug)]
enum RopeNode {
    Leaf(String),
    Branch {
        left_len: usize,
        total_len: usize,
        left: Box<RopeNode>,
        right: Box<RopeNode>,
    },
}

impl RopeNode {
    fn len(&self) -> usize {
        match self {
            RopeNode::Leaf(s) => s.len(),
            RopeNode::Branch { total_len, .. } => *total_len,
        }
    }
}

/// An immutable-style binary-tree rope over ASCII/UTF-8 byte offsets.
#[derive(Clone, Debug)]
pub struct Rope {
    root: RopeNode,
}

impl Rope {
    /// Creates a rope containing a single leaf string.
    pub fn from_str(s: &str) -> Self {
        Self {
            root: RopeNode::Leaf(s.to_owned()),
        }
    }

    /// Returns the total byte length of the rope.
    pub fn len(&self) -> usize {
        self.root.len()
    }

    /// Returns `true` if the rope has zero bytes.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Concatenates two ropes into a new branch node in O(1) time.
    pub fn concat(self, other: Self) -> Self {
        let left_len = self.len();
        let total_len = left_len + other.len();
        if left_len == 0 {
            return other;
        }
        if other.len() == 0 {
            return self;
        }
        Self {
            root: RopeNode::Branch {
                left_len,
                total_len,
                left: Box::new(self.root),
                right: Box::new(other.root),
            },
        }
    }

    /// Returns the byte at `index`, if in bounds.
    pub fn byte_at(&self, mut index: usize) -> Option<u8> {
        let mut cur = &self.root;
        loop {
            match cur {
                RopeNode::Leaf(s) => return s.as_bytes().get(index).copied(),
                RopeNode::Branch {
                    left_len,
                    left,
                    right,
                    ..
                } => {
                    if index < *left_len {
                        cur = left;
                    } else {
                        index -= *left_len;
                        cur = right;
                    }
                }
            }
        }
    }

    /// Collects the entire rope into a contiguous `String`.
    pub fn collect_string(&self) -> String {
        fn gather(node: &RopeNode, out: &mut String) {
            match node {
                RopeNode::Leaf(s) => out.push_str(s),
                RopeNode::Branch { left, right, .. } => {
                    gather(left, out);
                    gather(right, out);
                }
            }
        }
        let mut out = String::with_capacity(self.len());
        gather(&self.root, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concat_index_and_collect() {
        let r = Rope::from_str("Hello, ")
            .concat(Rope::from_str("Rust "))
            .concat(Rope::from_str("Rope!"));
        assert_eq!(r.len(), 17);
        assert_eq!(r.byte_at(0), Some(b'H'));
        assert_eq!(r.byte_at(7), Some(b'R'));
        assert_eq!(r.byte_at(16), Some(b'!'));
        assert_eq!(r.byte_at(17), None);
        assert_eq!(r.collect_string(), "Hello, Rust Rope!");
    }

    #[test]
    fn empty_concat_is_identity() {
        let r = Rope::from_str("").concat(Rope::from_str("abc")).concat(Rope::from_str(""));
        assert_eq!(r.len(), 3);
        assert_eq!(r.collect_string(), "abc");
    }
}
