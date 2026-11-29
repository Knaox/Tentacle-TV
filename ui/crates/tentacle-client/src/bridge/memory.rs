//! Un rangement EN MÉMOIRE : les tests, et un hôte qui n'a pas (encore) de
//! stockage durable.

use std::cell::RefCell;
use std::collections::HashMap;

use super::KeyValue;

#[derive(Default)]
pub struct MemoryStore {
    values: RefCell<HashMap<String, String>>,
}

impl KeyValue for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<String>, &'static str> {
        Ok(self.values.borrow().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), &'static str> {
        self.values.borrow_mut().insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), &'static str> {
        self.values.borrow_mut().remove(key);
        Ok(())
    }
}
