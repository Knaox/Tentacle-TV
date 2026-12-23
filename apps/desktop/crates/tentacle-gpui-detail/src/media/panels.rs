//! LES PANNEAUX sous les images : votre note, la vidéo, l'audio, les sous-titres ; puis « Informations »
//! (sortie, durée et heure de fin, studios, classement) et les infos techniques, repliées.
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::components::{TitleSize, panel, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{i18n, route, t};

use super::facts::{duration, query_escape};
use super::geometry::Geometry;
use super::section::framed;
use super::{MediaPage, rating, state, tech};
use crate::clock;

/// Un panneau fait 190 points au moins, l'écart 14, quatre au plus de front.
const NARROWEST: f32 = 190.0;
const GAP: f32 = 14.0;

fn columns(width: f32) -> usize {
    (((width + GAP) / (NARROWEST + GAP)).floor() as usize).clamp(1, 4)
}

/// `.pan` : un titre, puis ce qu'il dit.
fn card(name: String, body: impl IntoElement) -> Div {
    let p = theme::palette();
    panel()
        .px(px(22.0))
        .py(px(20.0))
        .child(
            div()
                .mb(px(8.0))
                .text_size(px(16.0))
                .line_height(px(21.6))
                .font_weight(WEIGHT_650)
                .text_color(p.text_primary)
                .child(name),
        )
        .child(
            div()
                .text_size(px(15.0))
                .line_height(px(22.5))
                .text_color(p.text_secondary)
                .child(body),
        )
}

/// Des cases égales, en rangs.
fn grid(cells: Vec<Div>, columns: usize, gap: f32) -> Div {
    let mut rows: Vec<Div> = Vec::new();
    let mut cells = cells.into_iter().peekable();
    while cells.peek().is_some() {
        let row = (0..columns).map(|_| match cells.next() {
            Some(cell) => cell.flex_1().flex_basis(px(0.0)).min_w_0(),
            None => div().flex_1().flex_basis(px(0.0)),
        });
        rows.push(div().flex().gap(px(gap)).children(row));
    }
    div().w_full().flex().flex_col().gap(px(gap)).children(rows)
}

/// Des mots cliquables vers la recherche ; hors ligne, du texte.
fn links(kind: &'static str, names: &[String], linked: bool) -> AnyElement {
    let p = theme::palette();
    let last = names.len().saturating_sub(1);
    div()
        .flex()
        .flex_wrap()
        .gap_x(px(4.0))
        .children(names.iter().enumerate().map(|(index, name)| {
            let address = format!("/search?{kind}={}", query_escape(name));
            let comma = if index < last { "," } else { "" };
            div()
                .id(SharedString::from(format!("detail.facts.{kind}.{index}")))
                .child(format!("{name}{comma}"))
                .when(linked, |link| {
                    link.cursor_pointer()
                        .hover(move |style| style.text_color(p.accent))
                        .on_click(move |_, _, cx| route::navigate(address.as_str(), cx))
                })
        }))
        .into_any_element()
}

/// La durée, et l'heure de fin si l'on lançait maintenant.
fn runtime(view: &FicheView) -> Option<String> {
    let minutes = view.runtime_minutes.filter(|_| view.kind != "Series")?;
    let left = view
        .resume
        .and_then(|resume| resume.remaining_minutes)
        .unwrap_or(minutes);
    let french = i18n::current_lang().code() == "fr";
    let at = clock::now_seconds() + (left * 60.0) as i64;
    let ends = t!("media:detailEndsAt", time = clock::clock_time(at, french));
    Some(if left > 1.0 {
        format!("{}. {ends}", duration(minutes))
    } else {
        duration(minutes)
    })
}

/// Les quatre panneaux du haut, ceux qui ont quelque chose à dire.
fn tops(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Vec<Div> {
    let mut cells = Vec::new();
    if let Some(stars) = rating::rating(page, view, cx) {
        cells.push(card(i18n::tr("reco:yourRating"), stars));
    }
    if let Some(tech) = &view.facts.tech {
        let video: Vec<String> = [tech.video.clone(), tech.range.clone()].into_iter().flatten().collect();
        if !video.is_empty() {
            cells.push(card(i18n::tr("media:video"), video.join(", ")));
        }
    }
    if !view.facts.audio.is_empty() {
        cells.push(card(i18n::tr("media:detailAudio"), view.facts.audio.join(", ")));
    }
    if !view.facts.subtitles.is_empty() {
        cells.push(card(i18n::tr("media:detailSubtitles"), view.facts.subtitles.join(", ")));
    }
    cells
}

/// Un fait d'« Informations » : son nom, puis sa valeur.
fn fact(name: String, value: AnyElement) -> Div {
    let p = theme::palette();
    div()
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(19.5))
                .text_color(p.text_tertiary)
                .child(name),
        )
        .child(
            div()
                .mt(px(2.0))
                .text_size(px(15.0))
                .line_height(px(22.5))
                .text_color(p.text_primary)
                .child(value),
        )
}

fn facts(view: &FicheView, linked: bool) -> Vec<Div> {
    let mut cells = Vec::new();
    let mut push = |key: &str, value: AnyElement| cells.push(fact(i18n::tr(key), value));
    if let Some(original) = (view.original_title.as_ref()).filter(|original| **original != view.name) {
        push("media:detailOriginalTitle", original.clone().into_any_element());
    }
    if let Some(released) = &view.facts.released {
        push("media:detailReleased", released.clone().into_any_element());
    }
    if let Some(text) = runtime(view) {
        push("media:detailRuntime", text.into_any_element());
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
    cells
}

/// Les panneaux ; rien sans aucun fait.
pub fn section(page: &MediaPage, view: &FicheView, geometry: &Geometry, cx: &mut Context<MediaPage>) -> Option<Div> {
    let columns = columns(geometry.content());
    let tops = tops(page, view, cx);
    let facts = facts(view, !state::offline(cx));
    if tops.is_empty() && facts.is_empty() {
        return None;
    }
    let count = tops.len();
    let body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(GAP))
        // Deux panneaux se partagent la largeur, un seul en prend la moitié.
        .when(count > 0, |body| body.child(grid(tops, columns.min(count.max(2)), GAP)))
        .when(!facts.is_empty(), |body| {
            body.child(
                panel()
                    .px(px(22.0))
                    .py(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .text_color(theme::palette().text_primary)
                    .child(title(i18n::tr("media:detailsSection"), TitleSize::D3))
                    .child(grid(facts, columns, 22.0)),
            )
        })
        .children(tech::block(page, view.facts.tech.as_ref(), cx));
    Some(framed(body))
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn four_panels_at_most_and_never_too_thin() {
        assert_eq!((columns(1140.0), columns(652.0), columns(120.0)), (4, 3, 1));
    }
}
