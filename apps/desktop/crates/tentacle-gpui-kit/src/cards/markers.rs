//! Les MARQUEURS d'une carte au repos : la note en bas à gauche, les états (Ma liste, favori, vu) en
//! haut à droite, le compteur « +3 ». Ce qui est POSÉ SUR l'image ne suit pas le schéma clair : c'est
//! l'image qui commande le contraste.
use gpui::{Div, Rgba, SharedString, Stateful, div, prelude::*, px};
use tentacle_client::{CardDeviceState, CardMarkers, CardStatusKind};

use super::frame::Scale;
use crate::theme::{self, WEIGHT_BOLD};
use crate::{Icon, i18n, icon};

/// La pastille sombre posée sur une image (`.mk`).
pub const ON_MEDIA_PILL: Rgba = theme::hex_alpha(0x0C0B12, 0.8);
/// L'étoile d'une note publique : l'or, sur toute image et dans les deux schémas.
pub const STAR: Rgba = theme::hex(0xFFD166);

/// La même, posée sur la page ou dans un volet : là où l'on écrit en sombre, un or assez sombre pour se lire.
pub fn star_ink() -> Rgba {
    if theme::reads_light() {
        theme::hex(0x9A6700)
    } else {
        STAR
    }
}

/// La couleur vive posée sur une image (note du compte, favori, vu) : celle du film dans la portée de sa
/// carte, neutre sur une vidéo. Toujours celle du sombre : l'image commande le contraste.
pub fn on_media_accent() -> Rgba {
    theme::palette_of(theme::ThemeMode::Dark).accent
}

/// L'encre posée sur cette couleur.
pub fn on_accent_ink() -> Rgba {
    theme::palette_of(theme::ThemeMode::Dark).on_accent
}
/// `rounded-chip` (6 px).
const CHIP_RADIUS: f32 = 7.0;

/// `formatCommunityRating` : une décimale, arrondi du web (demi vers le haut).
pub fn format_community_rating(rating: f64) -> String {
    let scaled = (rating * 10.0).abs();
    let rounded = (scaled + 0.5).floor() * rating.signum() / 10.0;
    format!("{rounded:.1}")
}

/// Un nombre écrit comme la langue l'écrit (« 7,7 »).
fn local(number: String) -> String {
    match i18n::current_lang() {
        i18n::Lang::Fr => number.replace('.', ","),
        i18n::Lang::En => number,
    }
}

/// La note du public, dans la langue de l'interface (« 7,7 »).
pub fn community_rating(rating: f64) -> String {
    local(format_community_rating(rating))
}

/// Où la note se pose sur l'image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RatingPlace {
    /// En bas à gauche (`bottom-[7px] left-[7px]`) — l'affiche.
    BottomLeft,
    /// Relevée au-dessus de la barre de progression (`bottom-[15px] left-[7px]`).
    AboveProgress,
    /// Relevée au-dessus d'un bandeau de cette hauteur, au pied de l'image.
    Above(f32),
    /// En haut à gauche (`left-2 top-2`) — la vignette 16:9.
    TopLeft,
}

/// « 94 % », en haut à gauche : ce qu'un titre vaut pour le compte, là où l'on trie ainsi.
pub fn match_badge(percent: f64, rest: f32) -> Div {
    let number = i18n::tr_with("mue:library.matchBadge", &[("match", format!("{percent:.0}"))]);
    div()
        .absolute()
        .left(px(7.0))
        .top(px(7.0))
        .flex()
        .items_center()
        .h(px(22.0))
        .px(px(8.0))
        .rounded(px(CHIP_RADIUS))
        .bg(ON_MEDIA_PILL)
        .opacity(rest)
        .text_size(px(12.0))
        .line_height(px(14.0))
        .font_weight(WEIGHT_BOLD)
        .text_color(theme::palette().on_media_primary)
        .child(number)
}

fn rating_segment(s: Scale, score: String, (star, ink): (Rgba, Rgba), divider: bool) -> Div {
    let segment = div()
        .flex()
        .items_center()
        .gap(s.px(3.0))
        .px(s.px(6.0))
        .text_color(ink)
        .child(icon(Icon::StarFill, s.px(11.0), star))
        .child(score);
    if divider {
        // `shadow-[inset_1px_0_0_rgba(255,255,255,0.18)]` : le trait entre les deux notes.
        segment.border_l_1().border_color(theme::hex_alpha(0xFFFFFF, 0.18))
    } else {
        segment
    }
}

/// La note : la note globale (étoile blanche), puis la note perso (accent) ; rien sans aucune. `id` : son
/// nom dans l'arbre — sa bulle dit les deux notes en toutes lettres (`title={label}` de `CardRatingBadge`).
pub fn rating_badge(
    id: impl Into<SharedString>,
    s: Scale,
    markers: &CardMarkers,
    place: RatingPlace,
    opacity: f32,
) -> Option<Stateful<Div>> {
    let community = markers
        .community_rating
        .filter(|rating| *rating > 0.0)
        .map(format_community_rating);
    let mine = markers
        .user_score
        .filter(|score| *score > 0)
        .map(|score| score.to_string());
    if (community.is_none() && mine.is_none()) || opacity <= 0.001 {
        return None;
    }
    let has_community = community.is_some();
    let label = [
        community
            .as_ref()
            .map(|score| i18n::tr_with("cards:communityRating", &[("score", score.clone())])),
        mine.as_ref()
            .map(|score| i18n::tr_with("cards:userRating", &[("score", score.clone())])),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");
    let badge = div()
        .id(id.into())
        .tooltip(crate::components::tip(label))
        .absolute()
        .flex()
        .items_stretch()
        .h(s.px(22.0))
        .rounded(s.px(CHIP_RADIUS))
        .overflow_hidden()
        .bg(ON_MEDIA_PILL)
        .text_size(s.px(12.0))
        .line_height(s.px(12.0))
        .font_weight(WEIGHT_BOLD)
        .opacity(opacity)
        .children(community.map(|score| rating_segment(s, local(score), (STAR, theme::hex(0xFFFFFF)), false)))
        .children(mine.map(|score| rating_segment(s, score, (on_media_accent(), theme::hex(0xFFFFFF)), has_community)));
    Some(match place {
        RatingPlace::BottomLeft => badge.left(s.px(8.0)).bottom(s.px(8.0)),
        RatingPlace::AboveProgress => badge.left(s.px(8.0)).bottom(s.px(22.0)),
        RatingPlace::Above(foot) => badge.left(s.px(8.0)).bottom(s.px(8.0 + foot)),
        RatingPlace::TopLeft => badge.left(s.px(8.0)).top(s.px(8.0)),
    })
}

/// Un état en rond (`.mk2`) : « vu » sur la couleur vive, les autres sur la pastille sombre.
fn status_round(s: Scale, glyph: Icon, ground: Rgba, ink: Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(s.px(24.0))
        .rounded(theme::RADIUS_PILL)
        .bg(ground)
        .child(icon(glyph, s.px(12.0), ink))
}

/// Les états, en haut à droite : Ma liste, favori, vu, puis « sur cet appareil » ; rien sans aucun.
pub fn status_markers(
    s: Scale,
    statuses: &[CardStatusKind],
    device: Option<CardDeviceState>,
    opacity: f32,
) -> Option<Div> {
    if (statuses.is_empty() && device.is_none()) || opacity <= 0.001 {
        return None;
    }
    let white = theme::hex(0xFFFFFF);
    let rounds = statuses.iter().map(move |kind| match kind {
        CardStatusKind::Watchlist => status_round(s, Icon::BookmarkSimpleFill, ON_MEDIA_PILL, white),
        CardStatusKind::Favorite => status_round(s, Icon::HeartFill, ON_MEDIA_PILL, on_media_accent()),
        CardStatusKind::Watched => status_round(s, Icon::CheckBold, on_media_accent(), on_accent_ink()),
    });
    Some(
        div()
            .absolute()
            .right(s.px(8.0))
            .top(s.px(8.0))
            .flex()
            .items_center()
            .gap(s.px(4.0))
            .opacity(opacity)
            .children(rounds)
            .children(device.map(|_| status_round(s, Icon::DownloadSimpleFill, ON_MEDIA_PILL, white))),
    )
}

/// Le compteur d'une carte regroupée (« +3 »), en haut à gauche.
pub fn added_count_badge(s: Scale, count: i64) -> Option<Div> {
    (count > 1).then(|| {
        div()
            .absolute()
            .left(s.px(8.0))
            .top(s.px(8.0))
            .flex()
            .items_center()
            .h(s.px(22.0))
            .px(s.px(6.0))
            .rounded(px(CHIP_RADIUS))
            .bg(on_media_accent())
            .text_color(on_accent_ink())
            .text_size(s.px(12.0))
            .line_height(s.px(12.0))
            .font_weight(WEIGHT_BOLD)
            .child(format!("+{count}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_community_rating_keeps_one_decimal() {
        assert_eq!(format_community_rating(7.74), "7.7");
        assert_eq!(format_community_rating(7.75), "7.8");
        assert_eq!(format_community_rating(8.0), "8.0");
    }
}
