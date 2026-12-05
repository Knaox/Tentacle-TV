//! La VIGNETTE d'une ligne de liste, à la forme que la liste déclare : pochette, affiche 2:3, portrait rond, image
//! 16:9 d'un épisode. Une liste qui a des vignettes garde la place de chacune : une ligne sans image a un cadre
//! STABLE à la même taille (retour de Damien du 05/12 : des lignes d'épisodes avec et sans cadre, qui sautaient).
use gpui::{AnyElement, App, div, prelude::*, px, size};
use tentacle_client::{ViewListItem, ViewThumb};
use tentacle_gpui_kit::images::Placeholder;
use tentacle_gpui_kit::theme::{self};
use tentacle_gpui_kit::{Icon, icon};

use super::list::THUMB;
use crate::{look, media};

/// La taille et le rayon d'une vignette de cette forme. PUR, testé.
pub(super) fn thumb_shape(thumb: ViewThumb) -> (f32, f32, gpui::Pixels) {
    match thumb {
        ViewThumb::Poster => (64.0, 96.0, theme::RADIUS_MD),
        ViewThumb::Round => (THUMB, THUMB, theme::RADIUS_PILL),
        ViewThumb::Square => (THUMB, THUMB, theme::RADIUS_MD),
        // L'image d'un épisode, en 16:9 (la liste des épisodes de la fiche du cœur : 128 × 72).
        ViewThumb::Wide => (128.0, 72.0, theme::RADIUS_MD),
    }
}

/// Ce qui ouvre la ligne : son image, sinon son icône, sinon — dans une liste à vignettes (`framed`) — un cadre vide.
pub(super) fn lead(
    scope: &str,
    item: &ViewListItem,
    thumb: ViewThumb,
    framed: bool,
    cx: &mut App,
) -> Option<AnyElement> {
    let p = theme::palette();
    let (width, height, radius) = thumb_shape(thumb);
    let frame = || {
        div()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(radius)
            .overflow_hidden()
    };
    match (&item.image, item.icon.as_deref().and_then(look::glyph)) {
        // L'attente a l'aplat de l'ÉCHEC (`surface_2`) : une vignette qui se réessaie, ou que la relecture redemande, ne
        // passe plus d'un aplat à l'autre — elle reste immobile jusqu'à ce que l'image arrive, en fondu.
        (Some(image), _) => Some(
            frame()
                .child(
                    media::image_box(look::id(scope, "img"), image, size(px(width), px(height)), cx)
                        .placeholder(Placeholder::Color(p.surface_2))
                        .rounded(radius),
                )
                .into_any_element(),
        ),
        (None, Some(glyph)) => Some(
            div()
                .flex_none()
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_soft)
                .child(icon(glyph, px(18.0), p.text_secondary))
                .into_any_element(),
        ),
        // Le même aplat qu'une image en échec (`surface_2`), un glyphe discret : la ligne ne change pas de mise en page.
        (None, None) if framed => Some(
            frame()
                .flex()
                .items_center()
                .justify_center()
                .bg(p.surface_2)
                .child(icon(Icon::FilmSlate, px(20.0), p.text_tertiary))
                .into_any_element(),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::thumb_shape;
    use tentacle_client::ViewThumb;

    #[test]
    fn each_thumb_keeps_its_shape() {
        assert_eq!(
            (thumb_shape(ViewThumb::Wide).0, thumb_shape(ViewThumb::Wide).1),
            (128.0, 72.0)
        );
        assert_eq!(
            (thumb_shape(ViewThumb::Poster).0, thumb_shape(ViewThumb::Poster).1),
            (64.0, 96.0)
        );
        assert_eq!(thumb_shape(ViewThumb::Square).0, thumb_shape(ViewThumb::Round).0);
    }
}
