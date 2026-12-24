//! LE DÉTOUR d'une cible sans flux (M-5) : `/watch/<id>` d'une série, d'une saison, d'une collection
//! finissait en échec de lecture (« Jellyfin a rencontré une erreur » : aucune source à négocier).
//! Le geste « lire ce titre » d'une page d'extension y mène pour toute série (sa clé TMDB désigne la
//! série, pas un épisode). La règle est au moteur (`playback::watch::watch_kind`) ; ici, l'épisode
//! d'une série est demandé comme le fait le bouton « Lire » d'une carte (`cards::ask::series_play`).

use tentacle_client::{Client, PlaybackWatchItem};
use tentacle_core::playback::watch::{WatchKind, watch_kind};

/// Où aller à la place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detour {
    /// L'épisode à lire de la série (l'entamé, sinon le premier non vu).
    Episode(String),
    /// Rien à lire : la fiche du titre.
    Page(String),
}

/// Le détour d'un titre chargé ; `None` : il se lit.
/// Un film, un épisode : il se lit lui-même.
pub(super) fn is_playable(watch: &PlaybackWatchItem) -> bool {
    matches!(watch_kind(&watch.item), WatchKind::Playable)
}

pub(super) async fn of(client: &Client, watch: &PlaybackWatchItem) -> Option<Detour> {
    let page = || Detour::Page(watch.item_id.clone());
    match watch_kind(&watch.item) {
        WatchKind::Playable => None,
        WatchKind::Container => Some(page()),
        WatchKind::Series => Some(
            tentacle_gpui_kit::cards::ask::series_play(client, &watch.item_id)
                .await
                .and_then(|play| play.episode_id)
                .map_or_else(page, Detour::Episode),
        ),
    }
}
