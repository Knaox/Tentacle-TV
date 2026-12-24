//! LES AFFICHES EN GRILLE : les films, puis les séries ; une série dépliée montre ses épisodes sous sa rangée.
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::OfflineListEntry;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{comeback, i18n, route, t, theme};

use super::Shelf;
use super::model::{KeptSeries, Model};
use super::tile::{Acts, Picked, Tile, tile};
use crate::pages::{confirm, words};
use crate::queue::pictures::Art;

const TILE: f32 = 172.0;
const GAP: f32 = 18.0;

/// Combien d'affiches par rangée, et leur largeur : elles remplissent la place. PUR.
pub fn columns(room: f32) -> (usize, f32) {
    let count = (((room + GAP) / (TILE + GAP)).round() as usize).max(2);
    (count, ((room - GAP * (count - 1) as f32) / count as f32).floor())
}

/// Le titre d'une partie, et combien elle en a.
fn head(key: &str, count: usize) -> Div {
    let p = theme::palette();
    div()
        .mt(px(30.0))
        .mb(px(16.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_color(p.text_primary)
        .child(title(i18n::tr(key), TitleSize::D3))
        .child(
            div()
                .pt(px(3.0))
                .text_size(px(15.0))
                .text_color(p.text_tertiary)
                .child(count.to_string()),
        )
}

/// La part vue d'un titre entamé.
pub fn seen(entry: &OfflineListEntry) -> Option<f32> {
    let total = entry.runtime_ticks.filter(|ticks| *ticks > 0)?;
    (entry.position_ticks > 0 && !entry.played).then(|| (entry.position_ticks as f32 / total as f32).clamp(0.0, 1.0))
}

impl Shelf {
    fn film(&self, entry: &OfflineListEntry, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let key = SharedString::from(format!("offline.film.{}", entry.file.id));
        let id = entry.file.id;
        let picked = self.selected(id).map(|on| if on { Picked::All } else { Picked::None });
        let (page_of, watch) = (
            format!("/media/{}", entry.file.item_id),
            format!("/watch/{}", entry.file.item_id),
        );
        let name = words::name(entry, false);
        let look = Tile {
            image: self.queue.read(cx).pictures.on_disk(entry, Art::Poster),
            title: name.clone(),
            said: format!("{}, {}", words::variant(entry), words::size(words::size_of(entry))),
            seen: seen(entry),
            watched: entry.played,
            open: false,
            picked,
            halo: comeback::halo(&entry.file.item_id, theme::RADIUS_LG, cx).map(IntoElement::into_any_element),
            key: key.clone(),
        };
        let acts = Acts {
            open: Box::new(cx.listener(move |shelf, _, _, cx| {
                if shelf.selection.is_some() {
                    shelf.toggle(id, cx);
                } else {
                    route::navigate(page_of.as_str(), cx);
                }
            })),
            play: Some(Box::new(move |_, _, cx| route::navigate(watch.as_str(), cx))),
            remove: Box::new(move |_, _, cx| confirm::open(id, name.clone(), cx)),
        };
        let hovered = self.hovered.as_ref() == Some(&key);
        tile(look, width, hovered, self.hover(key, cx), acts).into_any_element()
    }

    fn series(&self, series: &KeptSeries, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let key = SharedString::from(format!("offline.show.{}", series.key));
        let files: Vec<i64> = series.episodes.iter().map(|entry| entry.file.id).collect();
        let open = self.open.as_deref() == Some(series.key.as_str());
        let first = &series.episodes[0];
        let halo = series.series_id.as_deref().unwrap_or(&series.key);
        let look = Tile {
            image: self.queue.read(cx).pictures.on_disk(first, Art::Poster),
            title: series.name.clone(),
            said: format!(
                "{}, {}",
                t!("downloads:episodesCount", count = files.len()),
                words::size(series.size)
            ),
            seen: None,
            watched: series.episodes.iter().all(|entry| entry.played),
            open,
            picked: self.picked(&files),
            halo: comeback::halo(halo, theme::RADIUS_LG, cx).map(IntoElement::into_any_element),
            key: key.clone(),
        };
        let (unfolds, removed) = (series.key.clone(), series.clone());
        let acts = Acts {
            open: Box::new(cx.listener(move |shelf, _, _, cx| {
                // En sélection, une série dépliée se coche épisode par épisode ; repliée, d'un bloc.
                if shelf.selection.is_some() {
                    shelf.toggle_group(&files, cx);
                } else {
                    shelf.unfold(&unfolds, cx);
                }
            })),
            play: series.next.as_ref().map(|next| {
                let watch = format!("/watch/{next}");
                Box::new(move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut gpui::App| {
                    route::navigate(watch.as_str(), cx);
                }) as super::tile::Click
            }),
            remove: Box::new(move |_, _, cx| super::episodes::remove_series(&removed, cx)),
        };
        let hovered = self.hovered.as_ref() == Some(&key);
        tile(look, width, hovered, self.hover(key, cx), acts).into_any_element()
    }

    pub(super) fn sections(&self, model: &Model, room: f32, cx: &mut Context<Self>) -> Vec<Div> {
        let (count, width) = columns(room);
        let row = || div().flex().gap(px(GAP)).mb(px(26.0));
        let mut out = Vec::new();
        if !model.films.is_empty() {
            let mut part = div().child(head("downloads:sectionMovies", model.films.len()));
            for line in model.films.chunks(count) {
                let tiles: Vec<AnyElement> = line.iter().map(|entry| self.film(entry, width, cx)).collect();
                part = part.child(row().children(tiles));
            }
            out.push(part);
        }
        if !model.series.is_empty() {
            let mut part = div().child(head("downloads:sectionSeries", model.series.len()));
            for line in model.series.chunks(count) {
                let tiles: Vec<AnyElement> = line.iter().map(|series| self.series(series, width, cx)).collect();
                let below = (line.iter().find(|series| self.open.as_ref() == Some(&series.key)))
                    .map(|series| self.episodes(series, cx));
                part = part.child(row().children(tiles)).children(below);
            }
            out.push(part);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn the_posters_fill_the_room() {
        for room in [560.0, 652.0, 1132.0, 1800.0] {
            let (count, width) = columns(room);
            let used = width * count as f32 + super::GAP * (count - 1) as f32;
            assert!(
                used <= room && room - used < count as f32 + 1.0,
                "{room} : {count} de {width}"
            );
            assert!((130.0..230.0).contains(&width));
        }
    }
}
