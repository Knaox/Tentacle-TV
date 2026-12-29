//! CE QU'UN ÉCRAN MONTRE de l'écoute : le mini-lecteur, « À l'écoute », la file. Des vues COURTES, relues à chaque
//! changement : jamais la file entière (mille titres avec tous leurs champs pèsent plus d'un demi-mégaoctet), seulement
//! ce qui se dessine.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::names::{look_for, named};
use super::source::{PlayingFrom, pages_of, playing_from};
use crate::context::CoreContext;
use crate::octave::continuation::tail::is_continued;
use crate::octave::playability::{PlayabilityBook, is_track_unavailable};
use crate::octave::player::artwork_sources::shown_artwork;
use crate::octave::player::{PlayerSnapshot, PositionState};
use crate::octave::queue::{
    PreviousOutcome, QueueItem, RepeatMode, current_item, peek_next, previous, queue_context_title_key, queue_sections,
};
use crate::octave::state::OctaveState;
use crate::octave::track::Track;

/// Le mini-lecteur et « À l'écoute ».
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListeningView")]
pub struct ListeningView {
    /// `current` : le titre entier, tel que ses menus le lisent ; `null` : rien en cours.
    pub snapshot: PlayerSnapshot,
    pub position: PositionState,
    /// Les artistes du titre, à la suite.
    pub artist: String,
    /// Sa pochette, prête à afficher (`snapshot.current.artworkUrl` reste celle des listes).
    pub artwork: Option<String>,
    /// La clé i18n (espace `music`) de ce qui ne va pas, ou de ce qui tarde.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub notice: Option<crate::wire::FixedStr>,
    pub has_next: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub context_id: Option<String>,
    /// Change à chaque liste lancée : le titre en cours vient d'être choisi, pas enchaîné.
    pub launch: u64,
    /// D'où joue la file, et la page où l'on y retourne.
    pub from: Option<PlayingFrom>,
    /// Les pages du titre : son album, son artiste (`null` : il n'en a pas).
    pub album_path: Option<String>,
    pub artist_path: Option<String>,
    /// Les pochettes d'à côté, à préparer pour un glissé : la suivante, la précédente.
    pub next_artwork: Option<String>,
    pub previous_artwork: Option<String>,
}

/// Une rangée de la file.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveQueueRow")]
pub struct QueueRow {
    pub uid: String,
    /// La clé du titre (son cœur, son avis).
    pub key: String,
    pub title: String,
    pub artist: String,
    /// La pochette telle que les listes la portent, et la même prête à afficher.
    pub artwork_url: Option<String>,
    pub artwork: Option<String>,
    #[ts(type = "number | null")]
    pub duration_ms: Option<Value>,
    /// Grisée, jamais lue.
    pub unavailable: bool,
}

/// La file à venir, en ses trois parts.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveQueueRows")]
pub struct QueueRows {
    pub revision: u64,
    /// La file d'attente de l'utilisateur.
    pub user: Vec<QueueRow>,
    /// La suite de ce qui joue.
    pub context: Vec<QueueRow>,
    /// Les suggestions de la lecture continue, au bout.
    pub suggested: Vec<QueueRow>,
    /// La clé i18n (espace `music`) du titre de la suite.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub context_title_key: crate::wire::FixedStr,
}

pub(super) fn artists_of(track: &Track) -> String {
    let names: Vec<&str> = track
        .field("artists")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|artist| artist["name"].as_str())
        .collect();
    names.join(", ")
}

/// Une panne d'abord, une attente ensuite.
fn notice_of(snapshot: &PlayerSnapshot) -> Option<&'static str> {
    match (snapshot.error, snapshot.notice) {
        (Some("noSource"), _) => Some("player.noSource"),
        (Some(_), _) => Some("player.engineError"),
        (None, Some(_)) => Some("player.retrySoon"),
        (None, None) => None,
    }
}

fn view_of(octave: &OctaveState, shown: &impl Fn(&str) -> Option<String>) -> ListeningView {
    let (queue, book) = (&octave.queue, &octave.book);
    let current = current_item(queue);
    let next = peek_next(queue, false, book);
    // Au-delà de trois secondes, « Précédent » reprend le titre : la pochette d'à côté reste celle du titre d'avant.
    let before = match previous(queue, 0.0, book) {
        PreviousOutcome::Moved { queue } => current_item(&queue).cloned(),
        PreviousOutcome::Restart => None,
    };
    let artwork = |item: Option<&QueueItem>| item.and_then(|item| shown(item.track.text("artworkUrl")?));
    let (album_path, artist_path) = current.map(|item| pages_of(&item.track)).unwrap_or_default();
    ListeningView {
        artwork: artwork(current),
        album_path,
        artist_path,
        artist: octave
            .player
            .snapshot
            .current
            .as_ref()
            .map(|track| artists_of(track))
            .unwrap_or_default(),
        notice: notice_of(&octave.player.snapshot),
        has_next: next.is_some(),
        shuffle: queue.shuffle,
        repeat: queue.repeat,
        context_id: queue.context_id.clone(),
        launch: octave.launches,
        from: current
            .and_then(|item| playing_from(queue.context_id.as_deref(), &item.track))
            .map(|from| named(octave, from)),
        next_artwork: artwork(next.as_ref()),
        previous_artwork: artwork(before.as_ref()),
        snapshot: octave.player.snapshot.clone(),
        position: octave.player.position.clone(),
    }
}

fn row_of(item: &QueueItem, book: &PlayabilityBook, shown: &impl Fn(&str) -> Option<String>) -> QueueRow {
    let track = &item.track;
    let artwork_url = track.text("artworkUrl").filter(|url| !url.is_empty());
    QueueRow {
        uid: item.uid.clone(),
        key: track.key().to_owned(),
        title: track.text("title").unwrap_or("").to_owned(),
        artist: artists_of(track),
        artwork: artwork_url.and_then(shown),
        artwork_url: artwork_url.map(str::to_owned),
        duration_ms: track.field("durationMs").cloned(),
        unavailable: is_track_unavailable(track, book),
    }
}

fn rows_of(octave: &OctaveState, shown: &impl Fn(&str) -> Option<String>) -> QueueRows {
    let sections = queue_sections(&octave.queue);
    let (suggested, context): (Vec<_>, Vec<_>) = sections.context_queue.iter().partition(|item| is_continued(item));
    let rows = |items: Vec<&QueueItem>| {
        items
            .into_iter()
            .map(|item| row_of(item, &octave.book, shown))
            .collect()
    };
    QueueRows {
        revision: octave.revision,
        user: rows(sections.user_queue.iter().collect()),
        context: rows(context),
        suggested: rows(suggested),
        context_title_key: queue_context_title_key(octave.queue.context_id.as_deref()),
    }
}

pub fn listening_view(context: &CoreContext) -> ListeningView {
    let shown = shown_artwork(context);
    let view = context.read_state(|octave: &OctaveState| view_of(octave, &shown));
    look_for(context, view.from.as_ref());
    view
}

pub fn queue_rows(context: &CoreContext) -> QueueRows {
    let shown = shown_artwork(context);
    context.read_state(|octave: &OctaveState| rows_of(octave, &shown))
}
