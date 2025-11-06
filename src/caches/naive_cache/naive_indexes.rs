
use std::collections::HashMap;

use crate::indexes::IndexesBuilder;
use crate::indexes::KeyFn;


struct UniqueIndex<Item: Clone + 'static> {
   
    name: String,
    index: HashMap<String, usize>,
    key_fn: KeyFn<Item>,
}

impl<Item: Clone + 'static> UniqueIndex<Item> {
    fn get_name(&self) -> &str {
        &self.name
    }

    fn add(&mut self, item: &Item, position: usize) {
        let key = (self.key_fn)(item);
        self.index.insert(key, position);
    }

    fn get(&self, key: &str) -> Option<usize> {
        self.index.get(key).cloned()
    }

    fn remove(&mut self, key: &str) -> Option<usize> {
        self.index.remove(key)
    }
}


pub struct NaiveIndexes<Item: Clone + 'static> {
    main: UniqueIndex<Item>,
    secondaries : HashMap<String, UniqueIndex<Item>>,
}

impl<Item: Clone + 'static> NaiveIndexes<Item> {

    pub fn add(&mut self, item: &Item, position: usize) {
        self.main.add(item, position);
        for sec_index in self.secondaries.values_mut() {
            sec_index.add(item, position);
        }
    }

    pub fn remove(&mut self, item: &Item) {
        let main_key = (self.main.key_fn)(item);
        self.main.remove(&main_key);
        for sec_index in self.secondaries.values_mut() {
            let sec_key = (sec_index.key_fn)(item);
            sec_index.remove(&sec_key);
        }
    }

    pub fn from_main(&self, key: &str) -> Option<usize> {
        self.main.get(key)
    }

    pub fn from_secondary(&self, name: &str, key: &str) -> Option<usize> {
        self.secondaries.get(name).and_then(|index| index.get(key))
    }
}

pub fn indexes_from_builder<Item: Clone + 'static> (indexes_builder: &IndexesBuilder<Item>) -> NaiveIndexes<Item> {
        let main_index_def = indexes_builder.get_main_index().expect("Main index must be defined for NaiveCache");
        let main_index = UniqueIndex {
            name: main_index_def.name.clone(),
            index: std::collections::HashMap::new(),
            key_fn: main_index_def.key_fn,
        };

        let mut secondary_indexes = std::collections::HashMap::new();
        for sec_index_def in indexes_builder.get_secondary_indexes() {
            let sec_index = UniqueIndex {
                name: sec_index_def.name.clone(),
                index: std::collections::HashMap::new(),
                key_fn: sec_index_def.key_fn,
            };
            secondary_indexes.insert(sec_index_def.name.clone(), sec_index);
        }

        NaiveIndexes {
            main: main_index,
            secondaries: secondary_indexes,
        }
    }


    #[cfg(test)]
    mod tests {
        use super::*;

        #[derive(Clone)]
        struct TestItem {
            id: String,
            category: String,
        }

        #[test]
        fn test_unique_index() {
            let key_fn: KeyFn<TestItem> = |item| item.id.clone();
            let mut index = UniqueIndex {
                name: "test_index".to_string(),
                index: HashMap::new(),
                key_fn,
            };

            let item = TestItem {
                id: "1".to_string(),
                category: "A".to_string(),
            };

            index.add(&item, 42);
            assert_eq!(index.get("1"), Some(42));
            assert_eq!(index.remove("1"), Some(42));
            assert_eq!(index.get("1"), None);
        }

        #[test]
        fn test_naive_indexes() {
            let mut builder = IndexesBuilder::new();
            builder.set_main_index(|item: &TestItem| item.id.clone());
            builder.add_secondary_index("category".to_string(), |item: &TestItem| item.category.clone());

            let mut indexes = indexes_from_builder(&builder);

            let item = TestItem {
                id: "1".to_string(),
                category: "A".to_string(),
            };

            indexes.add(&item, 42);
            assert_eq!(indexes.from_main("1"), Some(42));
            assert_eq!(indexes.from_secondary("category", "A"), Some(42));

            indexes.remove(&item);
            assert_eq!(indexes.from_main("1"), None);
            assert_eq!(indexes.from_secondary("category", "A"), None);
        }

        #[test]
        fn test_indexes_from_builder() {
            let mut builder = IndexesBuilder::new();
            builder.set_main_index( |item: &TestItem| item.id.clone());
            builder.add_secondary_index("category".to_string(), |item: &TestItem| item.category.clone());

            let mut indexes = indexes_from_builder(&builder);
            
            let item = TestItem {
                id: "1".to_string(),
                category: "A".to_string(),
            };
            let position = 0;
            indexes.add(&item, position);

            assert_eq!(indexes.from_main("1"), Some(0));
            assert_eq!(indexes.from_secondary("category", "A"), Some(0));
            
            indexes.remove(&item);

            assert_eq!(indexes.from_main("1"), None);
            assert_eq!(indexes.from_secondary("category", "A"), None);

        }

    }