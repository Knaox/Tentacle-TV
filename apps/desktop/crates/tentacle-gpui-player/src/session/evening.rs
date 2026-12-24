//! LA SOIRÉE (« Lancer la soirée », Ma liste) : un titre qui en est a pour suivant et précédent ceux de la liste,
//! à la place des épisodes voisins. La carte « À suivre », son décompte, les touches N et P, le bouton Suivant
//! et le PiP n'en savent rien : ils lisent `next_episode`.
use std::rc::Rc;

use tentacle_client::{PlaybackWatchEpisode, PlaybackWatchItem};
use tentacle_gpui_kit::playback::evening::{self, EveningTitle};

fn episode(title: EveningTitle) -> PlaybackWatchEpisode {
    PlaybackWatchEpisode {
        item_id: title.item_id,
        title: match title.series {
            Some(series) => format!("{series} · {}", title.name),
            None => title.name,
        },
        image_url: title.image,
        description: None,
    }
}

/// Un titre hors de la soirée : rien ne change.
pub(super) fn follow(watch: Rc<PlaybackWatchItem>) -> Rc<PlaybackWatchItem> {
    let id = &watch.item_id;
    let (before, after) = (evening::before(id), evening::after(id));
    if before.is_none() && after.is_none() {
        return watch;
    }
    let mut watch = PlaybackWatchItem::clone(&watch);
    watch.next_episode = after.map(episode);
    watch.previous_episode = before.map(episode);
    Rc::new(watch)
}
