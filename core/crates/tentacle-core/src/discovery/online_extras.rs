//! LES VIDÉOS EN LIGNE de la rangée « Extras » : celles du catalogue que la bibliothèque n'a pas, après les siennes. PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::trailer_catalog::{TrailerEntry, TrailerPlayback, TrailerScope};
use crate::library::detail::extra_labels::ExtraKind;
use crate::library::search::search_labels::SearchText;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OnlineExtra {
    /// Son nom dans l'adresse de son écran : « yt:… », « dm:… ».
    pub key: String,
    pub title: SearchText,
    /// « Saison 2 », sinon ce que c'est.
    pub note: SearchText,
    /// Son image, chez celui qui la sert.
    pub picture: String,
}

/// Le nom d'une vidéo et son image ; `None` : un fichier de la bibliothèque, lu par le lecteur de l'app.
fn served(playback: &TrailerPlayback) -> Option<(String, String)> {
    match playback {
        TrailerPlayback::Jellyfin { .. } => None,
        TrailerPlayback::Youtube { yt_id } => Some((
            format!("yt:{yt_id}"),
            format!("https://i.ytimg.com/vi/{yt_id}/hqdefault.jpg"),
        )),
        TrailerPlayback::Dailymotion { video_id } => Some((
            format!("dm:{video_id}"),
            format!("https://www.dailymotion.com/thumbnail/video/{video_id}"),
        )),
    }
}

pub fn online_extras(entries: &[TrailerEntry]) -> Vec<OnlineExtra> {
    let one = |entry: &TrailerEntry| {
        let (key, picture) = served(&entry.playback)?;
        let kind = if entry.r#type == "teaser" {
            ExtraKind::Teaser
        } else {
            ExtraKind::Trailer
        };
        Some(OnlineExtra {
            key,
            picture,
            title: if entry.name.is_empty() {
                SearchText::key("titleMobile:trailer", &[])
            } else {
                SearchText::text(entry.name.clone())
            },
            note: match &entry.scope {
                TrailerScope::Season { season } => {
                    SearchText::key("common:trailerScopeSeason", &[("season", season.to_string())])
                }
                _ => SearchText::key(kind.label_key(), &[]),
            },
        })
    };
    entries.iter().filter_map(one).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_what_is_online_comes_after_the_files_of_the_library() {
        let entry = |scope: serde_json::Value, playback: serde_json::Value, name: &str| -> TrailerEntry {
            serde_json::from_value(
                json!({ "scope": scope, "playback": playback, "name": name, "version": "original",
                "type": "teaser", "source": "tmdb" }),
            )
            .expect("une vidéo")
        };
        let found = online_extras(&[
            entry(
                json!({ "kind": "movie" }),
                json!({ "kind": "jellyfin", "itemId": "a" }),
                "Fichier",
            ),
            entry(
                json!({ "kind": "movie" }),
                json!({ "kind": "youtube", "ytId": "WNhH00OIPP0" }),
                "",
            ),
            entry(
                json!({ "kind": "season", "season": 2 }),
                json!({ "kind": "dailymotion", "videoId": "x8e90ff" }),
                "Promo",
            ),
        ]);
        let keys: Vec<&str> = found.iter().map(|one| one.key.as_str()).collect();
        assert_eq!(keys, ["yt:WNhH00OIPP0", "dm:x8e90ff"]);
        assert_eq!(found[0].title.key.as_deref(), Some("titleMobile:trailer"));
        assert_eq!(found[0].note.key.as_deref(), Some("common:extraKindTeaser"));
        assert_eq!(found[1].note.key.as_deref(), Some("common:trailerScopeSeason"));
        assert!(found[0].picture.ends_with("/WNhH00OIPP0/hqdefault.jpg"));
    }
}
