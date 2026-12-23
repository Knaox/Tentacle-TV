//! LES BADGES : le genre de prédilection, puis les traits que le MOTEUR a retenus (oiseau de nuit,
//! éclectique…), chacun en grand, avec le chiffre qui le justifie.
use gpui::{IntoElement, ParentElement, Styled, div, px};
use tentacle_client::StatsPage;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{i18n, t, theme};

use super::super::look::{pan, rows};

fn badge(name: String, detail: String) -> gpui::AnyElement {
    pan()
        .child(title(name, TitleSize::D2).max_width(px(300.0)))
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
pub fn persona(stats: &StatsPage, per_row: u16) -> Option<impl IntoElement> {
    let mut badges = Vec::new();
    if let Some(genre) = stats.genres.first() {
        let share = t!("stats:favoriteGenreDetail", share = genre.percent.clone());
        badges.push(badge(
            genre.label.clone(),
            format!("{}, {share}", t!("stats:favoriteGenre")),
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
        badges.push(badge(t!(&format!("stats:badge_{}", one.key)), detail));
    }
    (!badges.is_empty()).then(|| rows(badges, per_row))
}
