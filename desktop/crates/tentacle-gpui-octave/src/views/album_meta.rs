//! La ligne de détails d'un album — `views/AlbumView.tsx` : les artistes (liens), l'année, « n titres · durée »,
//! la qualité de la parution (la meilleure de ses titres : `page` › `bestFormat`, la règle du moteur).

use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::route;

use super::album::AlbumView;
use crate::components::count_and_duration;
use crate::data::models::{Album, AudioFormat};
use crate::paths;
use crate::shell::format_badge::full_badge;
use crate::theme as oc;

/// La meilleure qualité des titres (`page` › `bestFormat`) : demandée une fois, la page se redessine à la réponse.
pub(super) fn ask_best(album: &Album, cx: &mut Context<AlbumView>) {
    let formats: Vec<serde_json::Value> = album.tracks.iter().map(|track| track.raw["format"].clone()).collect();
    let client = tentacle_gpui_kit::engine::client(cx);
    cx.spawn(async move |this, cx| {
        let ask = serde_json::json!({ "type": "page", "op": "bestFormat", "formats": formats });
        let best = crate::data::door::ask(&client, ask)
            .await
            .ok()
            .and_then(|told| serde_json::from_value::<AudioFormat>(told["bestFormat"].clone()).ok());
        let _ = this.update(cx, |view, cx| {
            view.set_best(best);
            cx.notify();
        });
    })
    .detach();
}

/// La ligne de détails : artistes (liens), année, « n titres · durée », la qualité.
pub(super) fn meta(album: &Album, full: bool, best: Option<&AudioFormat>) -> AnyElement {
    let p = oc::palette().base;
    let artists = album.artists.iter().enumerate().map(|(i, artist)| {
        let name = format!("{}{}", if i > 0 { ", " } else { "" }, artist.name);
        let link = div()
            .id(SharedString::from(format!("octave-album-artist-{i}")))
            .font_weight(tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD)
            .text_color(p.text_primary)
            .child(name);
        match artist.jellyfin_id.clone() {
            Some(id) => link
                .cursor_pointer()
                .hover(|style| style.underline())
                .on_click(move |_, _, cx| route::navigate(paths::artist(&id), cx))
                .into_any_element(),
            None => link.into_any_element(),
        }
    });
    let year = album
        .year
        .map(|year| (year as i64).to_string())
        .or_else(|| album.release_date.as_ref().map(|date| date.chars().take(4).collect()));
    let count = album.track_count.map_or(album.tracks.len(), |count| count as usize);
    let duration = album
        .duration_ms
        .or_else(|| Some(album.tracks.iter().filter_map(|track| track.duration_ms).sum()));
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(6.0))
        .children(artists)
        .children(year.map(|year| div().flex().gap(px(6.0)).child("·").child(year)))
        .children(full.then(|| {
            div()
                .flex()
                .gap(px(6.0))
                .child("·")
                .child(count_and_duration(count, duration))
        }))
        // La qualité de la parution : la meilleure de ses pistes (`bestFormat`), en entier.
        .children(best.filter(|_| full).and_then(full_badge))
        .into_any_element()
}
