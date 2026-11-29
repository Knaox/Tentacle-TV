//! Les LIGNES d'infos du bandeau de la mini-carte — `PreviewInfoLines` du web : les faits (année,
//! classification, note, durée, saisons, qualité), l'épisode, les genres, l'avancement. Les faits
//! viennent du moteur (`PreviewLine`).
use gpui::{Div, Rgba, div, prelude::*, px};
use tentacle_client::{PreviewFacts, PreviewLine, PreviewProgress};

use super::metrics::MiniMetrics;
use crate::cards::markers::ON_MEDIA_ACCENT;
use crate::theme::{self, WEIGHT_650, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use crate::{Icon, i18n, icon};

fn white(alpha: f32) -> Rgba {
    theme::hex_alpha(0xFFFFFF, alpha)
}

/// Le point entre deux faits (`.card-preview-dot`).
fn dot(m: &MiniMetrics) -> Div {
    div()
        .flex_none()
        .size(px(3.5))
        .mx(px(m.text * 0.55))
        .rounded(theme::RADIUS_PILL)
        .bg(white(0.32))
}

/// Une ligne du bandeau : ses morceaux séparés par un point, sur une seule ligne coupée.
fn line(m: &MiniMetrics, parts: Vec<Div>) -> Div {
    let mut row = div()
        .flex()
        .items_center()
        .w_full()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(m.text))
        .line_height(px(m.line_height()))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(white(0.92));
    for (index, part) in parts.into_iter().enumerate() {
        if index > 0 {
            row = row.child(dot(m));
        }
        row = row.child(part.flex_none());
    }
    row
}

fn facts_line(m: &MiniMetrics, facts: &PreviewFacts) -> Option<Div> {
    let mut parts: Vec<Div> = Vec::new();
    if let Some(year) = facts.year {
        parts.push(div().font_weight(WEIGHT_SEMIBOLD).child(year.to_string()));
    }
    if let Some(rating) = &facts.rating {
        // `.card-preview-rating` : un cartouche fin, en petites capitales espacées.
        parts.push(
            div()
                .px(px(m.text * 0.8 * 0.42))
                .border_1()
                .border_color(white(0.32))
                .rounded(px(4.0))
                .text_size(px(m.text * 0.8))
                .line_height(px(m.text * 0.8 * 1.35))
                .font_weight(WEIGHT_BOLD)
                .text_color(white(0.8))
                .child(rating.clone()),
        );
    }
    if let Some(score) = &facts.community {
        parts.push(
            div()
                .flex()
                .items_center()
                .gap(px(m.text * 0.28))
                .font_weight(WEIGHT_SEMIBOLD)
                .child(icon(Icon::StarFill, px(m.text * 0.92), white(0.92)))
                .child(score.clone()),
        );
    }
    if let Some(runtime) = &facts.runtime {
        parts.push(div().child(runtime.clone()));
    }
    if let Some(seasons) = facts.seasons {
        parts.push(div().child(i18n::tr_with("common:seasonsCount", &[("count", seasons.to_string())])));
    }
    if !facts.quality.is_empty() {
        let badges = facts.quality.iter().map(|badge| {
            div()
                .text_size(px(m.text * 0.8))
                .font_weight(WEIGHT_650)
                .text_color(if badge.accent { ON_MEDIA_ACCENT } else { white(0.6) })
                .child(badge.short)
        });
        parts.push(div().flex().items_center().gap(px(m.text * 0.8 * 0.6)).children(badges));
    }
    (!parts.is_empty()).then(|| line(m, parts))
}

fn progress_line(m: &MiniMetrics, progress: &PreviewProgress) -> Div {
    let time = match (&progress.watched, &progress.total) {
        (Some(watched), Some(total)) => i18n::tr_with(
            "trailerPreview:progressTime",
            &[("watched", watched.clone()), ("total", total.clone())],
        ),
        _ => i18n::tr_with(
            "trailerPreview:progressMinutes",
            &[
                ("watched", progress.watched_minutes.to_string()),
                ("total", progress.total_minutes.to_string()),
            ],
        ),
    };
    let ratio = (progress.percent.clamp(2.0, 100.0) / 100.0) as f32;
    div()
        .flex()
        .items_center()
        .w_full()
        .gap(px(m.text * 0.75))
        .text_size(px(m.text))
        .line_height(px(m.line_height()))
        .font_weight(WEIGHT_MEDIUM)
        .child(
            div()
                .flex_1()
                .h(px(3.0))
                .rounded(theme::RADIUS_PILL)
                .overflow_hidden()
                .bg(white(0.16))
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(ratio))
                        .rounded(theme::RADIUS_PILL)
                        .bg(theme::gauge_gradient()),
                ),
        )
        .child(div().flex_none().text_color(white(0.6)).child(time))
}

/// Une ligne d'infos du moteur, dessinée.
pub fn info_line(m: &MiniMetrics, content: &PreviewLine) -> Option<Div> {
    match content {
        PreviewLine::Episode { code, title } => {
            let mut parts = vec![div().font_weight(WEIGHT_650).child(code.clone())];
            parts.extend(title.clone().map(|title| div().child(title)));
            Some(line(m, parts))
        }
        PreviewLine::Facts(facts) => facts_line(m, facts),
        PreviewLine::Genres(genres) => (!genres.is_empty()).then(|| {
            let parts = genres.iter().map(|genre| div().child(genre.clone())).collect();
            // `.card-preview-genres` : à 60 %, graisse 450 (rendue 400 : la police n'a pas 450).
            line(m, parts).text_color(white(0.6)).font_weight(theme::WEIGHT_NORMAL)
        }),
        PreviewLine::Progress(progress) => Some(progress_line(m, progress)),
    }
}

/// La note publique d'un titre, une décimale, à la façon de la langue (« 6,3 » en français).
fn vote_text(vote: f64) -> String {
    let text = format!("{vote:.1}");
    match i18n::current_lang() {
        i18n::Lang::Fr => text.replace('.', ","),
        i18n::Lang::En => text,
    }
}

/// Les faits d'un titre HORS bibliothèque — `PreviewPanel.tsx` de l'extension : « année • Film/Série •
/// ★ note publique », l'étoile à la teinte claire de la marque (`.vgp-star`). `kind` : `None` pour
/// l'année seule (`ExternalResultCard` du cœur : `meta` = l'année).
pub(super) fn title_facts(m: &MiniMetrics, year: Option<&str>, kind: Option<bool>, vote: Option<f64>) -> Div {
    let mut parts: Vec<Div> = year.map(|year| div().child(year.to_owned())).into_iter().collect();
    if let Some(series) = kind {
        parts.push(div().child(i18n::tr(if series { "common:series" } else { "common:movie" })));
    }
    if let Some(vote) = vote.filter(|vote| *vote > 0.0) {
        let star = theme::palette_of(theme::ThemeMode::Dark).brand_light;
        parts.push(
            div()
                .flex()
                .items_center()
                .gap(px(m.text * 0.28))
                .child(icon(Icon::StarFill, px(m.text * 0.95), star))
                .child(vote_text(vote)),
        );
    }
    line(m, parts)
}

/// La ligne d'état (« Demandé », « Il manque 1 saison ») : à 60 %, graisse 450 (`data-line=last`).
pub(super) fn state_line(m: &MiniMetrics, text: &str) -> Div {
    line(m, vec![div().truncate().child(text.to_owned())])
        .text_color(white(0.6))
        .font_weight(theme::WEIGHT_NORMAL)
}
