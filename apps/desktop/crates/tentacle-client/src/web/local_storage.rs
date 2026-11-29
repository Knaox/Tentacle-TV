//! Le stockage de l'app sur le web : `localStorage`.

use crate::bridge::KeyValue;

/// `localStorage` : les MÊMES clés `tentacle_*` que l'ancien web (même origine).
pub struct LocalStorage;

fn local_storage() -> Result<web_sys::Storage, &'static str> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .ok_or("unsupported")
}

impl KeyValue for LocalStorage {
    fn get(&self, key: &str) -> Result<Option<String>, &'static str> {
        local_storage()?.get_item(key).map_err(|_| "failed")
    }

    fn set(&self, key: &str, value: &str) -> Result<(), &'static str> {
        local_storage()?.set_item(key, value).map_err(|_| "failed")
    }

    fn remove(&self, key: &str) -> Result<(), &'static str> {
        local_storage()?.remove_item(key).map_err(|_| "failed")
    }
}
