## tinycache

An intentionally minimalist in-memory cache in Rust built as an intellectual exercise: to explore clear trade-offs by maximizing one dimension at the expense of others. The project aims to implement three distinct cache strategies, each optimized for a different goal:

- NaiveCache: straightforward, simple baseline (currently implemented)
- FastCache: speed-optimized (planned)
- SmallCache: memory-optimized (planned)

This forces rigor: prioritizing performance can increase memory usage; prioritizing compactness can reduce speed. The point is to make these trade-offs explicit and learn from them.

### Current capabilities

- Unique indexes only for now:
	- One main unique index
	- Optional secondary unique indexes
- Naive cache implementation is available; other variants will follow.
- More index types are planned (e.g., range indexes).

---

## Usage

Below is a minimal example showing how to configure the cache with a main index (unique) and a secondary unique index, then create a NaiveCache via the public `TinyCache` facade.

```rust
use tinycache::{TinyCache, ConfigCache, IndexesBuilder};

#[derive(Clone)]
struct NaiveItem {
		// The main unique key used by the cache
		key1: String,
		// A second key we’ll also index uniquely
		key2: u64,
		// Arbitrary payload
		value: u64,
}

fn main() {
		// 1) Cache configuration (default: max 10_000 items, dynamic growth, LRU-based eviction)
		let config = tinycache::ConfigCache::default();

		// 2) Build indexes: one required main unique index, plus optional secondary unique indexes
		let mut indexes_builder = tinycache::IndexesBuilder::new();
		// Main unique index: how to derive the main key from an item
		indexes_builder.set_main_index(|item: &NaiveItem| item.key1.clone());
		// Secondary unique index named "second": how to derive the secondary key
		indexes_builder.add_secondary_index("second".to_string(), |item: &NaiveItem| item.key2.to_string());

		// 3) Create a NaiveCache through the TinyCache facade
		let mut cache = TinyCache::new_naive_cache(config, indexes_builder);

		// 4) Use the cache
		let item1 = NaiveItem { key1: "item1".into(), key2: 42, value: 100 };
		cache.insert(&item1); // insert the item into the cache

		// Lookup by main index
		let fetched = cache.get("item1").unwrap();
		assert_eq!(fetched.value, 100);

		// Lookup by secondary index
		let fetched2 = cache.get_from("second", &"42".to_string()).unwrap();
		assert_eq!(fetched2.value, 100);

		// Consume: retrieve and remove
		let removed = cache.consume("item1");
		assert!(removed.is_some());
}
```

### Public API (TinyCache facade)

- `TinyCache::insert(&Item)` — insert an item (aka “add”)
- `TinyCache::get(&str) -> Option<Item>` — fetch by main index (cloned item)
- `TinyCache::consume(&str) -> Option<Item>` — fetch and remove by main index
- `TinyCache::get_from(&str, &str) -> Option<Item>` — fetch by a secondary index (name, key)
- `TinyCache::consume_from(&str, &str) -> Option<Item>` — fetch and remove by a secondary index

Note: Items must implement `Clone + 'static` because the cache returns owned copies.

---

## Roadmap

- Implement FastCache (speed-focused)
- Implement SmallCache (memory-focused)
- Add non-unique and range indexes
- Expand benchmark coverage and metrics

---

## Benchmarks

There’s a convenience binary benchmark for the naive cache:

- Run: `cargo run --release --bin naive_bench`
- Output CSV: `benchmarks/naive/results.csv`
- Measures per-size memory footprint (process RSS delta) and average/max latencies for insert/get/consume

---

## Why this project exists

This repository is primarily a thinking exercise. By building multiple cache variants with different optimization goals, we make trade-offs concrete and measurable. The aim is to refine systems thinking, not just to ship a one-size-fits-all cache.

---

## Contact

Ideas, feedback, or want to discuss? Reach out:

- X (Twitter): @AlexandreGrdl
- LinkedIn: https://www.linkedin.com/in/alexandre-gourdel-031aa0124/

