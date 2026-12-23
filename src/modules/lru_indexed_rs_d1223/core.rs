use std::collections::HashMap;

struct Node { key: i64, val: i64, prev: Option<usize>, next: Option<usize> }

pub struct LruCache {
    cap: usize,
    map: HashMap<i64, usize>,
    nodes: Vec<Node>,
    head: Option<usize>,
    tail: Option<usize>,
}

impl LruCache {
    pub fn new(cap: usize) -> Self {
        Self { cap: cap.max(1), map: HashMap::new(), nodes: Vec::new(), head: None, tail: None }
    }
    fn detach(&mut self, id: usize) {
        let (p, n) = (self.nodes[id].prev, self.nodes[id].next);
        if let Some(pi) = p { self.nodes[pi].next = n; } else { self.head = n; }
        if let Some(ni) = n { self.nodes[ni].prev = p; } else { self.tail = p; }
        self.nodes[id].prev = None; self.nodes[id].next = None;
    }
    fn push_front(&mut self, id: usize) {
        self.nodes[id].prev = None;
        self.nodes[id].next = self.head;
        if let Some(h) = self.head { self.nodes[h].prev = Some(id); } else { self.tail = Some(id); }
        self.head = Some(id);
    }
    pub fn get(&mut self, key: i64) -> Option<i64> {
        let &id = self.map.get(&key)?;
        self.detach(id); self.push_front(id);
        Some(self.nodes[id].val)
    }
    pub fn put(&mut self, key: i64, val: i64) {
        if let Some(&id) = self.map.get(&key) {
            self.nodes[id].val = val;
            self.detach(id); self.push_front(id);
            return;
        }
        if self.map.len() >= self.cap {
            if let Some(tid) = self.tail {
                let old_k = self.nodes[tid].key;
                self.detach(tid); self.map.remove(&old_k);
                self.nodes[tid].key = key; self.nodes[tid].val = val;
                self.push_front(tid); self.map.insert(key, tid);
                return;
            }
        }
        let id = self.nodes.len();
        self.nodes.push(Node { key, val, prev: None, next: None });
        self.push_front(id); self.map.insert(key, id);
    }
}
