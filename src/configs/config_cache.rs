
use super::eviction_policy::EvictionConfig;



pub struct ConfigCache{
    pub nb_item_max: usize,
    pub is_fixed_size: bool,
    pub eviction_config: EvictionConfig,
}

impl ConfigCache {
    pub fn default() -> Self {
        ConfigCache {
            nb_item_max: 10_000,
            is_fixed_size: true,
            eviction_config: EvictionConfig::default(),
        }
    }

    pub fn new(nb_item_max: usize, is_fixed_size: bool, eviction_config: EvictionConfig) -> Self {
        ConfigCache {
            nb_item_max,
            is_fixed_size,
            eviction_config,
        }
    }
}


// If ConfigCache.is_fixed_size is false, 
// It means we start with a small allocation equals to a quota of the max size
const DYN_ALLOC_START_QUOTA: f64 = 0.0375;
// We consider the cache has to be resized when we reach this ratio of nb_item / Current Capacity.
const DYN_ALLOC_RESIZED_RATIO: f64 = 0.98;
// Each time the cache is "full", we need to grow, we multiply the current capacity by this factor until reaching BaseCache.nb_item_max
const DYN_ALLOC_GROWTH_FACTOR: f64 = 2.0;



pub fn get_start_allocation_capacity(nb_item_max: usize) -> usize {
    (nb_item_max as f64 * DYN_ALLOC_START_QUOTA) as usize
}

pub fn get_next_allocation_capacity(current_capacity: usize, nb_item_max: usize) -> usize {
    let next_capacity = (current_capacity as f64 * DYN_ALLOC_GROWTH_FACTOR) as usize;
    if next_capacity > nb_item_max {
        nb_item_max
    } else {
        next_capacity
    }
}

pub fn is_resize_needed(current_capacity: usize, nb_items: usize) -> bool {
    let ratio = nb_items as f64 / current_capacity as f64;
    ratio >= DYN_ALLOC_RESIZED_RATIO
}




