
pub type KeyFn<Item> = fn(&Item) -> String;

pub struct IndexDefinition<Item: Clone + 'static> {
    pub name: String,
    pub key_fn: KeyFn<Item>,
    // get_cmp_fn: Box<dyn Fn(&String, &String) -> bool>, later for range indexes
}


