//! LES ÉPISODES D'UNE SÉRIE GARDÉE, dépliés sous sa rangée, aux couleurs de son affiche : regarder la suite,
//! chaque épisode avec ses gestes, retirer la série.
use gpui::{AnyElement, App, Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::OfflineListEntry;
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, IconButton, TitleSize, cap, check, panel, title,
};
use tentacle_gpui_kit::theme::{self, Scope, extract, scoped};
use tentacle_gpui_kit::{Icon, bench, i18n, motion, route, t};

use super::Shelf;
use super::grid::seen;
use super::model::KeptSeries;
use crate::pages::cards::{FIRST, MORE, more};
use crate::pages::parts::{gauge, quiet, strong, thumb};
use crate::pages::{confirm, words};
use crate::queue::pictures::Art;

const STILL: (f32, f32) = (112.0, 63.0);

/// Toute la série s'en va de cet ordinateur, après confirmation (le geste commun des fiches et des cartes).
pub fn remove_series(series: &KeptSeries, cx: &mut App) {
    let Some(id) = &series.series_id else {
        return;
    };
    let data = serde_json::json!({ "target_id": id, "scope": "series", "title": series.name });
    if let Ok(action) = cx.build_action("offline::RemoveFromDevice", Some(data)) {
        cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
    }
}

impl Shelf {
    fn episode(&self, entry: &OfflineListEntry, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let (id, name) = (entry.file.id, words::name(entry, true));
        let selected = self.selected(id);
        let picture = self.queue.read(cx).pictures.on_disk(entry, Art::Wide);
        let mut said = vec![words::variant(entry), words::size(words::size_of(entry))];
        if entry.played {
            said.push(i18n::tr("mueDetail:watched"));
        }
        let watch = format!("/watch/{}", entry.file.item_id);
        let act = |name: &str, glyph: Icon, label: &str| {
            IconButton::new(SharedString::from(format!("offline.row.{id}.{name}")), glyph)
                .size(ButtonSize::Small)
                .title(i18n::tr(label))
        };
        let removed = words::name(entry, false);
        let gestures = selected.is_none().then(|| {
            div()
                .flex()
                .flex_none()
                .gap(px(6.0))
                .child(
                    act("play", Icon::PlayFill, "downloads:episodePlay")
                        .on_click(move |_, _, cx| route::navigate(watch.as_str(), cx)),
                )
                .child(
                    act("remove", Icon::Trash, "downloads:delete")
                        .on_click(move |_, _, cx| confirm::open(id, removed.clone(), cx)),
                )
        });
        let opens = format!("/media/{}", entry.file.item_id);
        div()
            .id(SharedString::from(format!("offline.episode.{id}")))
            .relative()
            .children(bench::probe(format!("offline.row.{id}")))
            .flex()
            .items_center()
            .gap(px(16.0))
            .mx(px(-10.0))
            .px(px(10.0))
            .py(px(8.0))
            .rounded(px(12.0))
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_faint))
            .on_click(cx.listener(move |shelf, _, _, cx| {
                if shelf.selection.is_some() {
                    shelf.toggle(id, cx);
                } else {
                    route::navigate(opens.as_str(), cx);
                }
            }))
            .children(selected.map(check))
            .child(thumb(format!("offline-still-{id}"), picture, None, STILL, px(9.0)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(strong(name, 15.0))
                    .child(quiet(said.join(", "), 13.0, p.text_tertiary))
                    .children(seen(entry).map(|part| gauge(part, 3.0, p.accent).mt(px(6.0)).max_w(px(220.0)))),
            )
            .children(gestures)
            .into_any_element()
    }

    /// Le panneau d'une série.
    pub(super) fn episodes(&self, series: &KeptSeries, cx: &mut Context<Self>) -> AnyElement {
        let skin = (self.queue.read(cx).pictures.on_disk(&series.episodes[0], Art::Poster))
            .and_then(|poster| extract::known(&poster));
        let id = SharedString::from(format!("offline-open-{}", series.key));
        let panel = match skin {
            Some(skin) => div().child(scoped(Scope::Film(skin), || self.panel(series, cx))),
            None => self.panel(series, cx),
        };
        motion::rise_in(id, div().mb(px(30.0)).child(panel), theme::DURATION_BASE, 10.0).into_any_element()
    }

    fn panel(&self, series: &KeptSeries, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let key = series.key.clone();
        let shown = self.revealed.get(&key).copied().unwrap_or(FIRST);
        let many = series.episodes.iter().any(|entry| entry.parent_index_number != Some(1));
        let mut rows: Vec<AnyElement> = Vec::new();
        let mut season = None;
        for entry in series.episodes.iter().take(shown) {
            // Le nom de la saison à chaque passage, dès qu'il y en a plus d'une.
            if many && season != Some(entry.parent_index_number) {
                season = Some(entry.parent_index_number);
                let label = match entry.parent_index_number {
                    Some(number) => t!("downloads:seasonLabel", num = number),
                    None => i18n::tr("downloads:seasonUnknown"),
                };
                rows.push(cap(label).mt(px(14.0)).mb(px(4.0)).into_any_element());
            }
            rows.push(self.episode(entry, cx));
        }
        let left = series.episodes.len().saturating_sub(shown);
        let again = key.clone();
        let foot = more(format!("offline.more.{key}"), left, cx, move |shelf: &mut Self, cx| {
            shelf.revealed.insert(again.clone(), shown + MORE);
            cx.notify();
        });
        let next = (series.episodes.iter())
            .find(|entry| Some(&entry.file.item_id) == series.next.as_ref())
            .and_then(|entry| {
                Some((
                    entry.file.item_id.clone(),
                    entry.parent_index_number?,
                    entry.index_number?,
                ))
            });
        let watch = next.map(|(item, season, episode)| {
            Button::new(
                "offline.series.watch",
                format!("{} S{season} · É{episode}", i18n::tr("mueDownloads:watch")),
            )
            .variant(ButtonVariant::Play)
            .icon(Icon::PlayFill)
            .on_click(move |_, _, cx| route::navigate(format!("/watch/{item}"), cx))
        });
        let page_of = series.series_id.clone().map(|id| {
            Button::new("offline.series.page", i18n::tr("mueDownloads:openPage"))
                .on_click(move |_, _, cx| route::navigate(format!("/media/{id}"), cx))
        });
        let (whole, folded) = (series.clone(), key.clone());
        let selecting = self.selection.is_some();
        let remove = (!selecting && series.series_id.is_some()).then(|| {
            IconButton::new("offline.series.remove", Icon::Trash)
                .title(i18n::tr("downloads:detailRemoveSeries"))
                .on_click(move |_, _, cx| remove_series(&whole, cx))
        });
        let head = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.0))
                    .text_color(p.text_primary)
                    .child(title(series.name.clone(), TitleSize::D3).max_width(px(420.0)).lines(2)),
            )
            .children(watch.filter(|_| !selecting))
            .children(page_of.filter(|_| !selecting))
            .children(remove)
            .child(
                IconButton::new("offline.series.close", Icon::X)
                    .title(i18n::tr("common:close"))
                    .on_click(cx.listener(move |shelf, _, _, cx| shelf.unfold(&folded, cx))),
            );
        panel()
            .relative()
            .children(bench::probe("offline.series.panel"))
            .px(px(24.0))
            .pt(px(20.0))
            .pb(px(16.0))
            .child(head)
            .child(div().mt(px(8.0)).children(rows).children(foot))
    }
}
