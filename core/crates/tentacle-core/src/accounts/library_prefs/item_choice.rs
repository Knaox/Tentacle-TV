//! LA LANGUE CHOISIE À LA MAIN POUR UN TITRE : retenue pour lui seul, elle passe devant celle de sa bibliothèque à la
//! prochaine lecture, sur tous les appareils. La copie de l'appareil d'abord (un titre gardé l'y relit), puis le serveur
//! (`PUT /api/preferences/item`). Portage de `rememberItemTracks` et `pushItemTrackChoice` (l'app mobile d'avant).

use serde_json::json;

use super::pick::ItemTrackPref;
use super::queue::TrackValues;
use super::store::{self, ITEM_PREFS_MAX};
use crate::accounts::prefs::put_server;
use crate::connectivity::offline_now;
use crate::context::CoreContext;
use crate::playback::tracks::{ItemTrackChoice, ItemTrackChoiceMode};

const ITEM_PATH: &str = "/api/preferences/item";

/// ⚠️ Rangé chez le serveur et sur l'appareil.
fn mode_name(mode: ItemTrackChoiceMode) -> &'static str {
    match mode {
        ItemTrackChoiceMode::None => "none",
        ItemTrackChoiceMode::Always => "always",
        ItemTrackChoiceMode::Forced => "forced",
        ItemTrackChoiceMode::Signs => "signs",
    }
}

/// Le choix le plus récent en tête ; les plus anciens s'en vont. PUR.
fn kept_first(items: &mut Vec<ItemTrackPref>, choice: ItemTrackPref) {
    items.retain(|known| known.item_id != choice.item_id);
    items.insert(0, choice);
    items.truncate(ITEM_PREFS_MAX);
}

/// Retient ce choix. Sans serveur Tentacle, ou hors ligne : l'appareil seul le garde. Rien ne se dit d'un échec, la
/// lecture a déjà la bonne piste.
pub async fn remember_item_tracks(context: &CoreContext, item_id: &str, choice: ItemTrackChoice) {
    let values = TrackValues {
        audio_lang: choice.audio_lang,
        subtitle_lang: choice.subtitle_lang,
        subtitle_mode: mode_name(choice.subtitle_mode).to_owned(),
    };
    let body = json!({
        "itemId": item_id,
        "audioLang": values.audio_lang,
        "subtitleLang": values.subtitle_lang,
        "subtitleMode": values.subtitle_mode,
    });
    let pref = ItemTrackPref {
        item_id: item_id.to_owned(),
        values,
    };
    let _ = store::update(context, move |copy| kept_first(&mut copy.items, pref)).await;
    if !offline_now(context) {
        let _ = put_server(context, ITEM_PATH, &body).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pref(item_id: &str, audio: &str) -> ItemTrackPref {
        ItemTrackPref {
            item_id: item_id.to_owned(),
            values: TrackValues {
                audio_lang: Some(audio.to_owned()),
                subtitle_lang: None,
                subtitle_mode: "none".to_owned(),
            },
        }
    }

    #[test]
    fn a_title_keeps_its_last_choice_and_the_oldest_leaves() {
        let mut items: Vec<_> = (0..ITEM_PREFS_MAX).map(|n| pref(&n.to_string(), "fre")).collect();
        kept_first(&mut items, pref("neuf", "eng"));
        assert_eq!((items.len(), items[0].item_id.as_str()), (ITEM_PREFS_MAX, "neuf"));
        kept_first(&mut items, pref("neuf", "jpn"));
        let mine: Vec<_> = items.iter().filter(|item| item.item_id == "neuf").collect();
        assert_eq!(mine.len(), 1);
        assert_eq!(mine[0].values.audio_lang.as_deref(), Some("jpn"));
    }
}
