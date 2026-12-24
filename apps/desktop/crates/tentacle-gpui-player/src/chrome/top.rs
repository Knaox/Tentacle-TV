//! Le HAUT de l'habillage (`.play .hd`) : le retour, un rond d'encre de 52, puis le titre en lettres
//! étroites (32) et la ligne qui le précise — « 2012, Ian Hubert » d'un film, « Saison 1, épisode 3,
//! Llamigos » d'un épisode. À droite, la marque « Lecture locale » d'un fichier lu sur l'appareil.

use gpui::{
    App, Div, Font, FontStyle, IntoElement, ParentElement, Pixels, SharedString, Stateful, Styled, TextRun, Window,
    div, px,
};
use serde_json::Value;
use tentacle_client::PlaybackWatchItem;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::title_logo::film_title;
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::buttons::{Tone, glyph, round};
use super::scrim::halo;
use super::tokens::{HEAD_GAP, ROUND, fg, fg_2, ink};

/// Le logo du film ou de la série, à la place de son nom : le corps du titre qu'il égale, et sa hauteur au plus.
/// Il porte des détails que des lettres n'ont pas : un peu plus grand qu'elles.
const LOGO: (f32, f32) = (46.0, 44.0);
/// Le titre : les 32 pixels de la maquette, et jamais plus large que ceci.
const TITLE_POINTS: f32 = 32.0;
const TITLE_WIDTH: f32 = 900.0;
/// La hauteur de sa ligne.
const TITLE_LINE: f32 = 33.6;

/// Ce que l'en-tête dit du titre en lecture.
#[derive(Clone, Debug, Default)]
pub struct Heading {
    /// Le film, ou la série d'un épisode.
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub logo: Option<String>,
}

impl Heading {
    pub fn of(watch: Option<&PlaybackWatchItem>) -> Self {
        Self {
            title: watch.map(|watch| watch.title.clone()).unwrap_or_default().into(),
            subtitle: watch.and_then(line_of).map(SharedString::from),
            logo: watch.and_then(|watch| watch.logo_url.clone()),
        }
    }
}

fn text<'a>(item: &'a Value, key: &str) -> Option<&'a str> {
    item.get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
}

/// La ligne sous le titre, d'après ce que le lecteur a déjà du titre.
fn line_of(watch: &PlaybackWatchItem) -> Option<String> {
    if watch.is_episode {
        episode_line(&watch.item).or_else(|| watch.episode_line.clone())
    } else {
        film_line(&watch.item)
    }
}

/// « Saison 1, épisode 3, Llamigos ». Un épisode hors saison, ou double, garde la ligne du moteur.
fn episode_line(item: &Value) -> Option<String> {
    let number = |key: &str| item.get(key).and_then(Value::as_i64).filter(|number| *number > 0);
    let (season, episode) = (number("ParentIndexNumber")?, number("IndexNumber")?);
    if number("IndexNumberEnd").is_some_and(|end| end > episode) {
        return None;
    }
    let place = t!("player:chrome.episodeLine", season = season, episode = episode);
    Some(match text(item, "Name") {
        Some(name) => format!("{place}, {name}"),
        None => place,
    })
}

/// « 2012, Ian Hubert » : l'année et qui l'a réalisé (deux noms au plus).
fn film_line(item: &Value) -> Option<String> {
    let year = item
        .get("ProductionYear")
        .and_then(Value::as_i64)
        .map(|year| year.to_string());
    let people = item.get("People").and_then(Value::as_array);
    let directors = people
        .into_iter()
        .flatten()
        .filter(|person| text(person, "Type") == Some("Director"))
        .filter_map(|person| text(person, "Name").map(str::to_owned))
        .take(2);
    let facts: Vec<String> = year.into_iter().chain(directors).collect();
    (!facts.is_empty()).then(|| facts.join(", "))
}

/// Le retour ; le geste se pose sur ce qu'il rend.
pub fn back(window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let arrow = glyph(Icon::ArrowLeftBold, Tone::Plain);
    round(window, cx, "back", arrow, Some(t!("player:back").into()), Tone::Plain)
}

/// La rangée du haut : haute comme le rond, quoi qu'elle porte d'autre.
pub fn lead() -> Div {
    div().flex().items_center().gap(HEAD_GAP).h(ROUND)
}

/// Le titre écrit : à sa taille tant qu'il tient dans `room`, sinon il rapetisse. Sa boîte se serre sur
/// lui — l'ombre douce du bloc suit les mots, elle ne traverse pas l'image.
fn written(name: SharedString, room: Pixels, window: &Window) -> impl IntoElement {
    let points = px(TITLE_POINTS);
    let shown = title(name.clone(), TitleSize::D3).points(points).color(fg());
    let shown = if width_of(&name, points, window) > room {
        shown.max_width(room)
    } else {
        shown
    };
    div()
        .relative()
        .max_w(room)
        .children(bench::probe("player.title-text"))
        .child(shown)
}

/// La largeur d'un texte dans la police des titres.
fn width_of(text: &SharedString, points: Pixels, window: &Window) -> Pixels {
    let run = TextRun {
        len: text.len(),
        font: Font {
            family: theme::title_family(points).into(),
            features: Default::default(),
            fallbacks: theme::title_fallbacks(),
            weight: theme::WEIGHT_BOLD,
            style: FontStyle::Normal,
        },
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window.text_system().layout_line(text, points, &[run], None).width
}

/// Le titre et sa ligne, sur leur ombre douce.
pub fn heading(heading: &Heading, window: &Window) -> impl IntoElement {
    let room = (window.viewport_size().width * 0.6).min(px(TITLE_WIDTH));
    let name = written(heading.title.clone(), room, window);
    let name = film_title("player", heading.title.clone(), heading.logo.as_deref(), name)
        .like(TitleSize::D3)
        .points(px(LOGO.0))
        .max_height(px(LOGO.1))
        .room(room);
    let mut column = div()
        .min_w_0()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(1.0))
        .rounded(px(26.0))
        // La ligne d'un titre écrit, quoi qu'on y pose : un logo plus haut monte, ce qui suit ne bouge pas.
        .child(div().h(px(TITLE_LINE)).flex().items_end().child(name));
    if !heading.title.is_empty() {
        column = column.shadow(halo());
    }
    if let Some(subtitle) = heading.subtitle.clone() {
        column = column.child(
            div()
                .max_w(room)
                .truncate()
                .text_size(px(15.0))
                .line_height(px(20.0))
                .text_color(fg_2())
                .child(subtitle),
        );
    }
    column
}

/// « Lecture locale » (L-3), d'un fichier GARDÉ sur l'appareil : une pastille d'encre, l'icône du disque
/// et le mot — jamais l'icône seule.
pub fn local_mark() -> Div {
    div()
        .relative()
        .children(bench::probe("player.local-mark"))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(7.0))
        .h(px(36.0))
        .px(px(14.0))
        .rounded_full()
        .bg(ink())
        .text_size(px(13.0))
        .line_height(px(18.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(fg_2())
        .child(icon(Icon::HardDrive, px(16.0), fg_2()))
        .child(t!("player:localPlayback"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_film_says_its_year_and_who_made_it() {
        let people = json!([
            { "Name": "Derek de Lint", "Type": "Actor" },
            { "Name": "Ian Hubert", "Type": "Director" },
        ]);
        assert_eq!(
            film_line(&json!({ "ProductionYear": 2012, "People": people })).as_deref(),
            Some("2012, Ian Hubert")
        );
        assert_eq!(film_line(&json!({ "ProductionYear": 1950 })).as_deref(), Some("1950"));
        assert_eq!(
            film_line(&json!({ "People": [{ "Name": " ", "Type": "Director" }] })),
            None
        );
    }

    #[test]
    fn an_episode_out_of_a_season_or_double_keeps_the_line_of_the_engine() {
        assert_eq!(
            episode_line(&json!({ "ParentIndexNumber": 0, "IndexNumber": 2, "Name": "Making-of" })),
            None
        );
        assert_eq!(
            episode_line(&json!({ "ParentIndexNumber": 1, "IndexNumber": 2, "IndexNumberEnd": 3 })),
            None
        );
        assert_eq!(episode_line(&json!({ "Name": "Sans numéro" })), None);
        let line = episode_line(&json!({ "ParentIndexNumber": 1, "IndexNumber": 3, "Name": "Llamigos" }));
        assert!(line.is_some_and(|line| line.ends_with(", Llamigos")));
    }
}
