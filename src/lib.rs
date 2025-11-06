//! tinycache — a minimal in-memory cache crate used to bootstrap development.
//!
//! The implementation is intentionally small so you can iterate quickly.

 mod caches;
 mod indexes;
 mod configs;

pub use caches::TinyCache;
pub use configs::{ConfigCache, EvictionPolicy, EvictionEffort, EvictionConfig};
pub use indexes::IndexesBuilder;
