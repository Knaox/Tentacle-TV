//! LE GÉNÉRIQUE, composé comme sur une affiche (`.bill`) : « un film de … avec … musique … ». Chaque nom
//! mène à la personne. La distribution entière — rôles, métiers, photos — se déplie dessous.
use gpui::{AnyElement, Context, Div, SharedString, Window, div, prelude::*, px};
use tentacle_client::{CastCredit, FicheView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_LIGHT};
use tentacle_gpui_kit::{Icon, bench, comeback, i18n, route};

use super::cast::{self, person_path};
use super::facts::query_escape;
use super::section::framed;
use super::{MediaPage, state};

/// Autant de noms au plus derrière chaque mention.
const MAKERS: usize = 3;
const ACTORS: usize = 8;

/// Une mention : ce qu'elle dit, et qui.
#[derive(Clone, Debug, PartialEq)]
struct Credit {
    key: &'static str,
    names: Vec<(String, String)>,
}

fn role<'a>(crew: &'a [CastCredit], wanted: &str) -> Vec<&'a CastCredit> {
    (crew.iter())
        .filter(|credit| credit.crew_roles.iter().any(|role| role == wanted))
        .collect()
}

/// Ce que l'affiche mentionne, dans son ordre. PUR.
fn credits(view: &FicheView) -> Vec<Credit> {
    let (crew, actors) = (&view.cast.crew, &view.cast.actors);
    let series = view.kind == "Series";
    let mut credits = Vec::new();
    let mut push = |key, people: Vec<&CastCredit>, most: usize| {
        let names: Vec<_> = (people.into_iter().take(most))
            .map(|credit| (credit.name.clone(), person_path(credit)))
            .collect();
        if !names.is_empty() {
            credits.push(Credit { key, names });
        }
    };
    let directors = role(crew, "Director");
    let creators = role(crew, "Creator");
    let by = if series && !creators.is_empty() {
        creators
    } else {
        directors
    };
    let unsigned = by.is_empty();
    let mention = match view.kind.as_str() {
        "Series" => "mueDetail:billSeries",
        "Episode" => "mueDetail:billEpisode",
        _ => "mueDetail:billFilm",
    };
    push(mention, by, MAKERS);
    if unsigned {
        push("mueDetail:billWriting", role(crew, "Writer"), MAKERS);
    }
    push("mueDetail:billCast", actors.iter().collect(), ACTORS);
    push("mueDetail:billMusic", role(crew, "Composer"), 2);
    // Une série dit qui la produit : son studio.
    if let Some(studio) = view.studios.first().filter(|_| series) {
        credits.push(Credit {
            key: "mueDetail:billProducer",
            names: vec![(studio.clone(), format!("/search?studio={}", query_escape(studio)))],
        });
    }
    credits
}

/// Les mots de l'affiche, centrés, coupés entre deux noms.
fn poster_words(credits: &[Credit], linked: bool, window: &Window) -> Div {
    let p = theme::palette();
    let size = (f32::from(window.viewport_size().width) * 0.031).clamp(26.0, 46.0);
    let line = size * 1.12;
    let mut words: Vec<AnyElement> = Vec::new();
    for (index, credit) in credits.iter().enumerate() {
        let small = size * 0.52;
        words.push(
            div()
                .flex_none()
                .ml(px(if index == 0 { 0.0 } else { small * 0.6 }))
                .mr(px(small * 0.3))
                .pb(px(size * 0.16))
                .text_size(px(small))
                .line_height(px(small * 1.12))
                .font_weight(WEIGHT_LIGHT)
                .text_color(p.text_tertiary)
                .child(i18n::tr(credit.key))
                .into_any_element(),
        );
        for (rank, (name, path)) in credit.names.iter().enumerate() {
            let (id, path) = (SharedString::from(format!("detail.bill.{index}.{rank}")), path.clone());
            let said = SharedString::from(name.clone());
            let word = div()
                .id(id.clone())
                .relative()
                .children(bench::probe(id))
                .max_w_full()
                .truncate()
                .mx(px(size * 0.23))
                .child(theme::title_text(name.clone()));
            // Hors ligne, la page d'une personne n'existe pas : du texte.
            let word = if linked {
                route::aimed(word, path.clone())
                    .cursor_pointer()
                    .hover(move |style| style.text_color(p.accent))
                    .on_click(move |_, _, cx| cast::open_person(&path, &said, cx))
            } else {
                word
            };
            words.push(word.into_any_element());
        }
    }
    div()
        .w_full()
        .max_w(px(1000.0))
        .flex()
        .flex_wrap()
        .items_end()
        .justify_center()
        .font_family(theme::title_family(px(size)))
        .font_weight(WEIGHT_BOLD)
        .text_size(px(size))
        .line_height(px(line))
        .text_color(p.text_primary)
        .children(words)
}

/// La section ; rien sans générique.
pub fn section(page: &MediaPage, view: &FicheView, window: &Window, cx: &mut Context<MediaPage>) -> Option<Div> {
    let credits = credits(view);
    let whole = !view.cast.crew.is_empty() || !view.cast.actors.is_empty();
    if credits.is_empty() && !whole {
        return None;
    }
    let open = page.cast_open;
    let toggle = whole.then(|| {
        let key = if open {
            "mueDetail:hideCast"
        } else {
            "mueDetail:wholeCast"
        };
        Button::new("detail.cast-toggle", i18n::tr(key))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .icon(if open { Icon::CaretUp } else { Icon::CaretDown })
            .on_click(cx.listener(|page, _, _, cx| {
                page.cast_open = !page.cast_open;
                comeback::keep("cast", page.cast_open, cx);
                cx.notify();
            }))
    });
    Some(
        div()
            .w_full()
            .pt(px(26.0))
            .flex()
            .flex_col()
            .gap(px(26.0))
            .child(framed(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(24.0))
                    .child(poster_words(&credits, !state::offline(cx), window))
                    .children(toggle),
            ))
            .children(open.then(|| cast::row(page, view, cx))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(value: serde_json::Value) -> FicheView {
        serde_json::from_value(value).expect("une fiche")
    }

    fn bare(kind: &str) -> serde_json::Value {
        serde_json::json!({
            "id": "a", "kind": kind, "name": "A", "genres": [], "studios": [], "posterWide": false,
            "people": [], "cast": { "crew": [], "actors": [] },
            "userData": { "played": false, "favorite": false, "watchlist": false, "progressPercent": 0.0, "resumeAt": null }
        })
    }

    fn person(name: &str, roles: &[&str]) -> serde_json::Value {
        serde_json::json!({ "id": name, "name": name, "initials": "X", "imageUrl": null,
            "linkRole": roles.first().copied().unwrap_or("Actor"), "crewRoles": roles, "character": null })
    }

    #[test]
    fn a_film_names_who_made_it_and_eight_actors_at_most() {
        let mut film = bare("Movie");
        film["cast"]["crew"] = serde_json::json!([
            person("R", &["Director"]),
            person("M", &["Composer"]),
            person("W", &["Writer"])
        ]);
        film["cast"]["actors"] = (0..12).map(|n| person(&format!("A{n}"), &[])).collect();
        let found = credits(&view(film));
        assert_eq!(
            found.iter().map(|credit| credit.key).collect::<Vec<_>>(),
            ["mueDetail:billFilm", "mueDetail:billCast", "mueDetail:billMusic"]
        );
        assert_eq!(found[1].names.len(), ACTORS);
        assert_eq!(
            found[0].names[0],
            ("R".to_owned(), "/person/R?role=Director".to_owned())
        );
    }

    #[test]
    fn a_series_names_its_studio_and_a_bare_title_says_nothing() {
        let mut series = bare("Series");
        series["studios"] = serde_json::json!(["Blender Foundation"]);
        let found = credits(&view(series));
        assert_eq!(found[0].names[0].1, "/search?studio=Blender+Foundation");
        assert!(credits(&view(bare("Movie"))).is_empty());
    }
}
