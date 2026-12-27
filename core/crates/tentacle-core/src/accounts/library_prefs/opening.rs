//! LES PISTES DE L'OUVERTURE d'après les préférences Tentacle du compte (retours du 05/12, demande
//! 3 : « la langue des sous-titres dans les préférences n'est pas prise en compte avec l'app
//! Rust »). Le bureau ouvrait chaque titre sur les pistes par défaut que JELLYFIN calcule d'après
//! SON profil (`DefaultAudioStreamIndex` / `DefaultSubtitleStreamIndex`), jamais sur celles des
//! Réglages de Tentacle. Portage de `useServerTrackPrefs` (web) : le SERVEUR choisit
//! (`POST /api/preferences/resolve` — alias de langues, variantes VFF/VFQ, pistes forcées), dans
//! l'ordre de `track_pref_scope` (le contenu, la saison, la série, les ancêtres ; la série seule
//! quand elle a sa préférence).
//!
//! Sans préférence Tentacle qui s'applique (ni pour le contenu, ni pour un niveau au-dessus), rien
//! ne change : les pistes de Jellyfin restent (son profil). Sans serveur Tentacle, ou s'il ne
//! répond pas : de même. La photo des préférences se reprend au passage (la lecture locale suivante
//! la lit). Un titre GARDÉ ici n'en a pas besoin : c'est son fichier qui se lit, sur la préférence
//! de la copie de l'appareil (`local`) — et sa séance n'attend le moteur que 1,5 s.

use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::queue::photo_of;
use super::{segment, store};
use crate::context::CoreContext;
use crate::jellyfin::JellyfinRequest;
use crate::library::remote::fetch::join_all;
use crate::offline::engine::file_lookup::complete_file_for_item;
use crate::offline::runtime::local::{viewer, with_base};
use crate::playback::tracks::{ScopedItem, series_id_of, track_pref_scope};

/// Les pistes que la préférence choisit (index de Jellyfin). `subtitle_index` : `Some(-1.0)` —
/// aucun sous-titre, voulu ; `None` — la préférence ne dit rien des sous-titres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningTracks {
    #[serde(default)]
    pub audio_index: Option<f64>,
    #[serde(default)]
    pub subtitle_index: Option<f64>,
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

/// Le titre et le libellé composé de Jellyfin, ceux qui disent quelque chose.
fn title_of(stream: &Value) -> Option<String> {
    let joined = [text(stream, "Title"), text(stream, "DisplayTitle")]
        .into_iter()
        .flatten()
        .collect::<Vec<&str>>()
        .join(" ");
    (!joined.is_empty()).then_some(joined)
}

/// Les pistes du titre, dans la forme du corps de `/resolve`.
fn tracks_of(streams: &[Value], kind: &str) -> Vec<Value> {
    streams
        .iter()
        .filter(|stream| text(stream, "Type") == Some(kind))
        .filter_map(|stream| {
            let mut track = json!({ "index": stream.get("Index")?.as_f64()? });
            let fields = [
                ("language", text(stream, "Language").map(Value::from)),
                ("title", title_of(stream).map(Value::from)),
                ("isDefault", stream.get("IsDefault").filter(|v| v.is_boolean()).cloned()),
                ("isForced", stream.get("IsForced").filter(|v| v.is_boolean()).cloned()),
                (
                    "isOriginal",
                    stream.get("IsOriginal").filter(|v| v.is_boolean()).cloned(),
                ),
            ];
            for (name, value) in fields {
                let wanted = match kind {
                    "Audio" => name != "isForced",
                    _ => matches!(name, "language" | "title" | "isForced"),
                };
                if let (true, Some(value)) = (wanted, value) {
                    track[name] = value;
                }
            }
            Some(track)
        })
        .collect()
}

type Fetch<'a> = Pin<Box<dyn Future<Output = Option<Value>> + 'a>>;

/// Ce titre est-il gardé, complet, pour le compte qui voit le hors ligne ?
fn kept_here(context: &CoreContext, item_id: &str) -> bool {
    let Ok(Some(user_id)) = viewer(context) else {
        return false;
    };
    with_base(context, |opened| {
        Ok(complete_file_for_item(opened.engine.db(), &user_id, item_id)
            .ok()
            .flatten()
            .is_some())
    })
    .unwrap_or(false)
}

/// Les pistes d'ouverture de ce titre (`item` : le DTO de Jellyfin) ; `None` : rien à changer.
pub async fn opening_tracks(context: &CoreContext, item_id: &str, item: &Value) -> Option<OpeningTracks> {
    let tentacle = context.tentacle().ok()?;
    if kept_here(context, item_id) {
        return None;
    }
    let user_id = context.session.user_id()?;
    let jellyfin = context.jellyfin().ok()?;
    let streams: Vec<Value> = item
        .get("MediaSources")
        .and_then(|sources| sources.get(0))
        .and_then(|source| source.get("MediaStreams"))
        .or_else(|| item.get("MediaStreams"))
        .and_then(Value::as_array)?
        .clone();
    let (audio, subtitles) = (tracks_of(&streams, "Audio"), tracks_of(&streams, "Subtitle"));
    if audio.is_empty() && subtitles.is_empty() {
        return None;
    }
    let item_path = format!("/api/preferences/item/{}", segment(item_id));
    let ancestors = JellyfinRequest::get(format!("/Items/{item_id}/Ancestors")).query("userId", user_id.as_str());
    let fetched = join_all(vec![
        Box::pin(async { tentacle.get::<Value>("/api/preferences/").await.ok() }) as Fetch<'_>,
        Box::pin(async { tentacle.get::<Value>(&item_path).await.ok() }),
        Box::pin(async { jellyfin.fetch::<Value>(ancestors).await.ok() }),
    ])
    .await;
    let [rows, item_pref, ancestors]: [Option<Value>; 3] = fetched.try_into().ok()?;
    // Sans la liste des préférences, on ne sait pas s'il y en a une : rien ne change.
    let photo = photo_of(&rows?);
    let _ = store::keep_photo(context, photo.clone()).await;
    let ancestor_ids: Vec<String> = ancestors
        .as_ref()
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|ancestor| text(ancestor, "Id").map(str::to_owned))
        .collect();
    let scoped = ScopedItem {
        id: item_id,
        kind: text(item, "Type"),
        series_id: text(item, "SeriesId"),
        parent_id: text(item, "ParentId"),
    };
    let has_row = |id: &str| photo.iter().any(|row| row.library_id == id);
    let series_set = series_id_of(&scoped).is_some_and(has_row);
    let scope = track_pref_scope(&scoped, &ancestor_ids, series_set)?;
    let own = scope.item_id.is_some() && item_pref.as_ref().is_some_and(Value::is_object);
    if !own && !scope.library_ids.iter().any(|id| has_row(id)) {
        return None;
    }
    let mut body = serde_json::to_value(&scope).ok()?;
    body["audioTracks"] = Value::Array(audio);
    body["subtitleTracks"] = Value::Array(subtitles);
    body["originalLanguage"] = text(item, "OriginalLanguage").map_or(Value::Null, Value::from);
    tentacle.post("/api/preferences/resolve", &body).await.ok()
}
