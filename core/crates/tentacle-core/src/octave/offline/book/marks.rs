//! LA MARQUE d'un titre gardé : où en est sa copie, et sa pochette sur le disque. PUR.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::offline::kept::{KeptMusicTrack, track_fraction, track_stage};

/// Ce qu'une rangée montre d'un titre gardé.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct KeptRowMark {
    pub key: String,
    /// « waiting », « preparing », « transferring », « complete » ou « failed ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub stage: crate::wire::FixedStr,
    /// Ce qui est arrivé, de 0 à 100.
    pub percent: i64,
    /// Sa pochette, sur l'appareil ; `null` : pas (encore) là.
    pub cover: Option<String>,
    /// L'adresse que le serveur donne à cette pochette : une autre rangée qui la porte montre la même image sans réseau.
    pub address: Option<String>,
}

/// Des titres gardés ont changé. À la première question, tous.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptNews {
    pub marks: Vec<KeptRowMark>,
    /// Les titres qui ne sont plus sur l'appareil.
    pub gone: Vec<String>,
    /// Les albums, playlists et titres gardés pour eux-mêmes (leur clé), quand leur liste a changé.
    pub holding: Option<Vec<String>>,
    /// Il y a de la musique gardée ici.
    pub any: bool,
    /// Des titres partent en ce moment.
    pub running: bool,
}

/// L'adresse de la pochette telle que le serveur l'avait donnée avec le titre.
pub(super) fn address_of(copy: &KeptMusicTrack) -> Option<String> {
    let track: Value = serde_json::from_str(&copy.track_json).ok()?;
    track["artworkUrl"]
        .as_str()
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
}

/// `None` : cette copie ne se montre pas (abandonnée).
pub fn mark_of(key: &str, copy: &KeptMusicTrack, cover: Option<&str>, address: Option<&str>) -> Option<KeptRowMark> {
    let stage = track_stage(Some(copy));
    if stage == "none" {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)]
    let percent = (track_fraction(copy) * 100.0).floor() as i64;
    Some(KeptRowMark {
        key: key.to_owned(),
        stage,
        percent,
        address: cover.and(address).map(str::to_owned),
        cover: cover.map(str::to_owned),
    })
}
