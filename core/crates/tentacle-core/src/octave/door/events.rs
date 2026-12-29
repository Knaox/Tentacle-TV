//! Ce qu'Octave dit de lui-même, sans qu'on le lui demande (`octave.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::octave::import::flow::ImportView;
use crate::octave::listening::widget::WidgetNews;
use crate::octave::mode::now::ModeNow;
use crate::octave::offline::book::button::KeptButtonNews;
use crate::octave::offline::book::marks::KeptNews;
use crate::octave::offline::book::transfers::KeptTransfers;
use crate::octave::playability::LearnedPlayability;
use crate::octave::player::{EngineCommand, PlayerSnapshot};
use crate::octave::releases::ReleasesView;
use crate::octave::search::{SearchView, SuggestTold};
use crate::octave::track::TrackRef;

/// Le cœur d'un élément de la bibliothèque, tel que le serveur le dit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveFavoriteChange")]
pub struct FavoriteChange {
    pub jellyfin_id: String,
    pub favorite: bool,
}

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum OctaveEvent {
    /// La file en cours a changé : relire `liveQueue` si on la montre.
    QueueChanged { revision: u64 },
    /// La lisibilité de ces titres a changé : seules leurs rangées se redessinent, dans l'état dit par `states`.
    PlayabilityLearned {
        keys: Vec<String>,
        states: Vec<LearnedPlayability>,
    },
    /// Des cœurs ont changé ailleurs (un autre appareil, Jellyfin) : posés sur ce qui les montre, sans rien relire.
    FavoritesChanged { changes: Vec<FavoriteChange> },
    /// Un cœur posé ou retiré ICI (un titre, un album, un artiste, une playlist : sa clé `jf:…`, `ext:…`) : il se voit partout,
    /// avant la réponse du serveur ; un refus le redit dans l'autre sens.
    HeartChanged { key: String, on: bool },
    /// L'import confié au moteur a avancé (`octave.import` › `follow`) ; `null` : il n'y en a plus.
    ImportChanged { view: Option<Box<ImportView>> },
    /// L'instantané du lecteur a changé (titre, état, volume).
    PlayerChanged { snapshot: PlayerSnapshot },
    /// Un ordre au moteur audio de l'hôte : à appliquer dans l'ordre reçu.
    Engine { command: EngineCommand },
    /// Ce que les widgets de l'écran d'accueil montrent : pour le natif, qui les dessine (`octave/listening/widget.rs`).
    Widget { news: WidgetNews },
    /// Le serveur a changé l'état d'Enrichir de cette playlist (`music:enrich`, M-18) : la relire si on la montre.
    EnrichChanged {
        #[serde(rename = "playlistId")]
        playlist_id: String,
    },
    /// Le lot de la rubrique « Suggestions pour la suite » de la page de cette playlist a changé (S1205) : la
    /// page le relit (`pageSuggestions`).
    PageSuggestionsChanged {
        #[serde(rename = "playlistId")]
        playlist_id: String,
    },
    /// Un ordre de la file d'envoi (`orderSend`) est arrivé au serveur : relire ce que sa cible nomme (« prefs:<liste> »,
    /// « order:<playlist> », « shelf:<rubrique> »).
    OrderSent { target: String },
    /// Une recherche validée ne se montre plus de la même façon (`octave.searchView`) : sa vue entière, pour ce filtre.
    SearchChanged { view: Box<SearchView> },
    /// Des pochettes à préparer avant de montrer une section d'une recherche ; `octave.searchArtReady` dit qu'elles sont là. Passé
    /// `budgetMs`, la section se montre sans les attendre.
    SearchArtwork {
        run: u32,
        section: String,
        urls: Vec<String>,
        #[serde(rename = "budgetMs")]
        budget_ms: u32,
    },
    /// Les suggestions de la frappe en cours se sont complétées (`octave.searchSuggest`).
    SearchSuggested { told: SuggestTold },
    /// Octave est là, ou ne l'est plus, pour ce compte (`octave.modeNow`).
    ModeChanged { view: ModeNow },
    /// L'import d'une sortie a fait un pas (`octave.releases`).
    ReleasesChanged { view: Box<ReleasesView> },
    /// Des titres gardés ont changé (arrivés, retirés, un peu plus loin) : seules leurs rangées se redessinent.
    Kept { news: KeptNews },
    /// « Garder », sur la page ouverte d'une collection (`octave.kept › follow`).
    KeptButton { news: KeptButtonNews },
    /// La file des transferts, pour l'écran qui la montre (`octave.kept › watch`).
    KeptTransfers { transfers: KeptTransfers },
    /// Un geste a visé un titre indisponible : l'application le dit dans son avis.
    TrackUnavailable {
        #[ts(type = "Record<string, unknown> | null")]
        track: Option<TrackRef>,
    },
}
