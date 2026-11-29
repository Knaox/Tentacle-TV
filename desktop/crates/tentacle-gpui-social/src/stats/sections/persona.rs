//! « Votre profil de spectateur » (`StatsPersona.tsx`) : le genre de prédilection, puis les traits
//! (oiseau de nuit, marathonien…) que le MOTEUR a retenus (`badges`, déjà mis en forme), chacun
//! avec le chiffre qui le justifie. Trop peu de données : la section se réduit au genre, ou
//! disparaît. Écart : quelques signes de la référence manquent au kit (aube, cœur du calendrier,
//! flamme, clap, masques, casque) — des signes voisins à la place.
use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use tentacle_client::StatsPage;
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// `BADGE_ICONS`, au plus près de ce que le kit dessine.
fn glyph(key: &str) -> Icon {
    match key {
        "nightOwl" => Icon::Moon,
        "earlyBird" => Icon::Sun,
        "weekend" => Icon::CalendarBlank,
        "binger" => Icon::Lightning,
        "regular" => Icon::Repeat,
        "cinephile" => Icon::FilmSlate,
        "seriesAddict" => Icon::Television,
        "animeFan" => Icon::Sparkle,
        "loyal" => Icon::Heart,
        "explorer" => Icon::Compass,
        "vintage" => Icon::Hourglass,
        "worldly" => Icon::Globe,
        _ => Icon::Star,
    }
}

fn item(glyph: Icon, title: String, detail: String) -> Div {
    let p = theme::palette();
    div()
        .min_w(px(200.0))
        .flex_1()
        .flex()
        .gap(px(12.0))
        .child(
            div()
                .size(px(36.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_XL)
                .bg(p.fill_soft)
                .child(icon(glyph, px(18.0), p.accent)),
        )
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(20.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(13.0))
                        .line_height(px(17.0))
                        .text_color(p.text_secondary)
                        .child(detail),
                ),
        )
}

/// Les traits ; `None` : rien à dire.
pub fn persona(stats: &StatsPage) -> Option<Div> {
    let mut items = Vec::new();
    if let Some(genre) = stats.genres.first() {
        items.push(item(
            Icon::Star,
            genre.label.clone(),
            format!(
                "{} · {}",
                t!("stats:favoriteGenre"),
                t!("stats:favoriteGenreDetail", share = genre.percent.clone())
            ),
        ));
    }
    for badge in &stats.badges {
        let detail = i18n::tr_with(
            &format!("stats:badgeDetail_{}", badge.key),
            &[
                ("share", badge.share.clone()),
                ("count", badge.count.to_string()),
                ("label", badge.label.clone()),
                ("duration", badge.duration.clone()),
            ],
        );
        items.push(item(
            glyph(badge.key),
            t!(&format!("stats:badge_{}", badge.key)),
            detail,
        ));
    }
    (!items.is_empty()).then(|| div().flex().flex_wrap().gap_x(px(24.0)).gap_y(px(20.0)).children(items))
}
