//! LES IMAGES gardées avec un titre : laquelle montrer, parmi celles qui sont vraiment sur le disque. Les chemins sont
//! relatifs à la racine des titres gardés : le conteneur d'iOS change de place à chaque mise à jour.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::device::OfflineDeviceView;
use super::home::{OfflineHomeCard, OfflineHomeView};
use crate::context::CoreContext;
use crate::offline::engine::files::Volume;
use crate::offline::engine::paths::media_file_exists;
use crate::offline::runtime::local::with_base;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineArt {
    /// Une affiche debout : la sienne pour un film, celle de la série pour un épisode (la sienne est couchée).
    pub poster: Option<String>,
    /// Une image couchée, d'un titre à reprendre : un épisode a la sienne.
    pub still: Option<String>,
    /// Le décor d'une scène : un épisode a gardé celui de sa série.
    pub backdrop: Option<String>,
    pub logo: Option<String>,
}

fn first(volume: &Volume, item_id: &str, names: &[&str]) -> Option<String> {
    let mut paths = names.iter().map(|name| format!("meta/{item_id}/{name}"));
    paths.find(|rel| media_file_exists(volume, rel))
}

fn art_of(volume: &Volume, item_id: &str, episode: bool) -> OfflineArt {
    let of = |names: &[&str]| first(volume, item_id, names);
    let backdrop = of(&["backdrop.jpg", "primary.jpg"]);
    OfflineArt {
        poster: of(&["series-primary.jpg", "primary.jpg"]),
        still: if episode {
            of(&["primary.jpg", "backdrop.jpg"])
        } else {
            backdrop.clone()
        },
        backdrop,
        logo: of(&["logo.png"]),
    }
}

fn volume(context: &CoreContext) -> Option<Volume> {
    with_base(context, |opened| Ok(opened.volume.clone())).ok()
}

/// Les lignes de « Sur cet appareil » : leurs affiches.
pub fn dress_device(context: &CoreContext, view: &mut OfflineDeviceView) {
    let Some(volume) = volume(context) else { return };
    let poster = |item_id: &str| art_of(&volume, item_id, false).poster;
    for row in view.queue.iter_mut().flat_map(|queue| &mut queue.rows) {
        row.poster = poster(&row.item_id);
    }
    for row in &mut view.ready {
        row.poster = poster(&row.item_id);
    }
}

/// Les cartes de l'accueil hors ligne.
pub fn dress_home(context: &CoreContext, view: &mut OfflineHomeView) {
    let Some(volume) = volume(context) else { return };
    let dress = |card: &mut OfflineHomeCard| {
        card.art = art_of(&volume, &card.item_id, card.name.key.is_some());
    };
    let rows = [&mut view.heroes, &mut view.resume, &mut view.next_up, &mut view.works];
    rows.into_iter().flatten().for_each(dress);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::offline::engine::files::FileStore;
    use crate::offline::engine::testing::memory_volume;

    #[test]
    fn the_image_shown_is_one_that_is_really_there() {
        let (files, volume) = memory_volume();
        for rel in [
            "film/primary.jpg",
            "ep/primary.jpg",
            "ep/series-primary.jpg",
            "ep/backdrop.jpg",
        ] {
            files
                .write_bytes(&format!("/racine/meta/{rel}"), b"image")
                .expect("écrit");
        }
        let film = art_of(&volume, "film", false);
        // Sans décor ni logo : l'affiche fait la scène, et le nom s'écrit.
        assert_eq!(film.poster.as_deref(), Some("meta/film/primary.jpg"));
        assert_eq!((film.backdrop, film.logo), (film.poster.clone(), None));
        let episode = art_of(&volume, "ep", true);
        assert_eq!(episode.poster.as_deref(), Some("meta/ep/series-primary.jpg"));
        assert_eq!(episode.still.as_deref(), Some("meta/ep/primary.jpg"));
        assert_eq!(episode.backdrop.as_deref(), Some("meta/ep/backdrop.jpg"));
        assert_eq!(art_of(&volume, "rien", false), OfflineArt::default());
    }
}
