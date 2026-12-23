//! LA LIGNE D'UNE SÉRIE gardée : son affiche, ses épisodes et leur place ; un clic la déplie.
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
use tentacle_client::OfflineListEntry;
use tentacle_gpui_kit::components::IconButton;
use tentacle_gpui_kit::{Icon, t, theme};

use super::disk::size_of;
use super::downloads::DownloadsPage;
use super::row::{POSTER, line, name, picture, round, row, small, variant};
use super::thumb::{Art, art};
use crate::format;

/// La ligne d'une série : son affiche, ses épisodes gardés et leur place ; un clic les déplie.
pub fn series(
    page: &DownloadsPage,
    name_of: &str,
    episodes: &[&OfflineListEntry],
    comma: bool,
    cx: &mut Context<DownloadsPage>,
) -> AnyElement {
    let p = theme::palette();
    let open = page.unfolded(name_of);
    let first = episodes.first();
    let url = first.and_then(|entry| art(&entry.file.item_id, Art::Series));
    let mut said = vec![t!("downloads:episodesCount", count = episodes.len())];
    // La variante, quand tous ont la même.
    let kind = first.map(|entry| variant(entry));
    said.extend(kind.filter(|kind| episodes.iter().all(|entry| variant(entry) == *kind)));
    said.push(format::bytes(
        Some(episodes.iter().map(|entry| size_of(entry)).sum()),
        comma,
    ));
    let selecting = page.selection.is_some();
    let all: Vec<i64> = episodes.iter().map(|entry| entry.file.id).collect();
    let pick = super::bulk::section_toggle(page, name_of, all, cx);
    let fold = (!selecting).then(|| {
        let (glyph, label) = if open {
            (Icon::CaretUp, "downloads:sectionCollapse")
        } else {
            (Icon::CaretDown, "downloads:sectionExpand")
        };
        let key = name_of.to_owned();
        IconButton::new(SharedString::from(format!("offline.series.{name_of}.fold")), glyph)
            .title(t!(label, title = name_of))
            .on_click(cx.listener(move |page, _, _, cx| {
                cx.stop_propagation();
                page.fold(&key, cx);
            }))
    });
    let remove = first
        .and_then(|entry| entry.series_id.clone())
        .filter(|_| !selecting)
        .map(|series_id| {
            let title = name_of.to_owned();
            round(
                format!("offline.series.{name_of}.remove"),
                Icon::Trash,
                "downloads:detailRemoveSeries",
            )
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let data = serde_json::json!({ "target_id": series_id, "scope": "series", "title": title });
                if let Ok(action) = cx.build_action("offline::RemoveFromDevice", Some(data)) {
                    cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
                }
            })
        });
    let actions = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.0))
        .children(pick)
        .children(fold)
        .children(remove);
    let body = div().child(name(name_of.to_owned())).child(small(said.join(" · ")));
    let key = name_of.to_owned();
    let head = line(
        format!("offline.series.{name_of}"),
        picture(format!("offline-series-{name_of}"), url, POSTER),
        body,
        Some(actions),
    )
    .when(!selecting, |head| {
        head.cursor_pointer()
            .on_click(cx.listener(move |page, _, _, cx| page.fold(&key, cx)))
    });
    let rows = open.then(|| {
        let rows: Vec<AnyElement> = episodes
            .iter()
            .map(|entry| {
                let selected = page.selected(entry.file.id);
                div()
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .child(row(page, entry, (true, selected), comma, cx))
                    .into_any_element()
            })
            .collect();
        div().pl(px(62.0)).children(rows)
    });
    div().child(head).children(rows).into_any_element()
}
