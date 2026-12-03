//! Byte-budget LRU shared by the wasm poster cache; pure, no DOM, native-tested.
//!
//! Eviction is by total bytes, oldest use first. An entry larger than the whole budget is not
//! stored (it could never fit next to anything else).

use std::collections::{HashMap, VecDeque};

pub struct ByteLru<V> {
    capacity: usize,
    total: usize,
    /// Front = least recently used.
    order: VecDeque<String>,
    entries: HashMap<String, (Vec<u8>, V)>,
}

impl<V> ByteLru<V> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            total: 0,
            order: VecDeque::new(),
            entries: HashMap::new(),
        }
    }

    /// Look up and mark as most recently used; `None` leaves the order untouched.
    pub fn get(&mut self, key: &str) -> Option<(&[u8], &V)> {
        if !self.entries.contains_key(key) {
            return None;
        }
        self.touch(key);
        self.entries.get(key).map(|(bytes, value)| (bytes.as_slice(), value))
    }

    /// Insert or replace an entry, then evict until the byte total fits.
    pub fn put(&mut self, key: String, bytes: Vec<u8>, value: V) {
        if let Some((old, _)) = self.entries.remove(&key) {
            self.total -= old.len();
            if let Some(index) = self.order.iter().position(|item| item == &key) {
                self.order.remove(index);
            }
        }
        if bytes.len() > self.capacity {
            return;
        }
        self.total += bytes.len();
        self.order.push_back(key.clone());
        self.entries.insert(key, (bytes, value));
        while self.total > self.capacity {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some((old, _)) = self.entries.remove(&oldest) {
                self.total -= old.len();
            }
        }
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let Some((old, _)) = self.entries.remove(key) else {
            return false;
        };
        self.total -= old.len();
        if let Some(index) = self.order.iter().position(|item| item == key) {
            self.order.remove(index);
        }
        true
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.total = 0;
    }

    pub fn total_bytes(&self) -> usize {
        self.total
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    fn touch(&mut self, key: &str) {
        if let Some(index) = self.order.iter().position(|item| item == key) {
            self.order.remove(index);
        }
        self.order.push_back(key.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(len: usize) -> Vec<u8> {
        vec![0; len]
    }

    #[test]
    fn evicts_the_least_recently_used_entry_by_total_bytes() {
        let mut cache = ByteLru::new(10);
        cache.put("a".to_string(), bytes(4), 1);
        cache.put("b".to_string(), bytes(4), 2);
        assert_eq!(cache.total_bytes(), 8);
        // A use refreshes "a"; adding 4 more must evict "b", not "a".
        assert_eq!(cache.get("a").map(|(_, value)| *value), Some(1));
        cache.put("c".to_string(), bytes(4), 3);
        assert_eq!(cache.len(), 2);
        assert!(cache.get("a").is_some());
        assert!(cache.get("b").is_none());
        assert_eq!(cache.total_bytes(), 8);
    }

    #[test]
    fn replacing_an_entry_adjusts_the_total() {
        let mut cache = ByteLru::new(10);
        cache.put("a".to_string(), bytes(4), 1);
        cache.put("a".to_string(), bytes(6), 2);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.total_bytes(), 6);
        assert_eq!(cache.get("a").map(|(data, value)| (data.len(), *value)), Some((6, 2)));
    }

    #[test]
    fn skips_entries_larger_than_the_budget() {
        let mut cache = ByteLru::new(8);
        cache.put("big".to_string(), bytes(9), 1);
        assert!(cache.is_empty());
        assert_eq!(cache.total_bytes(), 0);
        cache.put("fits".to_string(), bytes(8), 2);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn remove_and_clear_forget_the_bytes() {
        let mut cache = ByteLru::new(10);
        cache.put("a".to_string(), bytes(4), 1);
        cache.put("b".to_string(), bytes(3), 2);
        assert!(cache.remove("a"));
        assert!(!cache.remove("a"));
        assert_eq!(cache.total_bytes(), 3);
        cache.clear();
        assert!(cache.is_empty());
        assert_eq!(cache.total_bytes(), 0);
        assert_eq!(cache.capacity(), 10);
    }
}
