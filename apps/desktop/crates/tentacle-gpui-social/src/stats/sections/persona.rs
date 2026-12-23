//! LES BADGES : le genre de prédilection, puis les traits que le MOTEUR a retenus (oiseau de nuit,
//! éclectique…), chacun en grand, avec le chiffre qui le justifie.
use gpui::{IntoElement, ParentElement, Pixels, Styled, div, px};
use tentacle_client::StatsPage;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{i18n, t, theme};

use super::super::look::{pan, pan_room, rows};

fn badge(name: String, detail: String, wide: Pixels) -> gpui::AnyElement {
    pan()
        .child(title(name, TitleSize::D2).max_width(wide))
        .child(
            div()
                .mt(px(8.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(theme::palette().text_secondary)
                .child(detail),
        )
        .into_any_element()
}

/// Les badges ; `None` : rien à dire.
pub fn persona(stats: &StatsPage, per_row: u16, room: Pixels) -> Option<impl IntoElement> {
    let wide = pan_room(room, per_row);
    let mut badges = Vec::new();
    if let Some(genre) = stats.genres.first() {
        let share = t!("stats:favoriteGenreDetail", share = genre.percent.clone());
        badges.push(badge(
            genre.label.clone(),
            format!("{}, {share}", t!("stats:favoriteGenre")),
            wide,
        ));
    }
    for one in &stats.badges {
        let detail = i18n::tr_with(
            &format!("stats:badgeDetail_{}", one.key),
            &[
                ("share", one.share.clone()),
                ("count", one.count.to_string()),
                ("label", one.label.clone()),
                ("duration", one.duration.clone()),
            ],
        );
        badges.push(badge(t!(&format!("stats:badge_{}", one.key)), detail, wide));
    }
    (!badges.is_empty()).then(|| rows(badges, per_row))
}
