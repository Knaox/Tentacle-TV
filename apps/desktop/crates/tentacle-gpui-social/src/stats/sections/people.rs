//! Les VISAGES (`PeopleSection`, `PeopleRail.tsx`) : les acteurs, puis les réalisateurs les plus
//! retrouvés — portrait rond (TMDB `w185`, l'initiale sans portrait), nom sur deux lignes, nombre de
//! titres puis temps passé. Un clic lance la recherche de son nom (`/search?q=…`).
//! Écart : la rangée ne défile pas à l'horizontale (elle passe à la ligne).
use gpui::{
    App, Div, FontWeight, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div, px,
};
use serde_json::Value;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{route, t, theme};

use super::records::duration;

const TMDB_PROFILE: &str = "https://image.tmdb.org/t/p/w185";

fn face(person: &Value, index: usize, role: &str) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let name = person["name"].as_str().unwrap_or("").to_owned();
    let titles = person["titles"].as_f64().unwrap_or(0.0);
    let caption = format!(
        "{} · {}",
        t!("stats:personTitles", count = titles),
        duration(person["seconds"].as_f64().unwrap_or(0.0))
    );
    let portrait = person["profilePath"]
        .as_str()
        .filter(|path| !path.is_empty())
        .map(|path| {
            ImageBox::new(
                SharedString::from(format!("stats-person-{role}-{index}")),
                Some(format!("{TMDB_PROFILE}{path}")),
            )
            .display_size(gpui::size(px(80.0), px(80.0)))
            .rounded(px(40.0))
            .placeholder(Placeholder::None)
        });
    let initial = name.chars().next().map(String::from).unwrap_or_default();
    let query = name.clone();
    div()
        .id(SharedString::from(format!("stats-person-{role}-{index}")))
        .w(px(100.0))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .cursor_pointer()
        .child(
            div()
                .size(px(80.0))
                .rounded(theme::RADIUS_PILL)
                .overflow_hidden()
                .bg(p.fill_soft)
                .border_1()
                .border_color(p.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(24.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_quaternary)
                .when_portrait(portrait, initial),
        )
        .child(
            div()
                .mt(px(8.0))
                .text_center()
                .line_clamp(2)
                .text_size(px(12.0))
                .line_height(px(16.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(name),
        )
        .child(
            div()
                .mt(px(2.0))
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(11.0))
                .text_color(p.text_tertiary)
                .child(caption),
        )
        .on_click(move |_, _, cx: &mut App| {
            let target = format!("/search?q={}", encode(&query));
            route::navigate(target.as_str(), cx);
        })
}

/// `encodeURIComponent` pour un nom.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

trait Portrait {
    fn when_portrait(self, portrait: Option<ImageBox>, initial: String) -> Self;
}

impl Portrait for Div {
    fn when_portrait(self, portrait: Option<ImageBox>, initial: String) -> Self {
        match portrait {
            Some(image) => self.child(image),
            None => self.child(initial),
        }
    }
}

/// Acteurs et réalisateurs ; `None` : personne.
pub fn people(raw: &Value) -> Option<Div> {
    let p = theme::palette();
    let list = |key: &str| raw["people"][key].as_array().cloned().unwrap_or_default();
    let (actors, directors) = (list("actors"), list("directors"));
    if actors.is_empty() && directors.is_empty() {
        return None;
    }
    let rail = |title: String, people: &[Value], role: &str| {
        div()
            .child(
                div()
                    .mb(px(8.0))
                    .text_size(px(14.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child(title),
            )
            .child(
                div().flex().flex_wrap().gap(px(16.0)).children(
                    people
                        .iter()
                        .enumerate()
                        .map(|(index, person)| face(person, index, role)),
                ),
            )
    };
    let mut column = div().flex().flex_col().gap(px(20.0));
    if !actors.is_empty() {
        column = column.child(rail(t!("stats:actorsTitle"), &actors, "actor"));
    }
    if !directors.is_empty() {
        column = column.child(rail(t!("stats:directorsTitle"), &directors, "director"));
    }
    Some(column)
}
