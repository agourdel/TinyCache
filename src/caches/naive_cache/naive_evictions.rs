use std::time::{SystemTime, UNIX_EPOCH};

use super::naive_cache_data::{NaiveCacheData, Slot};

type Position = usize;

pub fn get_candidates_evict_lru<Item: Clone + 'static>(data: &NaiveCacheData<Item>, nb_items_to_evict: usize) -> Vec<Position> {
    let mut candidates: Vec<(Position, u64)> = Vec::new();

    for (pos, slot) in data.data.iter().enumerate() {
        if let Slot::Occupied(ref slot_entry) = slot {
            candidates.push((pos, slot_entry.metadata.last_accessed));
        }
    }

    candidates.sort_by_key(|&(_, last_accessed)| last_accessed);

    candidates.iter().take(nb_items_to_evict).map(|&(pos, _)| pos).collect()
}

pub fn get_candidates_evict_lfu<Item: Clone + 'static>(data: &NaiveCacheData<Item>, nb_items_to_evict: usize) -> Vec<Position> {
    let mut candidates: Vec<(Position, u64)> = Vec::new();

    for (pos, slot) in data.data.iter().enumerate() {
        if let Slot::Occupied(ref slot_entry) = slot {
            candidates.push((pos, slot_entry.metadata.access_count));
        }
    }

    candidates.sort_by_key(|&(_, access_count)| access_count);

    candidates.iter().take(nb_items_to_evict).map(|&(pos, _)| pos).collect()
}

pub fn get_candidates_evict_fifo<Item: Clone + 'static>(data: &NaiveCacheData<Item>, nb_items_to_evict: usize) -> Vec<Position> {
    let mut candidates: Vec<(Position, u64)> = Vec::new();

    for (pos, slot) in data.data.iter().enumerate() {
        if let Slot::Occupied(ref slot_entry) = slot {
            candidates.push((pos, slot_entry.metadata.insertion_time));
        }
    }

    candidates.sort_by_key(|&(_, insertion_time)| insertion_time);

    candidates.iter().take(nb_items_to_evict).map(|&(pos, _)| pos).collect()
}

pub fn get_candidates_evict_ttl<Item: Clone + 'static>(data: &NaiveCacheData<Item>, nb_items_to_evict: usize, ttl_limit_s: usize) -> Vec<Position> {
    let current_timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let mut candidates: Vec<Position> = Vec::new();

    for (pos, slot) in data.data.iter().enumerate() {
        if let Slot::Occupied(ref slot_entry) = slot {
            let age = current_timestamp - slot_entry.metadata.insertion_time;
            if age as usize >= ttl_limit_s {
                candidates.push(pos);
            }
        }
    }

    candidates.truncate(nb_items_to_evict);
    candidates
}

pub fn get_candidates_evict_lru_with_ttl<Item: Clone + 'static>(data: &NaiveCacheData<Item>, nb_items_to_evict: usize, ttl_limit_s: usize) -> Vec<Position> {
    let current_timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let mut candidates: Vec<(Position, u64)> = Vec::new();

    for (pos, slot) in data.data.iter().enumerate() {
        if let Slot::Occupied(ref slot_entry) = slot {
            let age = current_timestamp - slot_entry.metadata.insertion_time;
            if age as usize >= ttl_limit_s {
                candidates.push((pos, slot_entry.metadata.last_accessed));
            }
        }
    }

    candidates.sort_by_key(|&(_, last_accessed)| last_accessed);

    candidates.iter().take(nb_items_to_evict).map(|&(pos, _)| pos).collect()
}
