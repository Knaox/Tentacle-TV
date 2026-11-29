//! Une table qui garde l'ORDRE D'INSERTION, comme `Map` et `Set` de
//! JavaScript : remplacer une valeur garde sa place, retirer puis remettre une
//! clé la pose au bout. La tenue à jour rend ses gestes dans cet ordre.

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Ordered<V> {
    slots: Vec<Option<(String, V)>>,
    index: HashMap<String, usize>,
}

impl<V> Default for Ordered<V> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            index: HashMap::new(),
        }
    }
}

impl<V> Ordered<V> {
    pub fn get(&self, key: &str) -> Option<&V> {
        let slot = *self.index.get(key)?;
        self.slots[slot].as_ref().map(|(_, value)| value)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut V> {
        let slot = *self.index.get(key)?;
        self.slots[slot].as_mut().map(|(_, value)| value)
    }

    pub fn contains(&self, key: &str) -> bool {
        self.index.contains_key(key)
    }

    pub fn set(&mut self, key: &str, value: V) {
        match self.index.get(key) {
            Some(slot) => self.slots[*slot] = Some((key.to_owned(), value)),
            None => {
                self.index.insert(key.to_owned(), self.slots.len());
                self.slots.push(Some((key.to_owned(), value)));
            }
        }
    }

    pub fn delete(&mut self, key: &str) -> Option<V> {
        let slot = self.index.remove(key)?;
        self.slots[slot].take().map(|(_, value)| value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.slots.iter().flatten().map(|(key, value)| (key.as_str(), value))
    }

    pub fn keys(&self) -> Vec<String> {
        self.iter().map(|(key, _)| key.to_owned()).collect()
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, value)| value)
    }
}
