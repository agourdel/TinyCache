use crate::caches::naive_cache::naive_indexes::NaiveIndexes;
use crate::configs::eviction_policy::*;



#[derive(Clone)]
pub struct SlotEntry<Item: Clone + 'static> {
    pub data: Item,
    pub metadata: EvictionMetadata,
}

impl<Item: Clone + 'static> SlotEntry<Item> {
    pub fn new(data: Item, current_timestamp: u64) -> Self {
        SlotEntry {
            data,
            metadata: EvictionMetadata {
                last_accessed: current_timestamp,
                access_count: 1,
                insertion_time: current_timestamp,
            },
        }
    }
}

#[derive(Clone)]
pub enum Slot<Item: Clone + 'static> {
    Occupied(SlotEntry<Item>),
    Free,
}



// NaiveCacheData holds the actual data of the cache. It's a wrapper allowing to use the ReadWriteLock inside the NaiveCache struct.
pub struct NaiveCacheData<Item: Clone + 'static> {
    pub data : Vec<Slot<Item>>,
    pub nb_items : usize,
    pub first_free_slot : usize,
    pub indexes : NaiveIndexes<Item>,   
}

impl<Item: Clone + 'static> NaiveCacheData<Item> {
    pub fn new(capacity: usize, indexes: NaiveIndexes<Item>) -> Self {
        NaiveCacheData {
            data: vec![Slot::Free; capacity],
            nb_items: 0,
            first_free_slot: 0,
            indexes,
        }
    }


}






