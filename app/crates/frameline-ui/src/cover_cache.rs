// SPDX-License-Identifier: Apache-2.0

//! Lazy, byte-capped LRU thumbnail cache for game cover artwork.
//!
//! Prevents unbounded eager memory growth by evicting least-recently-used
//! entries whenever inserting would exceed `max_bytes`.

use std::collections::{BTreeMap, HashMap};

/// Default memory ceiling for cached cover thumbnails (16 MiB).
pub const DEFAULT_MAX_COVER_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug)]
struct CacheEntry {
    bytes: Vec<u8>,
    last_access: u64,
}

/// Byte-capped LRU cache keyed by opaque cover identifier (e.g., `"steam:1091500"`).
#[derive(Debug)]
pub struct LruCoverCache {
    max_bytes: usize,
    current_bytes: usize,
    next_seq: u64,
    evictions: u64,
    entries: HashMap<String, CacheEntry>,
    lru_order: BTreeMap<u64, String>,
}

impl Default for LruCoverCache {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_COVER_BYTES)
    }
}

impl LruCoverCache {
    /// Creates an empty cache enforcing a strict upper bound of `max_bytes`.
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            current_bytes: 0,
            next_seq: 0,
            evictions: 0,
            entries: HashMap::new(),
            lru_order: BTreeMap::new(),
        }
    }

    /// Maximum allowed total payload bytes.
    pub fn max_bytes(&self) -> usize {
        self.max_bytes
    }

    /// Current total payload bytes held in the cache.
    pub fn current_bytes(&self) -> usize {
        self.current_bytes
    }

    /// Number of entries currently stored.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no covers are cached.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Cumulative number of entries evicted to stay within `max_bytes`.
    pub fn evictions(&self) -> u64 {
        self.evictions
    }

    /// Returns whether `key` is currently cached without updating recency.
    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// Reads cached bytes without updating LRU recency.
    pub fn peek(&self, key: &str) -> Option<&[u8]> {
        self.entries.get(key).map(|entry| entry.bytes.as_slice())
    }

    /// Reads cached bytes and marks `key` as most recently used.
    pub fn get(&mut self, key: &str) -> Option<&[u8]> {
        let new_seq = self.bump_seq();
        let entry = self.entries.get_mut(key)?;
        let old_seq = entry.last_access;
        entry.last_access = new_seq;
        self.lru_order.remove(&old_seq);
        self.lru_order.insert(new_seq, key.to_owned());
        Some(entry.bytes.as_slice())
    }

    /// Inserts or replaces a cover payload, evicting least-recently-used entries
    /// until `current_bytes <= max_bytes`.
    ///
    /// Returns `false` (and drops any previous entry for `key`) if the single
    /// item exceeds `max_bytes`.
    pub fn insert(&mut self, key: String, bytes: Vec<u8>) -> bool {
        let incoming_len = bytes.len();

        // Remove any prior copy of `key` first so replacement accounts accurately.
        self.remove(&key);

        if self.max_bytes == 0 || incoming_len > self.max_bytes {
            return false;
        }

        while self.current_bytes.saturating_add(incoming_len) > self.max_bytes {
            if !self.evict_oldest() {
                break;
            }
        }

        let seq = self.bump_seq();
        self.current_bytes = self.current_bytes.saturating_add(incoming_len);
        self.lru_order.insert(seq, key.clone());
        self.entries.insert(
            key,
            CacheEntry {
                bytes,
                last_access: seq,
            },
        );
        true
    }

    /// Removes a specific entry, returning its bytes if present.
    pub fn remove(&mut self, key: &str) -> Option<Vec<u8>> {
        let removed = self.entries.remove(key)?;
        self.lru_order.remove(&removed.last_access);
        self.current_bytes = self.current_bytes.saturating_sub(removed.bytes.len());
        Some(removed.bytes)
    }

    /// Releases all cached cover bytes immediately.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.lru_order.clear();
        self.current_bytes = 0;
    }

    fn evict_oldest(&mut self) -> bool {
        let Some((_, oldest_key)) = self.lru_order.pop_first() else {
            return false;
        };
        if let Some(removed) = self.entries.remove(&oldest_key) {
            self.current_bytes = self.current_bytes.saturating_sub(removed.bytes.len());
            self.evictions = self.evictions.saturating_add(1);
            true
        } else {
            false
        }
    }

    fn bump_seq(&mut self) -> u64 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        seq
    }
}
