//! Les MARQUEURS d'une carte au repos — `CardRatingBadge`, `CardStatusMarkers`, `CardProgressBar`
//! et le compteur « +3 » : la note en bas à gauche, la pastille d'états (Ma liste, favori, vu) en
//! haut à droite, la progression au bord inférieur. Tout ce qui est POSÉ SUR l'image reste
//! blanc / noir constant dans les deux schémas : c'est l'image qui commande le contraste.
use gpui::{Div, Rgba, SharedString, Stateful, div, prelude::*, px};
use tentacle_client::{CardDeviceState, CardMarkers, CardStatusKind};

use super::frame::Scale;
use crate::theme::{self, WEIGHT_BOLD};
use crate::{Icon, i18n, icon};

/// `bg-[rgba(11,11,12,0.72)]` : la pastille sombre posée sur un média (écrite en dur par le web).
pub const ON_MEDIA_PILL: Rgba = theme::hex_alpha(0x0B0B0C, 0.72);
/// `text-[#E58CF0]` : l'accent posé sur un média (favori, vu, note perso).
pub const ON_MEDIA_ACCENT: Rgba = theme::hex(0xE58CF0);
/// `text-[#27062E]` : l'encre sur l'accent (le compteur « +3 »).
pub const ON_ACCENT_INK: Rgba = theme::hex(0x27062E);
/// `rounded-chip` (6 px).
const CHIP_RADIUS: f32 = 6.0;

/// `formatCommunityRating` : une décimale, arrondi du web (demi vers le haut).
pub fn format_community_rating(rating: f64) -> String {
    let scaled = (rating * 10.0).abs();
    let rounded = (scaled + 0.5).floor() * rating.signum() / 10.0;
    format!("{rounded:.1}")
}

/// Où la note se pose sur l'image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RatingPlace {
    /// En bas à gauche (`bottom-[7px] left-[7px]`) — l'affiche.
    BottomLeft,
    /// Relevée au-dessus de la barre de progression (`bottom-[15px] left-[7px]`).
    AboveProgress,
    /// En haut à gauche (`left-2 top-2`) — la vignette 16:9.
    TopLeft,
}

fn rating_segment(s: Scale, score: String, ink: Rgba, divider: bool) -> Div {
    let segment = div()
        .flex()
        .items_center()
        .gap(s.px(3.0))
        .px(s.px(6.0))
        .text_color(ink)
        .child(icon(Icon::StarFill, s.px(12.0), ink))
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
        .tooltip(super::tip::text(label))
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
        .children(community.map(|score| rating_segment(s, score, theme::palette().on_media_primary, false)))
        .children(mine.map(|score| rating_segment(s, score, ON_MEDIA_ACCENT, has_community)));
    Some(match place {
        RatingPlace::BottomLeft => badge.left(s.px(7.0)).bottom(s.px(7.0)),
        RatingPlace::AboveProgress => badge.left(s.px(7.0)).bottom(s.px(15.0)),
        RatingPlace::TopLeft => badge.left(s.px(8.0)).top(s.px(8.0)),
    })
}

/// La pastille d'états, en haut à droite (`right-[7px] top-[7px]`) : Ma liste, favori, vu, puis
/// « sur cet appareil » ; rien sans aucun.
pub fn status_markers(
    s: Scale,
    statuses: &[CardStatusKind],
    device: Option<CardDeviceState>,
    opacity: f32,
) -> Option<Div> {
    if (statuses.is_empty() && device.is_none()) || opacity <= 0.001 {
        return None;
    }
    let white = theme::palette().on_media_primary;
    let glyphs = statuses.iter().map(move |kind| match kind {
        CardStatusKind::Watchlist => icon(Icon::BookmarkSimpleFill, s.px(12.0), white),
        CardStatusKind::Favorite => icon(Icon::HeartFill, s.px(12.0), ON_MEDIA_ACCENT),
        CardStatusKind::Watched => icon(Icon::CheckCircleFill, s.px(12.0), ON_MEDIA_ACCENT),
    });
    Some(
        div()
            .absolute()
            .right(s.px(7.0))
            .top(s.px(7.0))
            .flex()
            .items_center()
            .gap(s.px(4.0))
            .h(s.px(24.0))
            .px(s.px(6.0))
            .rounded(theme::RADIUS_PILL)
            .bg(ON_MEDIA_PILL)
            .opacity(opacity)
            .children(glyphs)
            .children(device.map(|_| icon(Icon::DownloadSimpleFill, s.px(12.0), white))),
    )
}

/// La barre de progression (`CardProgressBar`) : absente sous 1 %.
pub fn progress_bar(s: Scale, percent: f64) -> Option<Div> {
    if !percent.is_finite() || percent < 1.0 {
        return None;
    }
    let ratio = (percent.clamp(0.0, 100.0) / 100.0) as f32;
    Some(
        div()
            .absolute()
            .left(s.px(8.0))
            .right(s.px(8.0))
            .bottom(s.px(6.0))
            .h(s.px(3.0))
            .rounded(theme::RADIUS_PILL)
            .overflow_hidden()
            // `bg-[rgba(255,255,255,0.24)]` : le rail de la progression, écrit en dur par le web.
            .bg(theme::hex_alpha(0xFFFFFF, 0.24))
            .child(
                div()
                    .h_full()
                    .w(gpui::relative(ratio))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::gauge_gradient()),
            ),
    )
}

/// Le compteur d'une carte regroupée (« +3 »), en haut à gauche.
pub fn added_count_badge(s: Scale, count: i64) -> Option<Div> {
    (count > 1).then(|| {
        div()
            .absolute()
            .left(s.px(7.0))
            .top(s.px(7.0))
            .flex()
            .items_center()
            .h(s.px(22.0))
            .px(s.px(6.0))
            .rounded(px(CHIP_RADIUS))
            .bg(ON_MEDIA_ACCENT)
            .text_color(ON_ACCENT_INK)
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
