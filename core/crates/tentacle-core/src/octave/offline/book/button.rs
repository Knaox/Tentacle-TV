//! « GARDER » d'un album, d'une playlist ou des titres likés : où en est la collection ouverte à l'écran. La page donne UNE fois
//! les clés de ses titres (`octave.kept › follow`), puis n'apprend que ce qui change pour elle (`octave.keptButton`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::KeptBook;
use crate::octave::offline::kept::{KeptByKey, KeptMusicTrack, collection_summary, own_copies};
use crate::octave::offline::rules::MusicOfflineSurface;

/// La collection qu'une page montre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptFollow {
    /// Sa clé : « album:… », « playlist:… ».
    pub key: String,
    /// Les clés de ses titres, dans l'ordre montré.
    pub keys: Vec<String>,
    /// Ceux qu'on sait illisibles : jamais proposés, jamais comptés manquants.
    #[serde(default)]
    pub silent: Vec<String>,
}

/// Le bouton, prêt.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptButton {
    /// « none », « progress », « complete » ou « failed ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub phase: crate::wire::FixedStr,
    pub done: i64,
    pub total: i64,
    /// De 0 à 1.
    pub fraction: f64,
    /// Au moins un titre peut être gardé.
    pub keepable: bool,
    /// Ceux qui peuvent l'être et ne sont pas là (retirés un à un, ou arrivés depuis).
    pub missing: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptButtonNews {
    pub key: String,
    pub button: KeptButton,
}

pub(super) struct Followed {
    page: KeptFollow,
    /// La même page peut être ouverte deux fois dans la pile.
    readers: usize,
    told: KeptButton,
}

/// D'après sa seule clé, ce titre peut-il être gardé (`can_keep_track`) ? Bibliothèque, ou l'extension qui en donne le droit. PUR.
pub fn can_keep_key(key: &str, surface: &MusicOfflineSurface) -> bool {
    if key.starts_with("jf:") {
        return surface.library;
    }
    let plugin = key.strip_prefix("ext:").and_then(|rest| rest.split(':').next());
    plugin.is_some() && plugin == surface.external_from.as_deref()
}

impl KeptBook {
    fn by_key(&self) -> KeptByKey<'_> {
        self.index
            .iter()
            .map(|(key, at)| (key.as_str(), &self.tracks[*at]))
            .collect()
    }

    fn button(&self, page: &KeptFollow) -> KeptButton {
        let index = self.by_key();
        let whole = self.collections.iter().any(|one| one.key == page.key);
        let summary = collection_summary(&page.keys, &index, whole);
        let can = |key: &&String| !page.silent.contains(key) && can_keep_key(key, &self.surface);
        KeptButton {
            phase: summary.phase,
            done: summary.done as i64,
            total: summary.total as i64,
            fraction: summary.fraction.as_f64().unwrap_or(0.0),
            keepable: page.keys.iter().any(|key| can(&key)),
            missing: page
                .keys
                .iter()
                .filter(|key| can(key) && !index.contains_key(key.as_str()))
                .count() as i64,
        }
    }

    pub fn follow(&mut self, page: KeptFollow) -> KeptButton {
        let button = self.button(&page);
        match self.followed.iter_mut().find(|known| known.page.key == page.key) {
            Some(known) => {
                known.readers += 1;
                known.page = page;
                known.told = button.clone();
            }
            None => self.followed.push(Followed {
                page,
                readers: 1,
                told: button.clone(),
            }),
        }
        button
    }

    pub fn unfollow(&mut self, key: &str) {
        for known in &mut self.followed {
            if known.page.key == key {
                known.readers = known.readers.saturating_sub(1);
            }
        }
        self.followed.retain(|known| known.readers > 0);
    }

    /// Les boutons qui changent.
    pub(super) fn move_buttons(&mut self) -> Vec<KeptButtonNews> {
        let now: Vec<KeptButton> = self.followed.iter().map(|known| self.button(&known.page)).collect();
        let mut news = Vec::new();
        for (known, button) in self.followed.iter_mut().zip(now) {
            if known.told != button {
                known.told = button.clone();
                news.push(KeptButtonNews {
                    key: known.page.key.clone(),
                    button,
                });
            }
        }
        news
    }

    /// Ce que retirer cette collection emporte : les copies de ses titres que rien d'autre ne retient.
    pub fn own_files(&self, key: &str) -> Vec<i64> {
        let page = self.followed.iter().find(|known| known.page.key == key);
        let shown = page.map(|known| known.page.keys.clone());
        let held = self.collections.iter().find(|one| one.key == key);
        let keys = shown
            .or_else(|| held.map(|one| one.track_keys.clone()))
            .unwrap_or_default();
        let own: Vec<&KeptMusicTrack> = own_copies(&keys, &self.by_key(), &self.collections, key);
        own.iter().map(|copy| copy.file_id).collect()
    }
}
