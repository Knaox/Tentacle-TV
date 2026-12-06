//! Une rangée de titre — `components/TrackRow.tsx` : 56 px FIXES, `rounded-[10px] px-2 gap-3`, la
//! grille `1.5rem 2rem minmax(0,1fr) (album) auto`. Un clic lit ; sur le titre EN COURS de cette
//! liste, il met en pause ou reprend. Le numéro cède à « Lecture » au survol ; le titre en cours est
//! à la teinte franche. Le cœur (discret : au survol, sauf aimé) et la durée ferment la rangée.

use gpui::{AnyElement, App, Div, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::WEIGHT_MEDIUM;
use tentacle_gpui_kit::{components, t};

use crate::components::artwork::Artwork;
use crate::data::likes;
use crate::data::models::Track;
use crate::theme as oc;

/// Le geste de la case de sélection d'une rangée (« toggle », ou « range » avec Maj).
pub type OnSelect = std::rc::Rc<dyn Fn(&'static str, &mut App)>;

/// Ce que la rangée montre en plus du titre.
#[derive(Clone, Copy, Default)]
pub struct RowShape {
    pub artwork: bool,
    pub album: bool,
}

/// La largeur de la colonne Album rapportée à celle du titre (`minmax(0,1.4fr) minmax(0,1fr)`).
pub const TITLE_FLEX: f32 = 1.4;

/// La case du numéro (32 px) : numéro, ou Lecture au survol ; le titre en cours, son état.
fn number_cell(reveal: f32, number: usize, current: bool, playing: bool) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    let resting = if current {
        // La houle du titre en cours (`OceanSwell`) : son glyphe, à la teinte franche.
        icon(Icon::Waves, px(16.0), oc.accent).into_any_element()
    } else {
        div().child(number.to_string()).into_any_element()
    };
    let hover_glyph = if current && playing {
        Icon::PauseFill
    } else {
        Icon::PlayFill
    };
    div()
        .relative()
        .flex()
        .size_8()
        .flex_none()
        .items_center()
        .justify_center()
        .text_sm()
        .text_color(p.text_tertiary)
        .child(div().opacity(1.0 - reveal).child(resting))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .opacity(reveal)
                .child(icon(hover_glyph, px(16.0), p.text_primary)),
        )
}

/// La durée d'un titre, ou sa place (`oc-meta w-12 text-right text-[13px]`).
fn duration_cell(track: &Track) -> Div {
    let p = oc::palette().base;
    let label = track
        .duration_ms
        .map(|ms| crate::shell::duration_label(Some(ms)))
        .unwrap_or_default();
    div()
        .w_12()
        .flex_none()
        .flex()
        .justify_end()
        .text_size(px(13.0))
        .text_color(p.text_tertiary)
        .child(label)
}

/// Le cœur d'une rangée (`HeartButton quiet`) : plein à la teinte franche si aimé, sinon au survol.
fn heart_cell(group: &SharedString, reveal: f32, track: &Track, cx: &App) -> Stateful<Div> {
    let oc = oc::palette();
    let p = oc.base;
    let liked = likes::liked(track, cx);
    let tip = t!(if liked {
        "music:track.unlike"
    } else {
        "music:track.like"
    });
    let target = track.clone();
    let heart = div()
        .id(SharedString::from(format!("{group}-heart")))
        .flex()
        .size_8()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .when(likes::can_like(track), |heart| {
            heart
                .cursor_pointer()
                .tooltip(components::tip(tip))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    likes::toggle(&target, cx);
                })
        });
    if liked {
        heart.child(icon(Icon::HeartFill, px(16.0), oc.accent))
    } else {
        heart
            .opacity(reveal)
            .child(icon(Icon::Heart, px(16.0), p.text_tertiary))
    }
}

pub struct RowState {
    pub number: usize,
    pub current: bool,
    pub playing: bool,
    /// L'entrée de playlist que « Retirer de la playlist » vise (playlist modifiable seulement).
    pub remove: Option<super::track_menu::RemoveFrom>,
    /// Le rang de la rangée, et la playlist qu'elle réordonne (sa poignée, sa place de dépôt).
    pub index: usize,
    pub reorder: Option<std::rc::Rc<super::row_drag::Reorder>>,
    /// La sélection multiple : ce titre est choisi ; la liste est en sélection (les cases restent visibles) ; le
    /// geste de sa case (« toggle », « range » avec Maj).
    pub selected: bool,
    pub selecting: bool,
    pub on_select: Option<OnSelect>,
    pub mark_library: bool,
    /// Sans poignée, garder sa place : la rubrique sous une liste qui se réordonne reste alignée sur elle.
    pub grip_space: bool,
}

/// La rangée ; `on_play` : le clic (lire, ou basculer la pause du titre en cours).
pub fn track_row(
    id: SharedString,
    track: &Track,
    shape: RowShape,
    state: RowState,
    on_click: impl Fn(gpui::Modifiers, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    // `transition-colors duration-150` : le voile de survol et ce qu'il révèle se fondent.
    let reveal = super::fade::amount(&id, window, cx);
    let muted = track.unavailable || track.availability == "pending";
    let title_color = if state.current {
        oc.accent
    } else if muted {
        p.text_secondary
    } else {
        p.text_primary
    };
    // Fenêtre large (`lg`) : l'album a sa colonne ; la ligne du dessous ne dit que les artistes.
    let credit = track.artist_line();
    let title_block = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_3()
        .when(shape.artwork, |block| {
            block.child(
                Artwork::new(
                    SharedString::from(format!("{id}-art")),
                    track.artwork_url.as_deref(),
                    px(40.0),
                )
                .label(
                    track
                        .album
                        .as_ref()
                        .map_or(track.title.clone(), |album| album.title.clone()),
                )
                .thumb()
                .render(cx),
            )
        })
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .truncate()
                        .text_size(px(15.0))
                        .line_height(px(20.0))
                        .font_weight(WEIGHT_MEDIUM)
                        .text_color(title_color)
                        .child(div().truncate().child(track.title.clone()))
                        .children(track.explicit.then(|| {
                            div()
                                .flex_none()
                                .rounded(px(4.0))
                                .bg(p.fill_medium)
                                .px_1()
                                .text_size(px(10.0))
                                .line_height(px(16.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(p.text_secondary)
                                .child("E")
                        })),
                )
                .child(
                    div()
                        .flex()
                        .min_w_0()
                        .items_center()
                        .gap(px(6.0))
                        .children(super::availability_mark::row_marks(&id, track, state.mark_library, cx))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.0))
                                .line_height(px(20.0))
                                .text_color(p.text_tertiary)
                                .child(credit),
                        ),
                ),
        );
    let album_cell = shape.album.then(|| {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_size(px(13.0))
            .text_color(p.text_tertiary)
            .child(
                track
                    .album
                    .as_ref()
                    .map(|album| album.title.clone())
                    .unwrap_or_default(),
            )
    });
    let grip = match &state.reorder {
        Some(reorder) => Some(super::row_drag::grip(reorder, &id, state.index, &track.title, reveal)),
        None => state.grip_space.then(|| div().w_5().flex_none().into_any_element()),
    };
    let row = div()
        .id(id.clone())
        .group(id.clone())
        .flex()
        .h(px(56.0))
        .flex_none()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .px_2()
        .cursor_pointer()
        .bg(if state.selected {
            oc.selected
        } else {
            super::fade::over(oc.hover, reveal)
        })
        .on_hover({
            let key = id.clone();
            move |hovered, _, cx| super::fade::hovered(&key, *hovered, cx)
        })
        .children(grip)
        .child(super::select_cell::select_cell(&id, &track.title, reveal, &state))
        .child(number_cell(reveal, state.number, state.current, state.playing))
        .child(
            div()
                .flex_grow(if shape.album { TITLE_FLEX } else { 1.0 })
                .flex_basis(px(0.0))
                .flex_shrink(1.0)
                .min_w_0()
                .child(title_block),
        )
        .children(album_cell)
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1()
                .child(heart_cell(&id, reveal, track, cx))
                .child(duration_cell(track))
                .child(super::track_menu::track_menu(
                    &id,
                    track,
                    false,
                    reveal,
                    state.remove.clone(),
                    cx,
                )),
        )
        .on_click(move |event, _, cx| on_click(event.modifiers(), cx));
    super::track_drag::finish(row, track, state.index, state.reorder)
}
