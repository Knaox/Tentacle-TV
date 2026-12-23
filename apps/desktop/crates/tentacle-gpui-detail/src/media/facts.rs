//! LA LIGNE DE FAITS (`.meta`) : l'année, la durée, les saisons, les genres (cliquables), les étiquettes
//! de qualité, de langues et de classement, puis la note du public.
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::components::{Tone, tag, tip};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use super::MediaPage;
use super::stage::Lines;

/// « 2 h 16 », « 12 min ». PUR.
pub fn duration(minutes: f64) -> String {
    let minutes = minutes.max(1.0) as u32;
    if minutes >= 60 {
        format!("{} h {:02}", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    }
}

/// « 3:18 », « 1:02:03 ». PUR.
pub fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0).round() as u64;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Une note : « 6,1 » en français, « 6.1 » ailleurs.
pub fn score(value: f64) -> String {
    let text = format!("{value:.1}");
    if i18n::current_lang() == i18n::Lang::Fr {
        text.replace('.', ",")
    } else {
        text
    }
}

/// Un mot dans une adresse : ce qui la couperait est échappé.
pub fn query_escape(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            b' ' => "+".to_owned(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

/// L'année d'un titre ; une série finie, ses deux années.
fn years(view: &FicheView) -> Option<String> {
    let from = view.year?;
    match view.end_year.filter(|to| view.kind == "Series" && *to > from) {
        Some(to) => Some(t!("mueDetail:years", from = from, to = to)),
        None => Some(format!("{from}")),
    }
}

/// « 1 saison, 3 épisodes » ; les épisodes se savent avec les saisons.
fn extent(page: &MediaPage, view: &FicheView) -> Option<String> {
    let seasons = view.season_count.filter(|_| view.kind == "Series")?;
    let mut text = t!("common:seasonsCount", count = seasons);
    let episodes: f64 = (page.seasons.seasons.get().into_iter().flatten())
        .filter_map(|season| season.episode_count)
        .sum();
    if episodes > 0.0 {
        text = format!("{text}, {}", t!("downloads:episodesCount", count = episodes));
    }
    Some(text)
}

/// Les genres (cinq au plus), chacun vers son parcours dans la recherche ; hors ligne, du texte seul.
fn genres(view: &FicheView, linked: bool) -> Option<Div> {
    let p = theme::palette();
    let last = view.genres.len().min(5).checked_sub(1)?;
    let names = view.genres.iter().take(5).enumerate().map(|(index, genre)| {
        let address = format!("/search?genre={}", query_escape(genre));
        let comma = if index < last { "," } else { "" };
        div()
            .id(SharedString::from(format!("detail.genre.{index}")))
            .child(format!("{genre}{comma}"))
            .when(linked, |genre| {
                genre
                    .cursor_pointer()
                    .hover(move |style| style.text_color(p.accent))
                    .on_click(move |_, _, cx| route::navigate(address.as_str(), cx))
            })
    });
    Some(div().flex().flex_wrap().gap_x(px(4.0)).children(names))
}

pub fn meta(page: &MediaPage, view: &FicheView, lines: &mut Lines, cx: &mut Context<MediaPage>) -> Option<AnyElement> {
    let p = theme::palette();
    let status = view.status.as_deref().filter(|_| view.kind == "Series").map(|status| {
        i18n::tr(if status == "Continuing" {
            "common:ongoing"
        } else {
            "common:ended"
        })
    });
    let facts = [
        years(view),
        view.runtime_minutes
            .filter(|_| view.kind != "Series" && view.kind != "BoxSet")
            .map(duration),
        extent(page, view),
    ];
    let mut tags: Vec<AnyElement> = (view.meta.chips.iter())
        .map(|chip| tag(chip.text.clone(), Tone::Neutral).into_any_element())
        .collect();
    tags.extend(view.meta.languages.as_ref().map(|languages| {
        div()
            .id("detail.languages")
            .tooltip(tip(languages.full.clone()))
            .child(tag(languages.text.clone(), Tone::Neutral))
            .into_any_element()
    }));
    tags.extend((view.official_rating.clone()).map(|rating| tag(rating, Tone::Neutral).into_any_element()));
    tags.extend(status.map(|status| tag(status, Tone::Neutral).into_any_element()));
    let public = view.community_rating.map(|value| {
        div()
            .id("detail.communityScore")
            .tooltip(tip(i18n::tr("media:detailCommunityScore")))
            .flex()
            .items_center()
            .gap(px(5.0))
            .text_color(p.text_primary)
            .font_weight(WEIGHT_BOLD)
            .child(icon(Icon::StarFill, px(19.0), p.text_primary))
            .child(score(value))
    });
    let facts: Vec<Div> = facts.into_iter().flatten().map(|fact| div().child(fact)).collect();
    if facts.is_empty() && tags.is_empty() && public.is_none() && view.genres.is_empty() {
        return None;
    }
    let row = div()
        .mt(px(20.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(14.0))
        .gap_y(px(8.0))
        .text_size(px(15.0))
        .line_height(px(22.5))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_secondary)
        .children(facts)
        .children(genres(view, !super::state::offline(cx)))
        .children(tags)
        .children(public);
    Some(lines.rise("detail-metadata", row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duration_and_an_instant_are_written_short() {
        assert_eq!(
            (duration(136.0), duration(12.4), duration(0.2)),
            ("2 h 16".into(), "12 min".into(), "1 min".into())
        );
        assert_eq!(
            (clock(198.0), clock(3723.0), clock(-4.0)),
            ("3:18".into(), "1:02:03".into(), "0:00".into())
        );
        assert_eq!(score(6.1), "6,1");
    }

    #[test]
    fn a_genre_in_an_address() {
        assert_eq!(query_escape("Science-Fiction"), "Science-Fiction");
        assert_eq!(query_escape("Action & Aventure"), "Action+%26+Aventure");
        assert_eq!(query_escape("Comédie"), "Com%C3%A9die");
    }
}
