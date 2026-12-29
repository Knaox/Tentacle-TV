//! UN MIX DE L'ACCUEIL, sur sa page : les mots et la mosaïque de sa carte (`pages/views/home.rs`). PUR.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::pages::views::home::{HomeCover, mix_artist, mix_subtitle, mosaic};

/// Ce qu'un mix de l'accueil dit de lui.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEntityMix")]
pub struct EntityMix {
    /// Le mix de cet artiste ; `null` : celui des favoris.
    pub artist: Option<String>,
    /// Trois de ses artistes.
    pub subtitle: String,
    /// Quatre pochettes différentes, sinon une seule.
    pub covers: Vec<HomeCover>,
}

pub(super) fn mix_of(item: &Value, tracks: &[Value]) -> EntityMix {
    EntityMix {
        artist: mix_artist(item),
        subtitle: mix_subtitle(item),
        covers: mosaic(tracks),
    }
}
