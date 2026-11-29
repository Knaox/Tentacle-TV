//! `FamilyAvatar.tsx` : le rond d'un profil — SA PHOTO Jellyfin s'il en a une, sinon son initiale
//! en blanc sur le dégradé de sa couleur (135°). L'adresse de la photo vient du moteur.
use gpui::{ParentElement, Pixels, SharedString, Styled, div, linear_color_stop, linear_gradient, px, size};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme;

use super::model::Tile;

/// Le rond de `side` points ; `key` distingue les ronds d'un même profil à l'écran.
pub fn family_avatar(tile: &Tile, side: Pixels, key: &'static str) -> gpui::Div {
    let round = div().size(side).flex_none().rounded(theme::RADIUS_PILL);
    if let Some(url) = &tile.photo {
        let id = SharedString::from(format!("profile-photo-{key}-{}", tile.id));
        return round.overflow_hidden().child(
            ImageBox::new(id, Some(url.clone()))
                .display_size(size(side, side))
                .rounded(side / 2.0)
                // Déconnecté de l'appareil : la photo sans ses couleurs.
                .saturate(if tile.signed_out { 0.0 } else { 1.0 })
                .eager(),
        );
    }
    let initial = tile
        .name
        .trim()
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect());
    // `Math.max(10, Math.round(size * 0.42))`, interligne 1.
    let font = px((side / px(1.0) * 0.42).round().max(10.0));
    round
        .flex()
        .items_center()
        .justify_center()
        .bg(if tile.signed_out {
            // Déconnecté de l'appareil : un neutre, plus la couleur du profil.
            let grey = theme::palette().surface_4;
            linear_gradient(135.0, linear_color_stop(grey, 0.0), linear_color_stop(grey, 1.0))
        } else {
            linear_gradient(
                135.0,
                linear_color_stop(tile.stops[0], 0.0),
                linear_color_stop(tile.stops[1], 1.0),
            )
        })
        .text_color(gpui::white())
        .font_weight(theme::WEIGHT_BOLD)
        .text_size(font)
        .line_height(font)
        .child(initial)
}
