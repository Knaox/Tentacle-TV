//! LA SÉANCE DE LECTURE d'un titre, vue par l'écran : ce que le lecteur montre
//! avant même d'ouvrir le flux (titres, pistes et leurs adresses, affiche du
//! chargement, reprise, épisodes voisins). Le flux s'ouvre ensuite par
//! `open` (`openPlayback`).
//!
//! - `load.rs` : le titre et ses voisins demandés à Jellyfin (direct ou relais) ;
//! - `episodes.rs` : le panneau « Épisodes » (saisons en onglets, épisodes d'une saison) ;
//! - `season_name.rs`, `chapters.rs`, `byline.rs` : les noms qui disent quelque chose ;
//! - `media.rs` : ce qu'on en montre (portage de `watchSessionMedia.ts`).

mod byline;
mod chapters;
mod episodes;
#[cfg(test)]
mod episodes_tests;
mod kind;
mod load;
mod media;
mod season_name;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_prefs;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::playback::trickplay::TrickplaySelection;

pub use byline::{WatchByline, byline_of};
pub use chapters::{WatchChapter, chapters_of};
pub use episodes::{EpisodesPanel, EpisodesRow, EpisodesSeason, load_episodes_panel, runtime_label};
pub use kind::{WatchKind, watch_kind};
pub use load::load_watch_item;
pub use media::{WatchEpisode, WatchTrack, logo_url, strip_overview_html, track_label};
pub use season_name::distinct_season_name;

/// Ce que l'écran du lecteur montre d'un titre.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackWatchItem")]
pub struct WatchItem {
    pub item_id: String,
    /// Le titre tel que Jellyfin le rend (pour les règles qui le lisent).
    #[ts(type = "unknown")]
    pub item: Value,
    /// Le film, ou la série d'un épisode.
    pub title: String,
    /// « S01E02 — Nom » d'un épisode.
    pub episode_line: Option<String>,
    /// La même en morceaux, à dire dans la langue de l'app (téléphone, tablette) ; un film a la sienne.
    #[serde(default)]
    pub byline: WatchByline,
    pub is_episode: bool,
    /// La série et la saison d'un épisode (le panneau « Épisodes »).
    pub series_id: Option<String>,
    pub season_id: Option<String>,
    pub runtime_seconds: Option<f64>,
    /// Où reprendre (position de Jellyfin), `null` : du début.
    pub resume_seconds: Option<f64>,
    /// Le fond du chargement.
    pub poster_url: Option<String>,
    /// Le LOGO du titre (ou de sa série), la même image que la fiche (`library::detail::images`) ;
    /// l'en-tête du lecteur le montre à la place du titre écrit (L-4). Hors ligne : celui que
    /// l'appareil garde. `null` : pas de logo, le titre s'écrit.
    #[serde(default)]
    pub logo_url: Option<String>,
    pub media_source_id: Option<String>,
    pub audio_tracks: Vec<WatchTrack>,
    pub subtitle_tracks: Vec<WatchTrack>,
    /// Les pistes d'ouverture : celles des préférences Tentacle du compte quand l'une s'applique
    /// (`accounts::library_prefs::opening`, retours du 05/12), sinon celles que Jellyfin propose
    /// d'après SON profil. Un sous-titre négatif : aucun, voulu.
    pub default_audio_index: Option<f64>,
    pub default_subtitle_index: Option<f64>,
    pub previous_episode: Option<WatchEpisode>,
    pub next_episode: Option<WatchEpisode>,
    /// Les vignettes de la barre : la largeur retenue (la plus proche de 320
    /// px), `null` sans vignettes.
    pub trickplay: Option<TrickplaySelection>,
    /// Ses chapitres ; vide : il n'en a pas.
    #[serde(default)]
    pub chapters: Vec<WatchChapter>,
    /// Les images par seconde du film ; `null` : inconnues. L'écran d'un téléphone Android s'y cale (`screenMode`).
    #[serde(default)]
    pub frame_rate: Option<f64>,
}
