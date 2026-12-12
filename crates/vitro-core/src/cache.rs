use lru::LruCache;
use std::hash::Hash;
use std::num::NonZeroUsize;

struct SizedEntry<V> {
    value: V,
    bytes: usize,
}

/// Strictly byte-bounded LRU cache for thumbnails, decoded bitmaps, and preview textures.
/// Guarantees resident memory never exceeds `max_bytes` and supports instant eviction
/// on tab switches or macOS `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE` notifications.
pub struct ByteLruCache<K: Hash + Eq, V> {
    inner: LruCache<K, SizedEntry<V>>,
    current_bytes: usize,
    max_bytes: usize,
}

impl<K: Hash + Eq, V> ByteLruCache<K, V> {
    pub fn new(max_bytes: usize, max_items: usize) -> Self {
        let cap = NonZeroUsize::new(max_items.max(1)).expect("non-zero capacity");
        Self {
            inner: LruCache::new(cap),
            current_bytes: 0,
            max_bytes,
        }
    }

    pub fn current_bytes(&self) -> usize {
        self.current_bytes
    }

    pub fn max_bytes(&self) -> usize {
        self.max_bytes
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.inner.get(key).map(|entry| &entry.value)
    }

    pub fn contains(&self, key: &K) -> bool {
        self.inner.contains(key)
    }

    /// Insert a value with its exact resident byte footprint, evicting LRU items
    /// until `current_bytes <= max_bytes`. Items larger than `max_bytes` are rejected.
    pub fn insert(&mut self, key: K, value: V, bytes: usize) -> bool {
        if bytes > self.max_bytes {
            return false;
        }
        if let Some(old) = self.inner.pop(&key) {
            self.current_bytes = self.current_bytes.saturating_sub(old.bytes);
        }
        self.evict_to_bytes(self.max_bytes.saturating_sub(bytes));
        if let Some((_, evicted)) = self.inner.push(key, SizedEntry { value, bytes }) {
            self.current_bytes = self.current_bytes.saturating_sub(evicted.bytes);
        }
        self.current_bytes = self.current_bytes.saturating_add(bytes);
        true
    }

    /// Remove a specific key and reclaim its tracked byte count.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.inner.pop(key).map(|entry| {
            self.current_bytes = self.current_bytes.saturating_sub(entry.bytes);
            entry.value
        })
    }

    /// Evict least-recently-used items until resident footprint is at or below `target_bytes`.
    /// Called on macOS `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE` warnings.
    pub fn evict_to_bytes(&mut self, target_bytes: usize) -> usize {
        let mut evicted_count = 0;
        while self.current_bytes > target_bytes {
            let Some((_, entry)) = self.inner.pop_lru() else {
                self.current_bytes = 0;
                break;
            };
            self.current_bytes = self.current_bytes.saturating_sub(entry.bytes);
            evicted_count += 1;
        }
        evicted_count
    }

    /// Drop all entries immediately (critical memory pressure or tab reset).
    pub fn clear(&mut self) {
        self.inner.clear();
        self.current_bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_hard_byte_cap_and_lru_order() {
        let mut cache = ByteLruCache::new(100, 16);
        assert!(cache.insert("a", vec![0u8; 40], 40));
        assert!(cache.insert("b", vec![0u8; 40], 40));
        assert_eq!(cache.current_bytes(), 80);

        // Touch "a" so "b" becomes least-recently-used.
        assert!(cache.get(&"a").is_some());

        // Inserting "c" (40 bytes) must evict "b", keeping "a" and "c".
        assert!(cache.insert("c", vec![0u8; 40], 40));
        assert_eq!(cache.current_bytes(), 80);
        assert!(cache.contains(&"a"));
        assert!(!cache.contains(&"b"));
        assert!(cache.contains(&"c"));
    }

    #[test]
    fn rejects_item_larger_than_budget_and_evicts_on_pressure() {
        let mut cache = ByteLruCache::new(64, 8);
        assert!(!cache.insert("huge", vec![0u8; 128], 128));
        assert!(cache.is_empty());

        cache.insert("x", vec![1u8; 30], 30);
        cache.insert("y", vec![2u8; 30], 30);
        let evicted = cache.evict_to_bytes(32);
        assert_eq!(evicted, 1);
        assert!(cache.current_bytes() <= 32);
        assert!(cache.contains(&"y"));
    }
}
