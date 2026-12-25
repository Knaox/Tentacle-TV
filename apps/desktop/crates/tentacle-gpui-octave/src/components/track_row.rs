//! Une rangée de titre — `components/TrackRow.tsx` : 56 px FIXES, `rounded-[10px] px-2 gap-3`, la
//! grille `1.5rem 2rem minmax(0,1fr) (album) auto`. Un clic lit ; sur le titre EN COURS de cette
//! liste, il met en pause ou reprend. Le numéro cède à « Lecture » au survol ; le titre en cours est
//! à la teinte franche. Le cœur (discret : au survol, sauf aimé) et la durée ferment la rangée.

use gpui::{AnyElement, App, Div, MouseButton, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD;
use tentacle_gpui_kit::{components, t};

use crate::components::{artwork::Artwork, playing_bars::playing_bars};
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

/// La place des colonnes d'une rangée, d'après la largeur de la page (`.trk` : 34 · le titre · 170 · 60 · 30).
#[derive(Clone, Copy)]
pub struct Columns {
    /// Les artistes ont leur colonne ; sinon ils se lisent sous le titre.
    pub credit: bool,
    pub album: bool,
}

/// La largeur de la colonne des artistes, de celle de l'album.
pub const CREDIT: f32 = 190.0;
pub const ALBUM: f32 = 200.0;

pub fn columns(shape: RowShape, window: &Window, cx: &App) -> Columns {
    let width = super::scene::content_width(window, cx);
    Columns {
        credit: width >= 640.0,
        album: shape.album && width >= 860.0,
    }
}

/// Ce dont une liste déborde de la marge gauche de la page : le voile de ses rangées, autant qu'à droite. Ses numéros
/// s'alignent sur la pochette et sur les outils au-dessus.
pub const OUTSET: f32 = 12.0;

/// Une rangée, et l'en-tête de sa liste : du même pas, ils se lisent sur les mêmes colonnes.
pub fn frame(row: Stateful<Div>) -> Stateful<Div> {
    row.w_full()
        .flex()
        .items_center()
        .gap(px(12.0))
        .pl(px(OUTSET))
        .pr(px(8.0))
}

/// La case du numéro (34 px) : numéro, ou Lecture au survol ; le titre en cours, son état.
fn number_cell(reveal: f32, id: &SharedString, state: &RowState, window: &mut Window, cx: &mut App) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    let resting = if state.current {
        playing_bars(format!("{id}-bars"), px(17.0), oc.accent, window, cx).into_any_element()
    } else {
        div().child(state.number.to_string()).into_any_element()
    };
    let hover_glyph = if state.current && state.playing {
        Icon::PauseFill
    } else {
        Icon::PlayFill
    };
    div()
        .relative()
        .flex()
        .w(px(28.0))
        .h_8()
        .flex_none()
        .items_center()
        .text_size(px(15.0))
        .text_color(p.text_tertiary)
        .child(div().opacity(1.0 - reveal).child(resting))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .opacity(reveal)
                .child(icon(hover_glyph, px(16.0), p.text_primary)),
        )
}

/// La durée d'un titre, ou sa place.
fn duration_cell(track: &Track) -> Div {
    let label = track.duration_ms.map(|ms| crate::shell::duration_label(Some(ms)));
    div()
        .w(px(46.0))
        .flex_none()
        .flex()
        .justify_end()
        .text_size(px(15.0))
        .text_color(oc::palette().base.text_tertiary)
        .child(label.unwrap_or_default())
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
    let columns = columns(shape, window, cx);
    let credit = track.artist_line();
    let marks = super::availability_mark::row_marks(&id, track, state.mark_library, cx);
    let explicit = track.explicit.then(|| {
        div()
            .flex_none()
            .rounded(px(4.0))
            .bg(p.fill_medium)
            .px_1()
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(p.text_secondary)
            .child("E")
    });
    let artwork = shape.artwork.then(|| {
        let id = SharedString::from(format!("{id}-art"));
        let album = track.album.as_ref().map(|album| album.title.clone());
        Artwork::new(id, track.artwork_url.as_deref(), px(38.0))
            .label(album.unwrap_or_else(|| track.title.clone()))
            .thumb()
            .render(cx)
    });
    let name = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(7.0))
        .text_size(px(15.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(title_color)
        .child(div().min_w_0().truncate().child(track.title.clone()))
        .children(explicit)
        .children(marks);
    let quiet = |text: String| {
        div()
            .truncate()
            .text_size(px(14.0))
            .line_height(px(19.0))
            .text_color(p.text_tertiary)
            .child(text)
    };
    let under = (!columns.credit).then(|| quiet(credit.clone()));
    let title_block = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(13.0))
        .children(artwork)
        .child(div().min_w_0().child(name).children(under));
    let credit_cell = columns.credit.then(|| quiet(credit).w(px(CREDIT)).flex_none());
    let album_cell = columns.album.then(|| {
        let album = track.album.as_ref().map(|album| album.title.clone());
        quiet(album.unwrap_or_default()).w(px(ALBUM)).flex_none()
    });
    // La poignée au bout de la rangée : la liste reste alignée, qu'on la réordonne ou non.
    let grip = match &state.reorder {
        Some(reorder) => Some(super::row_drag::grip(reorder, &id, state.index, &track.title, reveal)),
        None => state.grip_space.then(|| div().w_5().flex_none().into_any_element()),
    };
    // Hors sélection, « Sélectionner » commence par ce titre, depuis son menu.
    let choose = state.on_select.clone().filter(|_| !state.selecting).map(|select| {
        let choose: super::track_menu::Choose = std::rc::Rc::new(move |cx: &mut App| select("toggle", cx));
        choose
    });
    let row = frame(div().id(id.clone()))
        .group(id.clone())
        .h(px(super::list_window::ROW_HEIGHT))
        .flex_none()
        .rounded(oc::RADIUS_ART)
        .cursor_pointer()
        .bg(if state.selected {
            oc.selected
        } else if state.current {
            oc.accent_soft
        } else {
            super::fade::over(oc.hover, reveal)
        })
        .on_hover({
            let key = id.clone();
            move |hovered, _, cx| super::fade::hovered(&key, *hovered, cx)
        })
        // En sélection, la case prend la place du numéro.
        .child(
            super::select_cell::select_cell(&id, &track.title, &state)
                .unwrap_or_else(|| number_cell(reveal, &id, &state, window, cx).into_any_element()),
        )
        .child(title_block)
        .children(credit_cell)
        .children(album_cell)
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1()
                .child(heart_cell(&id, reveal, track, cx))
                .children(grip)
                .child(duration_cell(track))
                .child(super::track_menu::track_menu(
                    &id,
                    track,
                    false,
                    reveal,
                    state.remove.clone(),
                    choose,
                    cx,
                )),
        )
        .on_mouse_down(MouseButton::Right, super::track_menu::on_right_click(&id))
        .on_click(move |event, _, cx| on_click(event.modifiers(), cx));
    super::track_drag::finish(row, track, state.index, state.reorder)
}
