use crate::{
    caches::naive_cache::NaiveCache, 
    configs::ConfigCache, 
    indexes::IndexesBuilder
};

pub trait TinyCacheTrait<Item: Clone + 'static > {

    fn insert(&mut self, item: &Item);

    fn consume(&mut self, key: &str) -> Option<Item>;
    fn get(&self, key: &str) -> Option<Item>;

    fn consume_from(&mut self, index_name: &str, key: &str) -> Option<Item>;
    fn get_from(&self, index_name: &str, key: &str) -> Option<Item>;
}


pub struct TinyCache<Item: Clone + 'static> {
    inner: Box<dyn TinyCacheTrait<Item>>,
}

impl<Item: Clone + 'static> TinyCache<Item> {
   

    pub fn new_naive_cache(config:ConfigCache, indexes_builder:IndexesBuilder<Item>) ->  TinyCache<Item> {
        TinyCache {
            inner: Box::new(NaiveCache::new(config, indexes_builder))
        }
    }

    pub fn insert(&mut self, item: &Item) {
        self.inner.insert(item);
    }
    pub fn consume(&mut self, key: &str) -> Option<Item> {
        self.inner.consume(key)
    }
    pub fn get(&self, key: &str) -> Option<Item> {
        self.inner.get(key)
    }
    pub fn consume_from(&mut self, index_name: &str, key: &str) -> Option<Item> {
        self.inner.consume_from(index_name, key)
    }
    pub fn get_from(&self, index_name: &str, key: &str) -> Option<Item> {
        self.inner.get_from(index_name, key)
    }
}