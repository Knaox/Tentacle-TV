//! UN MIX DE L'ACCUEIL (`homeModel.ts`) : à qui il est, qui on y entend, sa mosaïque. PUR.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::compose::text;

/// Les artistes qu'un mix nomme (`mixSubtitle`).
const MIX_NAMES: usize = 3;

/// Ce qu'un mix de l'accueil dit de lui.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEntityMix")]
pub struct EntityMix {
    /// Le mix de cet artiste ; `null` : celui des favoris.
    pub artist: Option<String>,
    /// Trois de ses artistes, comme une liste écrite (« A, B et C »).
    pub names: String,
    /// Les pochettes de sa mosaïque : quatre différentes, sinon une seule.
    pub mosaic: Vec<String>,
}

/// Des noms comme une liste ordinaire (`Intl.ListFormat`, long) : « A, B et C », « A, B, and C ».
fn listed(names: &[&str], lang: &str) -> String {
    let french = crate::text::when::is_french(lang);
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [one, two] => format!("{one} {} {two}", if french { "et" } else { "and" }),
        [head @ .., last] => format!("{}{} {last}", head.join(", "), if french { " et" } else { ", and" }),
    }
}

/// Quatre pochettes DIFFÉRENTES, sinon la première seule (`mixMosaic`).
fn mosaic_of(tracks: &[Value]) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for url in tracks.iter().filter_map(|track| text(&track["artworkUrl"])) {
        if !urls.contains(&url) {
            urls.push(url);
        }
        if urls.len() == 4 {
            return urls;
        }
    }
    urls.truncate(1);
    urls
}

pub(super) fn mix_of(item: &Value, tracks: &[Value], lang: &str) -> EntityMix {
    let names: Vec<&str> = item["artistNames"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .take(MIX_NAMES)
        .collect();
    EntityMix {
        artist: text(&item["artist"]["name"]).filter(|_| item["kind"] == "artist"),
        names: listed(&names, lang),
        mosaic: mosaic_of(tracks),
    }
}
