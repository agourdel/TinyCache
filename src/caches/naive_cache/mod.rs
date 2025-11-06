
mod naive_cache_data;
mod naive_indexes;
mod naive_evictions;


use std::time::{SystemTime, UNIX_EPOCH};
use std::sync::RwLock;

use crate::configs::config_cache::{get_start_allocation_capacity, ConfigCache, get_next_allocation_capacity, is_resize_needed};

use crate::configs::eviction_policy::{EvictionEffort, EvictionPolicy};
use crate::indexes::IndexesBuilder;
use crate::caches::tiny_cache::TinyCacheTrait;
use naive_evictions::{get_candidates_evict_lru, get_candidates_evict_lfu, get_candidates_evict_fifo, get_candidates_evict_ttl, get_candidates_evict_lru_with_ttl};

use naive_indexes::{indexes_from_builder};
use naive_cache_data::{NaiveCacheData, Slot, SlotEntry};


type Position = usize;

pub struct NaiveCache<Item: Clone + 'static> {
    config: ConfigCache,
    data: RwLock<NaiveCacheData<Item>>,
}


impl<Item: Clone + 'static>  NaiveCache<Item> {
    
    pub fn new(config:ConfigCache, indexes_builder:IndexesBuilder<Item>) -> Self {

        let mut actual_nb_item_max = config.nb_item_max;
        if !config.is_fixed_size {
            actual_nb_item_max = get_start_allocation_capacity(config.nb_item_max);
        }

        NaiveCache {
            config: config,
            data: RwLock::new(NaiveCacheData::new(actual_nb_item_max, indexes_from_builder(&indexes_builder))),
        }
    }

    fn _safe_insert(&self, data:&mut NaiveCacheData<Item>, item: &Item) {
        let new_entry_pos = self._unsafe_insert(data, item);
        self._add_new_entry_to_indexes(data, new_entry_pos, item);
        self._process_next_free_slot(data);
    }

    fn _add_new_entry_to_indexes(&self, data: &mut NaiveCacheData<Item>, position: Position, item: &Item) {
        data.indexes.add(item, position);
    }

    fn _unsafe_insert(&self, data: &mut NaiveCacheData<Item>, item: &Item) -> Position  {
        let copy_item = (*item).clone();
        let pos = data.first_free_slot;
        let current_timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        data.data[pos] = Slot::Occupied(SlotEntry::new(copy_item, current_timestamp));
        data.nb_items += 1;
        pos
    }

    fn _process_next_free_slot(&self, data: &mut NaiveCacheData<Item>) {
        
        let a: &NaiveCacheData<Item> = data;
        let free_slot_pos = self._find_next_free_slot(a);
        
        self._set_free_slot(data, free_slot_pos);
    }
   
    // Find the next free slot starting from the current self.first_free_slot
    fn _find_next_free_slot(&self, data: &NaiveCacheData<Item>) -> Position {
        for pos in data.first_free_slot..data.data.len() {
            if let Slot::Free = data.data[pos] {
                return pos
            }
        }
        return data.data.len();
    }

    fn _set_free_slot(&self, data: &mut NaiveCacheData<Item>, pos: Position) {
        data.first_free_slot = pos;
    }
    
    fn _eviction_if_needed(&self, data: &mut NaiveCacheData<Item>) {
        
        let should_evict = self._is_eviction_needed(data);

        if should_evict {
            self._eviction(data);
        }
    }

    fn _is_eviction_needed(&self, data: &NaiveCacheData<Item>) -> bool {
        match self.config.eviction_config.policy {
            _ => {
                data.nb_items >= self.config.nb_item_max
            }
        }
    }

    fn _nb_items_to_evict(&self, nb_item: usize) -> usize {
      
       match self.config.eviction_config.effort {
            
            EvictionEffort::One => {
                return 1
            },
            EvictionEffort::Tenth => {
                return nb_item / 10
            },
            EvictionEffort::Quarter => {
                return nb_item  / 4
            },
            EvictionEffort::Third => {
                return nb_item / 3
            },
            EvictionEffort::Half => {
                return nb_item / 2
            },
            EvictionEffort::All => {
                return nb_item
            }
         
        }
    }

    fn _eviction(&self, data: &mut NaiveCacheData<Item>) {

        let nb_items_to_evict = self._nb_items_to_evict(data.nb_items);

        let candidate_positions : Vec<Position> = match self.config.eviction_config.policy {
            
            EvictionPolicy::LRU => {
                get_candidates_evict_lru(data, nb_items_to_evict)
            },
            EvictionPolicy::LFU => {
                get_candidates_evict_lfu(data, nb_items_to_evict)
            },
            EvictionPolicy::FIFO => {
                get_candidates_evict_fifo(data, nb_items_to_evict)
            },
            EvictionPolicy::TTL => {
                get_candidates_evict_ttl(data, nb_items_to_evict, self.config.eviction_config.ttl_seconds)
            },
            EvictionPolicy::LRUWithTTL => {
                get_candidates_evict_lru_with_ttl(data, nb_items_to_evict, self.config.eviction_config.ttl_seconds)
            },
           
        };

        for pos in candidate_positions {
            self._evict_item(data, pos);
        }
        
    }

    fn _evict_item(&self, data: &mut NaiveCacheData<Item>, position: Position) {
        if let Slot::Occupied(ref slot_entry) = data.data[position] {
            let item = &slot_entry.data;
            data.indexes.remove(item);
        }
        data.data[position] = Slot::Free;
        data.nb_items -= 1;
        if position < data.first_free_slot {
            data.first_free_slot = position;
        }
    }


   
    fn _resize_if_needed(&self, data: &mut NaiveCacheData<Item>) {
        if !self.config.is_fixed_size {
            let current_capacity = data.data.len();
            if is_resize_needed(current_capacity, data.nb_items) {
                let new_capacity = get_next_allocation_capacity(current_capacity, self.config.nb_item_max);
                data.data.resize(new_capacity, Slot::Free);
            }
        }
    }
}

impl<Item: Clone + 'static> TinyCacheTrait<Item> for NaiveCache<Item> {

    
    // Processing of insertion with locking
    // This is a naïve approach so, first we add the item, 
    // then we check if resize is needed, (if max capacity is not reached yet)
    // then we check if eviction is needed (if max capacity is reached)
    fn insert(&mut self, item: &Item) {
       
        let mut data = self.data.write().unwrap();
        self._safe_insert(&mut data, item);
        self._eviction_if_needed(&mut data);
        self._resize_if_needed(&mut data); // Resize the cache vector if needed
        
         
    }

    fn consume(&mut self, key: &str) -> Option<Item> {
        let mut data = self.data.write().unwrap();
        if let Some(position) = data.indexes.from_main(key) {
            if let Slot::Occupied(ref slot_entry) = data.data[position] {
                let item = slot_entry.data.clone();
                self._evict_item(&mut data, position);
                return Some(item);
            }
        }
        None
    }

    fn get(&self, key: &str) -> Option<Item> {
        let mut data =  self.data.write().unwrap();
        if let Some(position) = data.indexes.from_main(key) {
            if let Slot::Occupied(ref mut slot_entry) =  data.data[position] {
                let item = slot_entry.data.clone();
                slot_entry.metadata.last_accessed = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                slot_entry.metadata.access_count += 1;
                
                return Some(item);
            }
        }
        None
    }

    fn consume_from(&mut self, index_name: &str, key: &str) -> Option<Item> {
        let mut data = self.data.write().unwrap();
        if let Some(position) = data.indexes.from_secondary(index_name, key) {
            if let Slot::Occupied(ref slot_entry) = data.data[position] {
                let item = slot_entry.data.clone();
                self._evict_item(&mut data, position);
                return Some(item);
            }
        }
        None
    }

    fn get_from(&self, index_name: &str, key: &str) -> Option<Item> {
        let mut data =  self.data.write().unwrap();
        if let Some(position) = data.indexes.from_secondary(index_name, key) {
            if let Slot::Occupied(ref mut slot_entry) =  data.data[position] {
                let item = slot_entry.data.clone();
                slot_entry.metadata.last_accessed = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                slot_entry.metadata.access_count += 1;
                
                return Some(item);
            }
        }
        None
    }
}
    



#[cfg(test)]
mod tests {
    use super::*;
    use crate::configs::eviction_policy::EvictionConfig;
    use crate::configs::eviction_policy::{EvictionPolicy, EvictionEffort};
    use crate::indexes::IndexesBuilder;
    

    #[derive(PartialEq, Debug, Clone)]
    struct STest {
        key: String,
        value: i32,
    }

    fn make_config_with(eviction_config: EvictionConfig, nb_item_max: usize, is_fixed: bool) -> ConfigCache {
        ConfigCache {
            nb_item_max,
            is_fixed_size: is_fixed,
            eviction_config,
        }
    }

    #[test]
    fn test_insert_get_consume_main_index() {
        let eviction_config = EvictionConfig::default();
        let config = make_config_with(eviction_config, 100, false);

        let mut indexes_builder = IndexesBuilder::<STest>::new();
        indexes_builder.set_main_index(|item: &STest| item.key.clone());

        let mut cache = NaiveCache::<STest>::new(config, indexes_builder);

        let item = STest { key: "k1".to_string(), value: 10 };
        cache.insert(&item);

        let got = cache.get("k1");
        assert!(got.is_some());
        assert_eq!(got.unwrap(), item);

        // consume should remove the item from the cache
        let consumed = cache.consume("k1");
        assert_eq!(consumed.unwrap(), item);
        assert_eq!(cache.get("k1"), None);
    }

    #[test]
    fn test_secondary_index_get_from_and_consume_from() {
        let eviction_config = EvictionConfig::default();
        let config = make_config_with(eviction_config, 100, false);

        let mut indexes_builder = IndexesBuilder::<STest>::new();
        indexes_builder.set_main_index(|item: &STest| item.key.clone());
        // add a secondary index on the numeric value (as string)
        indexes_builder.add_secondary_index("value".to_string(), |item: &STest| item.value.to_string());

        let mut cache = NaiveCache::<STest>::new(config, indexes_builder);

        let item = STest { key: "k2".to_string(), value: 42 };
        cache.insert(&item);

        // get_from should retrieve by the secondary index
        let got = cache.get_from("value", "42");
        assert!(got.is_some());
        assert_eq!(got.unwrap(), item);

        // consume_from should remove the item
        let consumed = cache.consume_from("value", "42");
        assert_eq!(consumed.unwrap(), item);
        assert_eq!(cache.get_from("value", "42"), None);
    }

    #[test]
    fn test_eviction_fifo_policy_removes_oldest() {
        // Configure FIFO eviction with effort One so we deterministically evict the oldest inserted item
        let eviction_config = EvictionConfig { policy: EvictionPolicy::FIFO, effort: EvictionEffort::One, ttl_seconds: 0 };
        let config = make_config_with(eviction_config, 4, true);

        let mut indexes_builder = IndexesBuilder::<STest>::new();
        indexes_builder.set_main_index(|item: &STest| item.key.clone());

        let mut cache = NaiveCache::<STest>::new(config, indexes_builder);

        let item1 = STest { key: "a".to_string(), value: 1 };
        let item2 = STest { key: "b".to_string(), value: 2 };
        let item3 = STest { key: "c".to_string(), value: 3 };
        let item4 = STest { key: "d".to_string(), value: 4 };


        cache.insert(&item1);
        // inserting the second item should trigger eviction (max 2 item)
        cache.insert(&item2);
        cache.insert(&item3);
        cache.insert(&item4);

        // exactly one of the two items must remain (the eviction should have removed one)
        let a_present = cache.get("a");
        let b_present = cache.get("b");
        let c_present = cache.get("c");
        let d_present = cache.get("d");

        assert!(a_present.is_none() && b_present.is_some() && c_present.is_some() && d_present.is_some());

    }

    #[test]
    fn test_eviction_lru_policy_removes_least_frequently_used() {
        let eviction_config = EvictionConfig { policy: EvictionPolicy::LFU, effort: EvictionEffort::Half, ttl_seconds: 0 };
        let config = make_config_with(eviction_config, 4, true);

        let mut indexes_builder = IndexesBuilder::<STest>::new();
        indexes_builder.set_main_index(|item: &STest| item.key.clone());

        let mut cache = NaiveCache::<STest>::new(config, indexes_builder);

        let item1 = STest { key: "a".to_string(), value: 1 };
        let item2 = STest { key: "b".to_string(), value: 2 };
        let item3 = STest { key: "c".to_string(), value: 3 };
        let item4 = STest { key: "d".to_string(), value: 4 };

        cache.insert(&item1);
        cache.insert(&item2);
        cache.insert(&item3);
      

        cache.get("a");
        cache.get("a"); // Access item1 to make it recently used
        cache.get("c");
        
        cache.insert(&item4); // This should trigger eviction of least recently used items

        assert_eq!(cache.get("a").is_some(), true, "Testing item a"); // item1 should remain
        assert_eq!(cache.get("c").is_some(), true, "Testing item c"); // item3 should remain
        assert_eq!(cache.get("b").is_none(), true, "Testing item b"); // item2 should be evicted
        assert_eq!(cache.get("d").is_none(), true, "Testing item d"); // item4 should be evicted


    }


}