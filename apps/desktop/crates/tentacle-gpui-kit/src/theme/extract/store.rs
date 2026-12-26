//! Les peaux déjà tirées, en mémoire et sur le disque (`disk_table`) : une image ne se lit qu'une
//! fois, d'un lancement à l'autre. Vingt mille au plus : 360 Ko sur le disque.
use std::path::PathBuf;

use tentacle_client::appearance::picture::{SKIN_BYTES, pack_skin, unpack_skin};

use crate::disk_table::Table;
use crate::theme::Skin;

/// ⚠️ L'en-tête change avec la règle (`picture::skin_of`) : les peaux d'avant sont oubliées, et relues.
static SKINS: Table<SKIN_BYTES> = Table::new(b"MUE3", 20_000);

/// Pose le fichier (une fois, au lancement).
pub(super) fn set_file(path: PathBuf) {
    SKINS.set_file(path);
}

pub(super) fn get(key: u64) -> Option<Skin> {
    SKINS.get(key).map(unpack_skin)
}

/// Les dernières peaux arrivées, la plus récente d'abord.
pub(super) fn latest(count: usize) -> Vec<Skin> {
    SKINS.latest(count).into_iter().map(unpack_skin).collect()
}

/// Retient une peau. Écrit sur le disque : jamais sur le fil de l'interface.
pub(super) fn put(key: u64, skin: Skin) {
    SKINS.put(key, pack_skin(skin));
}
