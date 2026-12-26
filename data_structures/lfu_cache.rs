//! O(1) Least Frequently Used (LFU) cache with LRU tie-breaking.
//!
//! Uses a frequency-indexed doubly-linked order (`VecDeque` per bucket isn't
//! O(1) erase, so we store an arena-free index list using `HashMap` links).

use std::collections::HashMap;
use std::hash::Hash;

struct Entry<K, V> {
    value: V,
    freq: usize,
    prev: Option<K>,
    next: Option<K>,
}

struct FreqList<K> {
    head: Option<K>,
    tail: Option<K>,
}

/// An LFU cache that evicts the least frequently used key (LRU on ties).
pub struct LfuCache<K, V> {
    cap: usize,
    min_freq: usize,
    entries: HashMap<K, Entry<K, V>>,
    freqs: HashMap<usize, FreqList<K>>,
}

impl<K: Copy + Eq + Hash, V> LfuCache<K, V> {
    /// Creates a new LFU cache with the given `capacity`.
    pub fn new(capacity: usize) -> Self {
        Self {
            cap: capacity,
            min_freq: 0,
            entries: HashMap::new(),
            freqs: HashMap::new(),
        }
    }

    /// Returns the number of cached entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Retrieves a value by key and increments its usage frequency.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        if !self.entries.contains_key(key) {
            return None;
        }
        let k = *key;
        self.bump_freq(k);
        self.entries.get(&k).map(|e| &e.value)
    }

    /// Inserts or updates `key` with `value`, evicting the LFU item if full.
    pub fn put(&mut self, key: K, value: V) {
        if self.cap == 0 {
            return;
        }
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.value = value;
            self.bump_freq(key);
            return;
        }
        if self.entries.len() == self.cap {
            self.evict_one();
        }
        self.entries.insert(
            key,
            Entry {
                value,
                freq: 1,
                prev: None,
                next: None,
            },
        );
        self.push_front(1, key);
        self.min_freq = 1;
    }

    fn bump_freq(&mut self, key: K) {
        let old_freq = self.entries[&key].freq;
        self.remove_from_list(old_freq, key);
        if self.min_freq == old_freq && !self.freqs.contains_key(&old_freq) {
            self.min_freq += 1;
        }
        let new_freq = old_freq + 1;
        if let Some(e) = self.entries.get_mut(&key) {
            e.freq = new_freq;
        }
        self.push_front(new_freq, key);
    }

    fn push_front(&mut self, freq: usize, key: K) {
        let list = self.freqs.entry(freq).or_insert(FreqList {
            head: None,
            tail: None,
        });
        let old_head = list.head;
        list.head = Some(key);
        if list.tail.is_none() {
            list.tail = Some(key);
        }
        if let Some(e) = self.entries.get_mut(&key) {
            e.prev = None;
            e.next = old_head;
        }
        if let Some(h) = old_head {
            if let Some(he) = self.entries.get_mut(&h) {
                he.prev = Some(key);
            }
        }
    }

    fn remove_from_list(&mut self, freq: usize, key: K) {
        let (prev, next) = {
            let e = &self.entries[&key];
            (e.prev, e.next)
        };
        if let Some(p) = prev {
            if let Some(pe) = self.entries.get_mut(&p) {
                pe.next = next;
            }
        } else if let Some(list) = self.freqs.get_mut(&freq) {
            list.head = next;
        }
        if let Some(n) = next {
            if let Some(ne) = self.entries.get_mut(&n) {
                ne.prev = prev;
            }
        } else if let Some(list) = self.freqs.get_mut(&freq) {
            list.tail = prev;
        }
        if let Some(e) = self.entries.get_mut(&key) {
            e.prev = None;
            e.next = None;
        }
        if self.freqs.get(&freq).is_some_and(|l| l.head.is_none()) {
            self.freqs.remove(&freq);
        }
    }

    fn evict_one(&mut self) {
        let victim = self.freqs.get(&self.min_freq).and_then(|l| l.tail);
        if let Some(k) = victim {
            self.remove_from_list(self.min_freq, k);
            self.entries.remove(&k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_frequent_and_breaks_ties_by_lru() {
        let mut cache = LfuCache::new(2);
        cache.put(1, "one");
        cache.put(2, "two");
        assert_eq!(cache.get(&1), Some(&"one")); // freq(1)=2, freq(2)=1
        cache.put(3, "three"); // evicts 2
        assert_eq!(cache.get(&2), None);
        assert_eq!(cache.get(&3), Some(&"three")); // freq(3)=2, freq(1)=2
        assert_eq!(cache.get(&1), Some(&"one")); // freq(1)=3, freq(3)=2
        cache.put(4, "four"); // evicts 3
        assert_eq!(cache.get(&3), None);
        assert_eq!(cache.get(&4), Some(&"four"));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn zero_capacity_cache() {
        let mut cache = LfuCache::new(0);
        cache.put(1, 10);
        assert!(cache.is_empty());
        assert_eq!(cache.get(&1), None);
    }
}
