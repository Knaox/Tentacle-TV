//! UNE BOÎTE QUI CHANGE DE TAILLE — la colonne se replie, une grille gagne une colonne — demande la même image à une
//! autre taille. Le temps qu'elle se décode, celle d'avant tient sa place, à peine étirée ; la neuve prend la suite sans
//! fondu : c'est la même image. Sans cela, toutes les affiches s'éteignaient et se rallumaient.
use gpui::{App, Entity, Window};

use super::image_box::NearState;
use super::pipeline::ImageStatus;

/// La dernière image prête d'une boîte.
#[derive(Clone)]
pub(super) struct Kept {
    url: String,
    uri: String,
    /// Elle a pris la suite d'une autre taille : elle ne se fond pas.
    follows: bool,
}

fn ready(uri: &str, cx: &App) -> bool {
    matches!(super::status(uri, cx), ImageStatus::Ready { .. })
}

/// L'adresse à peindre pour `uri`, une taille de l'image `url` ; et doit-elle être là d'emblée ?
pub(super) fn resized(
    state: &Entity<NearState>,
    url: &str,
    uri: String,
    window: &mut Window,
    cx: &mut App,
) -> (String, bool) {
    let kept = state.read(cx).kept.clone().filter(|kept| kept.url == url);
    if let Some(kept) = kept.as_ref().filter(|kept| kept.uri == uri) {
        return (uri, kept.follows);
    }
    if ready(&uri, cx) {
        let follows = kept.is_some();
        let kept = Kept {
            url: url.to_owned(),
            uri: uri.clone(),
            follows,
        };
        state.update(cx, |state, _| state.kept = Some(kept));
        return (uri, follows);
    }
    let Some(kept) = kept.filter(|kept| ready(&kept.uri, cx)) else {
        return (uri, false);
    };
    super::pipeline(cx).update(cx, |pipeline, cx| {
        let _ = pipeline.fetch(uri, window, cx);
    });
    (kept.uri, true)
}
