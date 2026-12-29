//! CE QU'UNE LISTE MONTRAIT LA DERNIÈRE FOIS, relu des pages gardées sur l'appareil ; et les pages d'une très longue liste
//! (« Titres likés »), mises bout à bout.

use serde_json::{Value, json};

use super::compose::{Facts, playlist_of};
use crate::context::CoreContext;
use crate::freshness::pages;
use crate::octave::door::{ExtensionCall, feature};
use crate::octave::lists::list_order::parse_list_prefs;
use crate::octave::net::MusicCall;
use crate::octave::rows;

/// Une page de likés (`WHOLE_PAGE`) ; sans tri, celle d'avant (`MUSIC_LIKED_PAGE`).
const LIKED_PAGE: u32 = 500;
const LIKED_PAGE_BEFORE: u32 = 100;

fn liked_call(cursor: Option<String>, limit: u32) -> MusicCall {
    MusicCall::Liked {
        cursor,
        limit: Some(json!(limit)),
    }
}

pub(super) fn liked_page(context: &CoreContext, cursor: Option<String>) -> MusicCall {
    let ordered = feature(context, "octave.listOrder");
    liked_call(cursor, if ordered { LIKED_PAGE } else { LIKED_PAGE_BEFORE })
}

/// Une page de likés à la suite des autres.
pub(super) fn add_page(whole: &mut Value, page: &Value) {
    if let (Some(all), Some(more)) = (whole["items"].as_array_mut(), page["items"].as_array()) {
        all.extend(more.iter().cloned());
    }
    if let (Some(all), Some(more)) = (whole["stats"].as_object_mut(), page["stats"].as_object()) {
        all.extend(more.iter().map(|(id, stats)| (id.clone(), stats.clone())));
    }
    whole["cursor"] = page["cursor"].clone();
}

/// Les likés gardés, page après page.
fn liked_seen(of: &impl Fn(&MusicCall) -> Option<Value>, limit: u32) -> Option<Value> {
    let mut whole = of(&liked_call(None, limit))?;
    while let Some(cursor) = whole["cursor"].as_str().map(str::to_owned) {
        let Some(page) = of(&liked_call(Some(cursor.clone()), limit)) else {
            break;
        };
        add_page(&mut whole, &page);
        if whole["cursor"].as_str() == Some(cursor.as_str()) {
            break;
        }
    }
    Some(whole)
}

/// Ce que cette liste montrait la dernière fois (`freshness::pages`) : à l'ouverture d'Octave, sa page se peint sans attendre.
pub(super) fn last_seen(context: &CoreContext, key: &str) -> Option<Facts> {
    let of = |call: &MusicCall| pages::of_call(context, "musicRows", call);
    let mut source = match playlist_of(key) {
        Some(id) => of(&MusicCall::Playlist { id: id.to_owned() })?,
        // Au lancement, on ne sait pas encore par quelles pages ce serveur les rend.
        None => [LIKED_PAGE, LIKED_PAGE_BEFORE]
            .into_iter()
            .find_map(|limit| liked_seen(&of, limit))?,
    };
    rows::dress_again(context, &mut source);
    let kept = |of_type: &str, call: &ExtensionCall| pages::of_call(context, of_type, call);
    let mut pending = kept("extensionRows", &ExtensionCall::Pending).unwrap_or_default();
    rows::dress_again(context, &mut pending);
    let prefs = pages::of_call(context, "music", &MusicCall::ListPrefs { key: key.to_owned() });
    Some(Facts {
        source,
        pending: pending["items"].as_array().cloned().unwrap_or_default(),
        prefs: prefs.as_ref().and_then(parse_list_prefs),
        ..Facts::default()
    })
}
