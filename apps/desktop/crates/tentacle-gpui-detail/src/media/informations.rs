//! « INFORMATIONS » — `DetailFacts.tsx` : un panneau du socle (`ui-panel`), quatre colonnes dans
//! une fenêtre de bureau (`xl:grid-cols-4`), chaque fait son surtitre (`ui-eyebrow`) et sa valeur :
//! titre original, sortie, durée (et l'heure de fin si l'on lançait maintenant), classification,
//! genres et studios (liens vers la recherche), audio, sous-titres. Rien sans aucun fait.
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::components::panel_opaque as panel;
use tentacle_gpui_kit::{i18n, route, t, theme};

use super::{MediaPage, section_header, tech};
use crate::clock;
use crate::text::{Face, tracked};

/// `xl:grid-cols-4` : la fiche du bureau a toujours au moins 1280 de large.
const COLUMNS: usize = 4;

/// Les liens d'un genre ou d'un studio : `/search?genre=…` (`Links` de la référence) ; hors ligne
/// (`linked` faux), du texte seul — la recherche est au serveur.
fn links(kind: &'static str, names: &[String], linked: bool) -> AnyElement {
    let p = theme::palette();
    let last = names.len().saturating_sub(1);
    div()
        .flex()
        .flex_wrap()
        .gap_x(px(4.0))
        .children(names.iter().enumerate().map(|(index, name)| {
            let query = format!("/search?{kind}={}", encode(name));
            div()
                .id(SharedString::from(format!("detail.facts.{kind}.{index}")))
                .flex()
                .child(
                    div()
                        .when(linked, |name| {
                            name.border_b_1()
                                .border_color(p.border_strong)
                                .hover(move |style| style.border_color(p.text_primary))
                        })
                        .child(name.clone()),
                )
                .when(index < last, |link| link.child(","))
                .when(linked, |link| {
                    link.cursor_pointer()
                        .on_click(move |_, _, cx| route::navigate(query.as_str(), cx))
                })
        }))
        .into_any_element()
}

/// `URLSearchParams` : l'encodage d'une valeur d'adresse.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => (byte as char).to_string(),
            b' ' => "+".to_owned(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

/// « 1h 05min · Fin à 21:42 » : la durée, puis l'heure de fin en encre tertiaire.
fn runtime(view: &FicheView, text: String) -> AnyElement {
    let p = theme::palette();
    let remaining_minutes = view
        .resume
        .as_ref()
        .and_then(|resume| resume.remaining_minutes)
        .or(view.runtime_minutes)
        .filter(|minutes| *minutes > 1.0);
    let french = i18n::current_lang().code() == "fr";
    let ends = remaining_minutes.map(|minutes| {
        let at = clock::now_seconds() + (minutes * 60.0) as i64;
        t!("media:detailEndsAt", time = clock::clock_time(at, french))
    });
    div()
        .flex()
        .child(text)
        .children(ends.map(|ends| div().text_color(p.text_tertiary).child(format!(" · {ends}"))))
        .into_any_element()
}

/// La section ; rien sans aucun fait.
pub fn section(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    let p = theme::palette();
    let linked = !super::state::offline(cx);
    let mut facts: Vec<(String, AnyElement)> = Vec::new();
    let mut push = |key: &str, value: AnyElement| facts.push((i18n::tr(key), value));
    if let Some(original) = view
        .original_title
        .as_ref()
        .filter(|original| **original != view.name && view.kind != "Episode")
    {
        push("media:detailOriginalTitle", original.clone().into_any_element());
    }
    if let Some(released) = &view.facts.released {
        push("media:detailReleased", released.clone().into_any_element());
    }
    if let Some(text) = view.meta.runtime.clone().filter(|_| view.kind != "Series") {
        push("media:detailRuntime", runtime(view, text));
    }
    if let Some(rating) = &view.official_rating {
        push("media:detailRating", rating.clone().into_any_element());
    }
    if !view.genres.is_empty() {
        push("media:detailGenres", links("genre", &view.genres, linked));
    }
    if !view.studios.is_empty() {
        push("media:studioLabel", links("studio", &view.studios, linked));
    }
    if !view.facts.audio.is_empty() {
        push("media:detailAudio", view.facts.audio.join(", ").into_any_element());
    }
    if !view.facts.subtitles.is_empty() {
        push(
            "media:detailSubtitles",
            view.facts.subtitles.join(", ").into_any_element(),
        );
    }
    if facts.is_empty() {
        return None;
    }
    // `grid gap-x-10 gap-y-5` : les faits en rangs de quatre.
    let mut rows: Vec<Div> = Vec::new();
    let mut cells = facts.into_iter().peekable();
    while cells.peek().is_some() {
        let mut row = div().flex().gap_x(px(40.0));
        for _ in 0..COLUMNS {
            let cell = div().flex_1().flex_basis(px(0.0)).min_w_0();
            row = row.child(match cells.next() {
                // `dt.ui-eyebrow` (12, 600, capitales espacées de 0,06 em), `dd.mt-1.5.text-sm.leading-relaxed`.
                Some((label, value)) => cell
                    .child(tracked(
                        &label.to_uppercase(),
                        Face::text(12.0, 14.4, theme::WEIGHT_SEMIBOLD, 0.72, p.text_tertiary),
                    ))
                    .child(
                        div()
                            .mt(px(6.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_primary)
                            .child(value),
                    ),
                None => cell,
            });
        }
        rows.push(row);
    }
    Some(
        div()
            .w_full()
            .flex()
            .flex_col()
            .child(section_header(i18n::tr("media:detailsSection")))
            .child(
                div()
                    .mt(px(16.0))
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .child(panel().flex().flex_col().gap_y(px(20.0)).p(px(24.0)).children(rows))
                    .children(tech::block(page, view.facts.tech.as_ref(), cx)),
            ),
    )
}
