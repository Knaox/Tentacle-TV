//! CE QUE L'APP D'AVANT GARDAIT DES LANGUES (jusqu'à la 1.40.1, sur un téléphone) : dans la table `settings` de la base des
//! titres gardés, une liste par compte. Repris UNE fois dans la copie du moteur (`store`) : un geste fait hors ligne juste
//! avant la mise à jour part quand même au serveur, et un titre gardé se lit dans sa langue même si la première ouverture
//! se fait sans réseau. La base pas encore ouverte : la fois suivante.
//!
//! ⚠️ Ces clés traversent : elles sont celles que les appareils ont déjà. Seule la file se vide, une fois reprise.
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::pick::ItemTrackPref;
use super::queue::{PendingPref, ServerPref, TrackValues};
use super::{TrackLibrary, store};
use crate::context::CoreContext;
use crate::offline::engine::db::{setting_get, setting_set};
use crate::offline::runtime::local::{stored, with_base, writer};

const PENDING: &str = "tentacle_pending_prefs_";
const PREFS: &str = "tentacle_library_prefs_";
const LIBRARIES: &str = "tentacle_libraries_";
const ITEMS: &str = "tentacle_item_tracks_";

fn no_subtitles() -> String {
    "none".to_owned()
}

/// Une ligne de l'app d'avant ; `reset` : la préférence était retirée.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    library_id: String,
    #[serde(default)]
    audio_lang: Option<String>,
    #[serde(default)]
    subtitle_lang: Option<String>,
    #[serde(default = "no_subtitles")]
    subtitle_mode: String,
    #[serde(default)]
    reset: bool,
}

impl Row {
    fn values(self) -> TrackValues {
        TrackValues {
            audio_lang: self.audio_lang.filter(|lang| !lang.is_empty()),
            subtitle_lang: self.subtitle_lang.filter(|lang| !lang.is_empty()),
            subtitle_mode: self.subtitle_mode,
        }
    }
}

/// La reprise est faite pour ce compte, dans cette séance.
#[derive(Default)]
struct Adopted(Option<String>);

/// Une liste de la table `settings`, ses lignes illisibles en moins.
fn list<T: DeserializeOwned>(context: &CoreContext, key: &str) -> Vec<T> {
    let raw = with_base(context, |opened| stored(setting_get(opened.engine.db(), key)));
    let rows: Vec<serde_json::Value> = (raw.ok().flatten())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    rows.into_iter()
        .filter_map(|row| serde_json::from_value(row).ok())
        .collect()
}

/// Reprend ce que l'app d'avant avait laissé pour ce compte. Sans effet la fois suivante.
pub async fn adopt(context: &CoreContext) {
    let Ok(user) = writer(context) else { return };
    if context.read_state(|adopted: &Adopted| adopted.0.as_deref() == Some(user.as_str())) {
        return;
    }
    let of = |name: &str| format!("{name}{user}");
    let pending: Vec<Row> = list(context, &of(PENDING));
    let photo: Vec<Row> = list(context, &of(PREFS));
    let libraries: Vec<TrackLibrary> = list(context, &of(LIBRARIES));
    let items: Vec<ItemTrackPref> = list(context, &of(ITEMS));
    let now = context.now_ms();
    let waited = !pending.is_empty();
    if waited || !photo.is_empty() || !libraries.is_empty() || !items.is_empty() {
        let kept = store::update(context, move |copy| {
            for row in pending {
                // Un geste plus récent, fait dans l'app d'aujourd'hui, l'emporte.
                if copy.pending.iter().any(|known| known.library_id == row.library_id) {
                    continue;
                }
                copy.pending.push(PendingPref {
                    library_id: row.library_id.clone(),
                    wanted: (!row.reset).then(|| row.values()),
                    // L'app d'avant ne datait pas ses gestes, et les envoyait toujours.
                    at: now,
                    base: None,
                });
            }
            // Les photos d'hier ne remplacent rien de ce que le serveur a dit depuis.
            if copy.photo_at.is_none() && copy.photo.is_empty() {
                copy.photo = (photo.into_iter())
                    .map(|row| ServerPref {
                        library_id: row.library_id.clone(),
                        values: row.values(),
                        updated_at: None,
                    })
                    .collect();
            }
            if copy.libraries.is_empty() {
                copy.libraries = libraries;
            }
            if copy.items.is_empty() {
                copy.items = items;
            }
        })
        .await;
        if kept.is_err() {
            return;
        }
    }
    if waited {
        let _ = with_base(context, |opened| {
            stored(setting_set(opened.engine.db(), &of(PENDING), "[]"))
        });
    }
    context.with_state(|adopted: &mut Adopted| adopted.0 = Some(user));
}
