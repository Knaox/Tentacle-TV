//! Les sections de la page (`StatsOverview.tsx`, `StatsSection.tsx`, `HBarList.tsx`) : la vue
//! d'ensemble (grand chiffre, période, source, compteurs), les genres en barres, les séries et les
//! films avec leurs durées. Tout est déjà écrit par le moteur ; ici, la mise en page.
use gpui::{AnyElement, Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px, relative};
use tentacle_client::{StatsPage, StatsShareRow, StatsTitleRow};
use tentacle_gpui_kit::{Icon, icon, t, theme};

mod about;
mod activity;
mod distributions;
mod languages;
mod lists;
mod people;
mod period_empty;
mod persona;
mod records;
mod rhythm;
mod taste;
use lists::{genres, titles};

fn card() -> Div {
    let p = theme::palette();
    div()
        .overflow_hidden()
        .rounded(theme::RADIUS_2XL)
        .bg(p.surface_1)
        .border_1()
        .border_color(p.border_subtle)
}

fn overview(stats: &StatsPage, raw: &serde_json::Value, period: &str, pending: bool, periods: AnyElement) -> Div {
    let p = theme::palette();
    let unit = if stats.hero.unit == "hours" {
        "stats:unitHours"
    } else {
        "stats:unitMinutes"
    };
    let lead = div()
        .min_w_0()
        .opacity(if pending { 0.6 } else { 1.0 })
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(t!(&format!("stats:heroLead_{period}"))),
        )
        .child(
            div()
                .mt(px(6.0))
                .flex()
                .items_end()
                .gap(px(10.0))
                .child(
                    div()
                        .text_size(px(64.0))
                        .line_height(px(64.0))
                        .font_weight(FontWeight::EXTRA_BOLD)
                        .text_color(p.text_primary)
                        .child(stats.hero.value.clone()),
                )
                .child(
                    div()
                        // `items-baseline` : l'unité (24 / 32) finit 2 au-dessus du chiffre (64 / 64).
                        .pb(px(2.0))
                        .text_size(px(24.0))
                        .line_height(px(32.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_secondary)
                        .child(t!(unit, count = stats.hero.count)),
                ),
        )
        .child(
            div()
                .mt(px(12.0))
                .flex()
                .items_start()
                .gap(px(6.0))
                .text_size(px(12.0))
                .line_height(px(16.5))
                .text_color(p.text_tertiary)
                .child(div().mt(px(1.0)).child(icon(Icon::Info, px(13.0), p.text_tertiary)))
                .child(source(raw)),
        )
        .when(little_history(raw), |lead| {
            lead.child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_secondary)
                    .child(t!("stats:littleHistory")),
            )
        });
    let counters = [
        (stats.movies.clone(), t!("stats:kpiMovies", count = stats.counts.movies)),
        (
            stats.episodes.clone(),
            t!("stats:kpiEpisodes", count = stats.counts.episodes),
        ),
        (stats.series.clone(), t!("stats:kpiSeries", count = stats.counts.series)),
        (
            stats.active_days.clone(),
            t!("stats:kpiDays", count = stats.counts.active_days),
        ),
    ];
    let mut row = div()
        .flex()
        .gap(px(1.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .bg(p.border_subtle)
        .opacity(if pending { 0.6 } else { 1.0 });
    for (value, label) in counters {
        row = row.child(
            div()
                .flex_1()
                .bg(p.surface_1)
                .px(px(24.0))
                .py(px(16.0))
                .child(
                    div()
                        .text_size(px(24.0))
                        .line_height(px(24.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child(value),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_tertiary)
                        .child(label),
                ),
        );
    }
    let card = card().child(
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(20.0))
            .p(px(24.0))
            .child(lead)
            .child(periods),
    );
    if stats.empty { card } else { card.child(row) }
}

/// La source du chiffre (`sourceMixed`, `sourceMeasured`, `sourceEstimated`), la date de début de la
/// mesure en court (« 13 nov. 2026 »).
fn source(raw: &serde_json::Value) -> String {
    let totals = &raw["totals"];
    let measured = totals["measuredSeconds"].as_f64().unwrap_or(0.0);
    let estimated = totals["estimatedSeconds"].as_f64().unwrap_or(0.0);
    let since = raw["measuredSince"].as_str().map(short_day).unwrap_or_default();
    if measured > 0.0 && estimated > 0.0 {
        t!("stats:sourceMixed", date = since)
    } else if measured > 0.0 {
        t!("stats:sourceMeasured", date = since)
    } else {
        t!("stats:sourceEstimated")
    }
}

/// Moins de deux heures vues : « Encore quelques séances… » (`LITTLE_HISTORY_SECONDS`).
fn little_history(raw: &serde_json::Value) -> bool {
    let seconds = raw["totals"]["seconds"].as_f64().unwrap_or(0.0);
    seconds > 0.0 && seconds < 7200.0
}

/// `2026-11-13…` → « 13 nov. 2026 » / « Nov 13, 2026 » (`isoDay(…, true)`).
pub(super) fn short_day(iso: &str) -> String {
    let mut parts = iso.get(..10).unwrap_or("").split('-');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return String::new();
    };
    let month: usize = month.parse().unwrap_or(1);
    let day: u32 = day.parse().unwrap_or(1);
    const FR: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
    ];
    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    match tentacle_gpui_kit::i18n::current_lang() {
        tentacle_gpui_kit::i18n::Lang::Fr => format!("{day} {} {year}", FR[month.clamp(1, 12) - 1]),
        _ => format!("{} {day}, {year}", EN[month.clamp(1, 12) - 1]),
    }
}

/// Une section titrée (`StatsSection`).
fn section(title: String, content: Div) -> Div {
    let p = theme::palette();
    card()
        .p(px(24.0))
        .child(
            div()
                .mb(px(16.0))
                .text_size(px(18.0))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_primary)
                .child(title),
        )
        .child(content)
}

pub fn body(
    stats: &StatsPage,
    raw: &serde_json::Value,
    period: &str,
    pending: bool,
    periods: AnyElement,
    show_all: AnyElement,
    about_section: AnyElement,
) -> Div {
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(overview(stats, raw, period, pending, periods));
    if stats.empty {
        // `StatsPeriodEmpty` : la tuile du calendrier, le titre, la phrase, « Voir depuis le début » —
        // puis, comme toute période, « Ce que vous aimez », le potentiel et « À propos » (REC-25).
        return body
            .child(period_empty::period_empty(show_all))
            .child(taste::taste(stats, raw))
            .children(taste::potential(stats, raw))
            .child(about_section);
    }
    // L'ordre de CEF (`StatsBody`) : persona, activité, rythme et écrans côte à côte, les paires
    // (genres, mélange), films, séries, personnes, records.
    if let Some(traits) = persona::persona(stats) {
        body = body.child(section(t!("stats:personaTitle"), traits));
    }
    if let Some(chart) = activity::activity(raw) {
        body = body.child(section(t!("stats:activityTitle"), chart));
    }
    let side = |element: Div, grow: f32| element.flex_grow(grow).flex_basis(gpui::relative(0.0)).min_w_0();
    let devices = distributions::devices(raw);
    if let Some(grid) = rhythm::rhythm(raw) {
        let rhythm = section(t!("stats:rhythmTitle"), grid);
        body = body.child(match devices {
            Some(list) => div()
                .flex()
                .items_start()
                .gap(px(20.0))
                .child(side(rhythm, 2.0))
                .child(side(section(t!("stats:devicesTitle"), list), 1.0)),
            None => rhythm,
        });
    }
    let mut pairs: Vec<Div> = Vec::new();
    if !stats.genres.is_empty() {
        pairs.push(section(t!("stats:genresTitle"), genres(&stats.genres)));
    }
    if let Some(card) = distributions::mix(raw) {
        pairs.push(section(t!("stats:splitTitle"), card));
    }
    if let Some(card) = languages::origins(raw) {
        pairs.push(section(t!("stats:originsTitle"), card));
    }
    if let Some(card) = languages::listening(raw) {
        pairs.push(section(t!("stats:listeningTitle"), card));
    }
    // Deux cartes par rangée (`StatsPairs`) ; la dernière, seule, prend toute la largeur.
    let mut pairs = pairs.into_iter();
    while let Some(first) = pairs.next() {
        let row = div().flex().items_start().gap(px(20.0)).child(side(first, 1.0));
        body = body.child(match pairs.next() {
            Some(second) => row.child(side(second, 1.0)),
            None => row,
        });
    }
    if !stats.movie_list.is_empty() {
        body = body.child(section(t!("stats:moviesTitle"), titles(&stats.movie_list, false)));
    }
    if !stats.top_series.is_empty() {
        body = body.child(section(t!("stats:seriesTitle"), titles(&stats.top_series, true)));
    }
    if let Some(faces) = people::people(raw) {
        body = body.child(section(t!("stats:peopleTitle"), faces));
    }
    if let Some(grid) = records::records(raw) {
        body = body.child(section(t!("stats:recordsTitle"), grid));
    }
    body.child(taste::taste(stats, raw))
        .children(taste::potential(stats, raw))
        .child(about_section)
}

pub use about::about;
