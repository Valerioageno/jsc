use jsc_gc::gc_v2::GcResult;
use jsc_gc::trace::Trace;

use crate::indexed_array::IndexedArray;

const NO_ENTY_SENTINEL: u32 = u32::MAX;

pub trait MapKey: Trace + Copy {
    fn hash_key(&self) -> u64;
    fn same_key(&self, other: &Self) -> bool;
}

impl<K: MapKey, V: Trace + Copy> Trace for Entry<K, V> {}

#[derive(Copy, Clone)]
struct Entry<K: MapKey, V: Trace + Copy> {
    /// The hashed key
    key: K,
    /// The entry's value
    value: V,
    /// The index of the next element in the same bucket
    next: u32,
    /// A removed key is just de-referenced from the previous Entry or Bucket
    is_live: bool,
}

/// HashTable used for *JsObjects, JsMap and JsSet inspired by the V8 implementation.
/// Based on the "Deterministic Hash Table" as described by Jason Orendorff at
/// https://wiki.mozilla.org/User:Jorend/Deterministic_hash_tables
///
/// *JsObjects in V8 does not use this data structures. Future optimizations can apply here as well
pub struct OrderedHashTable<K: MapKey, V: Trace + Copy> {
    /// Each bucket is the index of the first node of the linked list of entries
    buckets: IndexedArray<u32>,
    /// Holds all the nodes of all the linked lists
    /// A linked list collects all the entries whom key's hash collide
    entries: IndexedArray<Entry<K, V>>,
    live_count: usize,
}

impl<K: MapKey, V: Trace + Copy> OrderedHashTable<K, V> {
    pub fn new() -> Self {
        Self {
            buckets: IndexedArray::new(),
            entries: IndexedArray::new(),
            live_count: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.live_count
    }

    pub fn bucket_index(&self, key: &K) -> usize {
        key.hash_key() as usize & (self.len() - 1)
    }

    fn find_position(&self, key: &K) -> Option<u32> {
        if self.buckets.is_empty() {
            return None;
        };

        let mut position = self.buckets.get(self.bucket_index(key))?;

        while position != NO_ENTY_SENTINEL {
            let entry = self.entries.get(position as usize)?;

            if entry.is_live && entry.key.same_key(key) {
                return Some(position);
            }

            position = entry.next
        }

        None
    }

    pub fn get(&self, key: &K) -> Option<V> {
        let position = self.find_position(key)?;
        self.entries.get(position as usize).map(|entry| entry.value)
    }

    pub fn insert(&self, gc: &mut Gc, key: &K, value: V) -> GcResult<Option<V>> {}

    pub fn remove(&self, key: &K) -> Option<V> {}
}
