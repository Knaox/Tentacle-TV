//! LA SOIRÉE (« Lancer la soirée », Ma liste) : le titre qui suit celui-ci y prend la place de l'épisode suivant, celui
//! qui le précède, celle du précédent. Un titre qui n'en est pas garde ses épisodes.

use std::rc::Rc;

use tentacle_client::PlaybackWatchItem;
use tentacle_core::playback::watch::WatchEpisode;
use tentacle_gpui_kit::playback::evening::{self, EveningTitle};

fn card(title: EveningTitle) -> WatchEpisode {
    WatchEpisode {
        item_id: title.item_id,
        title: title
            .series
            .map_or_else(|| title.name.clone(), |series| format!("{series} — {}", title.name)),
        image_url: title.image,
        description: None,
    }
}

/// Le titre, ses voisins remplacés par ceux de la soirée.
pub(super) fn placed(watch: Rc<PlaybackWatchItem>) -> Rc<PlaybackWatchItem> {
    let (after, before) = (evening::after(&watch.item_id), evening::before(&watch.item_id));
    if after.is_none() && before.is_none() {
        return watch;
    }
    let mut watch = (*watch).clone();
    if let Some(after) = after {
        watch.next_episode = Some(card(after));
    }
    if let Some(before) = before {
        watch.previous_episode = Some(card(before));
    }
    Rc::new(watch)
}
