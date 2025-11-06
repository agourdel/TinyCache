use tinycache::TinyCache;


#[test]
fn e2e_naive_cache() {
    // This test lives outside the crate (in tests/) and therefore exercises the
    // public API exactly like an external consumer.
    #[derive(Clone)]
    struct NaiveItem {
        key1: String,
        key2: u64,
        value: u64,
    }

    let config = tinycache::ConfigCache::default();
    let mut indexes_builder = tinycache::IndexesBuilder::new();
    indexes_builder.set_main_index(|item: &NaiveItem| item.key1.clone());
    indexes_builder.add_secondary_index("second".to_string(), |item: &NaiveItem| item.key2.to_string());

    let mut cache = TinyCache::new_naive_cache(config, indexes_builder);



    
    let item1 = NaiveItem {
        key1: "item1".to_string(),
        key2: 42,
        value: 100,
    };
    let item2 = NaiveItem {
        key1: "item2".to_string(),
        key2: 43,
        value: 200,
    };

    cache.insert(&item1);
    cache.insert(&item2);

    let fetched_item1 = cache.get(&"item1".to_string()).unwrap();
    assert_eq!(fetched_item1.value, 100);

    let fetched_item2 = cache.get(&"item2".to_string()).unwrap();
    assert_eq!(fetched_item2.value, 200);

    let fetched_by_secondary = cache.get_from(&"second".to_string(), &"43".to_string()).unwrap();
    assert_eq!(fetched_by_secondary.value, 200);

    let it = cache.consume(&"item1".to_string());
    assert_eq!(it.is_some(), true);
    assert!(cache.get(&"item1".to_string()).is_none());
}
