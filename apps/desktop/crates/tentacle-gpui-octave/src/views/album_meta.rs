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

/// La ligne de détails : « Les Phares, 2024. 8 titres, 30 min » (chaque artiste mène à sa page), et la qualité.
pub(super) fn meta(album: &Album, full: bool, best: Option<&AudioFormat>) -> AnyElement {
    let oc = oc::palette();
    let year = album
        .year
        .map(|year| (year as i64).to_string())
        .or_else(|| album.release_date.as_ref().map(|date| date.chars().take(4).collect()));
    let last = album.artists.len();
    let artists = album.artists.iter().enumerate().map(|(i, artist)| {
        let link = div()
            .id(SharedString::from(format!("octave-album-artist-{i}")))
            .font_weight(tentacle_gpui_kit::theme::WEIGHT_650)
            .text_color(oc.accent)
            .child(artist.name.clone());
        let link = match artist.jellyfin_id.clone() {
            Some(id) => link
                .cursor_pointer()
                .hover(|style| style.underline())
                .on_click(move |_, _, cx| route::navigate(paths::artist(&id), cx)),
            None => link,
        };
        // La virgule reste avec le nom : rien ne commence une ligne par elle.
        let comma = i + 1 < last || year.is_some();
        div()
            .flex()
            .mr(px(5.0))
            .child(link)
            .when(comma, |name| name.child(","))
    });
    let count = album.track_count.map_or(album.tracks.len(), |count| count as usize);
    let duration = album
        .duration_ms
        .or_else(|| Some(album.tracks.iter().filter_map(|track| track.duration_ms).sum()));
    let mut rest = year.clone().unwrap_or_default();
    if full {
        let told = count_and_duration(count, duration);
        rest = if rest.is_empty() { told } else { format!("{rest}. {told}") };
    }
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .children(artists)
        .child(rest)
        // La qualité de la parution : la meilleure de ses pistes (`bestFormat`), en entier.
        .children(
            best.filter(|_| full)
                .and_then(full_badge)
                .map(|badge| div().ml(px(10.0)).child(badge)),
        )
        .into_any_element()
}
