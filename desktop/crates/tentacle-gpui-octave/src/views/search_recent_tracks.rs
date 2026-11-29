//! « Titres récemment recherchés » — la seconde section de `search/RecentSearchHistory.tsx` : six titres au plus,
//! une rangée par titre (56 de haut, pochette de 48, titre, artistes ; un clic le LIT seul, ✕ l'oublie ; survol
//! `--oc-hover`). « Tout effacer » s'y pose quand il n'y a aucune recherche récente au-dessus.

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};

use crate::components::artwork::Artwork;
use crate::components::heading;
use crate::data::models::Track;
use crate::data::search_history;
use crate::player::actions;
use crate::theme as oc;

fn row(index: usize, track: Track, cx: &mut App) -> AnyElement {
    let p = theme::palette();
    let hover = oc::palette().hover;
    let artists = track
        .artists
        .iter()
        .map(|artist| artist.name.clone())
        .collect::<Vec<_>>()
        .join(", ");
    let artwork = Artwork::new(
        SharedString::from(format!("octave-recent-track-{index}-art")),
        track.artwork_url.as_deref(),
        px(48.0),
    )
    .label(track.title.clone())
    .thumb()
    .render(cx);
    let (play, key, title) = (track.clone(), track.key.clone(), track.title.clone());
    div()
        .id(SharedString::from(format!("octave-recent-track-{index}")))
        .flex()
        .items_center()
        .gap_1()
        .rounded(oc::RADIUS_NAV)
        .hover(move |style| style.bg(hover))
        .child(
            div()
                .id(SharedString::from(format!("octave-recent-track-{index}-play")))
                .min_h(px(56.0))
                .min_w_0()
                .flex_1()
                .flex()
                .items_center()
                .gap_3()
                .px_2()
                .py_1()
                .cursor_pointer()
                .tooltip(tentacle_gpui_kit::components::tip(t!(
                    "music:track.play",
                    title = title.clone()
                )))
                .child(artwork)
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .truncate()
                                .text_sm()
                                .font_weight(WEIGHT_MEDIUM)
                                .text_color(p.text_primary)
                                .child(track.title.clone()),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.0))
                                .text_color(p.text_tertiary)
                                .child(artists),
                        ),
                )
                .on_click(move |_, _, cx| actions::play_list(std::slice::from_ref(&play), 0, None, cx)),
        )
        .child(
            div()
                .id(SharedString::from(format!("octave-recent-track-{index}-forget")))
                .mr_1()
                .size_9()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .tooltip(tentacle_gpui_kit::components::tip(t!(
                    "music:searchHistory.forgetTrack",
                    title = title
                )))
                .child(icon(Icon::X, px(16.0), p.text_tertiary))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    search_history::forget_track(&key, cx);
                }),
        )
        .into_any_element()
}

/// La section, ou rien sans titre récent ; `clear` : « Tout effacer » s'y pose (aucune recherche au-dessus).
pub fn recent_tracks(clear: Option<AnyElement>, cx: &mut App) -> Option<AnyElement> {
    let tracks = search_history::recent_tracks(cx);
    if tracks.is_empty() {
        return None;
    }
    let rows: Vec<AnyElement> = tracks
        .into_iter()
        .enumerate()
        .map(|(index, track)| row(index, track, cx))
        .collect();
    Some(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .child(heading(t!("music:searchHistory.tracksTitle")))
                    .children(clear),
            )
            .child(div().flex().flex_col().children(rows))
            .into_any_element(),
    )
}
