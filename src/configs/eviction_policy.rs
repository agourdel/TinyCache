use std::fmt::Display;

#[derive(Clone, Copy, Debug)]
pub enum EvictionPolicy {
    /// Least Recently Used - évince l'élément accédé le moins récemment
    LRU,
    
    /// Least Frequently Used - évince l'élément le moins utilisé
    LFU,
    
    /// First In First Out - évince le plus ancien
    FIFO,
    
    /// Time To Live - évince les éléments expirés
    TTL,
    
    /// LRU + TTL combinés
    LRUWithTTL,

}

impl EvictionPolicy {
    pub fn all_policies() -> Vec<EvictionPolicy> {
        vec![
            EvictionPolicy::LRU,
            EvictionPolicy::LFU,
            EvictionPolicy::FIFO,
            EvictionPolicy::TTL,
            EvictionPolicy::LRUWithTTL,
        ]
    }
}

impl Display for EvictionPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            EvictionPolicy::LRU => "LRU",
            EvictionPolicy::LFU => "LFU",
            EvictionPolicy::FIFO => "FIFO",
            EvictionPolicy::TTL => "TTL",
            EvictionPolicy::LRUWithTTL => "LRUWithTTL",
        };
        write!(f, "{}", s)
    }
}

/// Effort to evict items when eviction is triggered
#[derive(Clone, Copy, Debug)]
pub enum EvictionEffort {
    One,    // Evict a single item
    Tenth, // Evict approximately 10% of items 
    Quarter, // Evict approximately 25% of items
    Third, // Evict approximately 33% of items
    Half, // Evict approximately 50% of items
    All, // Evict all items
}


pub struct EvictionConfig {
    pub policy: EvictionPolicy,
    pub effort: EvictionEffort,
    pub ttl_seconds: usize, // Used only for TTL-based policies. Indicates the time-to-live in seconds
}

impl Default for EvictionConfig {
    fn default() -> Self {
        EvictionConfig {
            policy: EvictionPolicy::LRU,
            effort: EvictionEffort::Quarter,
            ttl_seconds: 0,
        }
    }
}

impl EvictionConfig {
    pub fn new(policy:EvictionPolicy, effort: EvictionEffort, ttl_seconds:usize) -> EvictionConfig {
        EvictionConfig { policy, effort, ttl_seconds }
    }
}


#[derive(Clone)]
pub struct EvictionMetadata {
    pub last_accessed: u64, // Timestamp of the last access
    pub access_count: u64,  // Number of times the item has been accessed
    pub insertion_time: u64, // Timestamp of when the item was inserted
}