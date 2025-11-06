
use crate::indexes::definitions::{IndexDefinition, KeyFn};

pub struct IndexesBuilder<Item: Clone + 'static> {
    main: Option<IndexDefinition<Item>>,
    secondaries: Vec<IndexDefinition<Item>>,
}

impl<Item: Clone + 'static> IndexesBuilder<Item> {
    pub fn new() -> Self {
        IndexesBuilder {
            main: None,
            secondaries: Vec::new(),
        }
    }

    pub fn set_main_index(&mut self, key_fn: KeyFn<Item>) {
        let main = IndexDefinition {
            name: "main".to_string(),
            key_fn,
        };      
        self.main = Some(main);
    }

    pub fn add_secondary_index(&mut self, name: String, key_fn:KeyFn<Item>) {
        let secondary = IndexDefinition {
            name,
            key_fn,
        };
        self.secondaries.push(secondary);
    }

    pub fn get_main_index(&self) -> Option<&IndexDefinition<Item>> {
        self.main.as_ref()
    }

    pub fn get_secondary_indexes(&self) -> &Vec<IndexDefinition<Item>> {
        &self.secondaries 
    }

}