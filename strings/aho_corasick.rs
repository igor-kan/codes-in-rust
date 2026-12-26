//! Aho-Corasick multi-pattern string matching automaton over byte alphabets.

use std::collections::VecDeque;

struct Node {
    next: [Option<usize>; 256],
    fail: usize,
    output: Vec<usize>,
}

impl Node {
    fn new() -> Self {
        Self {
            next: [None; 256],
            fail: 0,
            output: Vec::new(),
        }
    }
}

/// Multi-pattern matcher finding all occurrences in O(|text| + |matches|) time.
pub struct AhoCorasick {
    nodes: Vec<Node>,
    pat_lens: Vec<usize>,
}

impl AhoCorasick {
    /// Builds an Aho-Corasick automaton from `patterns`.
    pub fn build(patterns: &[&[u8]]) -> Self {
        let mut nodes = vec![Node::new()];
        let mut pat_lens = Vec::with_capacity(patterns.len());
        for (pid, &pat) in patterns.iter().enumerate() {
            pat_lens.push(pat.len());
            let mut cur = 0usize;
            for &b in pat {
                let idx = b as usize;
                let next_id = if let Some(n) = nodes[cur].next[idx] {
                    n
                } else {
                    let n = nodes.len();
                    nodes.push(Node::new());
                    nodes[cur].next[idx] = Some(n);
                    n
                };
                cur = next_id;
            }
            nodes[cur].output.push(pid);
        }

        let mut queue = VecDeque::new();
        for c in 0..256 {
            if let Some(child) = nodes[0].next[c] {
                nodes[child].fail = 0;
                queue.push_back(child);
            }
        }

        while let Some(u) = queue.pop_front() {
            for c in 0..256 {
                if let Some(v) = nodes[u].next[c] {
                    let mut f = nodes[u].fail;
                    while f != 0 && nodes[f].next[c].is_none() {
                        f = nodes[f].fail;
                    }
                    let fail_target = nodes[f].next[c].unwrap_or(0);
                    nodes[v].fail = fail_target;
                    let extra = nodes[fail_target].output.clone();
                    nodes[v].output.extend(extra);
                    queue.push_back(v);
                }
            }
        }

        Self { nodes, pat_lens }
    }

    /// Finds all matches in `text` as `(pattern_index, start_offset)` pairs.
    pub fn find_all(&self, text: &[u8]) -> Vec<(usize, usize)> {
        let mut matches = Vec::new();
        let mut state = 0usize;
        for (pos, &b) in text.iter().enumerate() {
            let c = b as usize;
            while state != 0 && self.nodes[state].next[c].is_none() {
                state = self.nodes[state].fail;
            }
            state = self.nodes[state].next[c].unwrap_or(0);
            for &pid in &self.nodes[state].output {
                let start = pos + 1 - self.pat_lens[pid];
                matches.push((pid, start));
            }
        }
        matches
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_overlapping_multi_patterns() {
        let patterns: &[&[u8]] = &[b"he", b"she", b"his", b"hers"];
        let ac = AhoCorasick::build(patterns);
        let hits = ac.find_all(b"ahishers");
        assert!(hits.contains(&(2, 1))); // "his"
        assert!(hits.contains(&(1, 3))); // "she"
        assert!(hits.contains(&(0, 4))); // "he"
        assert!(hits.contains(&(3, 4))); // "hers"
        assert_eq!(hits.len(), 4);
    }
}
