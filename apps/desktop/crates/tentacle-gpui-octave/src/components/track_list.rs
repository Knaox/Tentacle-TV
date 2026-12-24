//! Une liste de titres — `components/TrackList.tsx` : l'en-tête des colonnes (`#`, Titre, (Album),
//! Durée : capitales tertiaires, filet `--border-subtle`), des sections (un disque) et les rangées.
//! Un clic lit la liste à partir de ce titre, dans SON contexte (`album:<id>`…) ; sur le titre en
//! cours de ce contexte, il met en pause ou reprend.

use std::rc::Rc;

use gpui::{AnyElement, App, Div, Pixels, SharedString, Stateful, StyleRefinement, Window, div, prelude::*, px};
use tentacle_gpui_kit::carry::cell;
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD;

use super::track_menu::RemoveFrom;
use super::track_row::{ALBUM, CREDIT, OUTSET, RowShape, RowState, columns, frame, track_row};
use crate::data::models::Track;
use crate::player::actions;
use crate::player::runtime;
use crate::theme as oc;

/// Comment numéroter et découper la liste.
#[derive(Clone, Default)]
pub struct ListShape {
    pub row: RowShape,
    /// Le numéro de piste de l'album (sinon le rang dans la liste).
    pub track_numbers: bool,
    pub header: bool,
    /// Un titre de section à chaque nouveau disque (« Disque 2 »).
    pub discs: bool,
    /// Une playlist modifiable : chaque rangée peut en être retirée (son entrée, au même rang).
    pub removable: Option<std::rc::Rc<Removable>>,
    /// Une playlist que l'on réordonne en glissant (la poignée de chaque rangée).
    pub reorder: Option<std::rc::Rc<super::row_drag::Reorder>>,
    /// La liste mêle bibliothèque et ailleurs (une recherche) : marquer aussi les titres de la bibliothèque.
    pub mark_library: bool,
}

/// La playlist dont les rangées se retirent, et l'entrée de chaque rangée.
pub struct Removable {
    pub playlist: String,
    pub name: String,
    pub entries: Vec<String>,
}

/// L'en-tête, discret ; `start` : la liste qu'ouvre « Sélectionner » (hors sélection, plus d'un titre).
fn header(
    shape: RowShape,
    grip: bool,
    start: Option<super::selection::ListRef>,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let columns = columns(shape, window, cx);
    let cell = |text: String| div().truncate().child(text);
    frame(div().id("octave-list-header"))
        .h(px(34.0))
        .text_size(px(13.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(oc::palette().base.text_tertiary)
        .child(div().w(px(28.0)).flex_none().child(cell(t!("music:track.number"))))
        .child(div().flex_1().min_w_0().child(cell(t!("music:track.title"))))
        .children(
            columns
                .credit
                .then(|| div().w(px(CREDIT)).flex_none().child(cell(t!("mueOctave:artist")))),
        )
        .children(
            columns
                .album
                .then(|| div().w(px(ALBUM)).flex_none().child(cell(t!("music:track.album")))),
        )
        .child(
            div()
                .flex_none()
                .w(px(32.0 + 46.0 + 32.0 + 8.0 + if grip { 24.0 } else { 0.0 }))
                .pr(px(36.0))
                .relative()
                .flex()
                .justify_end()
                .child(cell(t!("music:track.duration")))
                // Au-dessus des « … » des rangées, dans leur colonne.
                .children(start.map(|start| {
                    div()
                        .absolute()
                        .right_0()
                        .top(px(-5.0))
                        .w(px(32.0))
                        .flex()
                        .justify_center()
                        .child(start_button(start))
                })),
        )
}

/// « Sélectionner » (28, rond) : les cases paraissent, un clic coche (Cmd/Maj-clic restent).
fn start_button(list: super::selection::ListRef) -> gpui::AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    div()
        .id(SharedString::from(format!("{}-select-start", list.owner)))
        .group("octave-select-start")
        .flex()
        .size_7()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .tooltip(tentacle_gpui_kit::components::tip(t!("music:selection.start")))
        .child(
            tentacle_gpui_kit::icons::icon(
                tentacle_gpui_kit::icons::Icon::ListChecks,
                gpui::px(16.0),
                p.text_tertiary,
            )
            .group_hover("octave-select-start", move |style| style.text_color(p.text_primary)),
        )
        .on_click(move |_, _, cx| super::selection::start(list.clone(), cx))
        .into_any_element()
}

/// La liste ; `context` : d'où vient la file que la lecture créera (`album:<id>`, `playlist:<id>`…).
pub fn track_list(
    id: &str,
    tracks: &[Track],
    context: &str,
    shape: ListShape,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let p = oc::palette().base;
    let (current_key, playing, same_context) = runtime::existing(cx).map_or((None, false, false), |player| {
        let player = player.read(cx);
        (
            player.snapshot.current.as_ref().map(|track| track.key.clone()),
            player.snapshot.wants_play,
            player.queue.context_id.as_deref() == Some(context),
        )
    });
    // La sélection multiple de CETTE liste (une à la fois dans Octave) : Cmd/Ctrl-clic, Maj-clic, la case.
    let selection = super::selection::ListRef {
        owner: id.to_owned(),
        tracks: tracks.into(),
        removable: shape.removable.as_ref().map(|from| super::selection::Removable {
            playlist: from.playlist.clone(),
            name: from.name.clone(),
        }),
    };
    let selecting = super::selection::selecting(id, cx);
    let mut rows: Vec<AnyElement> = Vec::with_capacity(tracks.len() + 2);
    if shape.header {
        let start = (!selecting && tracks.len() > 1).then(|| selection.clone());
        rows.push(header(shape.row, shape.reorder.is_some(), start, window, cx).into_any_element());
    }
    // Une longue liste (sans sections de disque) : seules les rangées proches de l'écran se construisent, entre
    // deux cales à la hauteur des autres (`list_window`, L-6).
    let shown = (!shape.discs && tracks.len() >= super::list_window::WINDOW_FROM)
        .then(|| super::list_window::visible(id, tracks.len(), window, cx));
    if let Some(shown) = &shown {
        rows.push(super::list_window::probe(id).into_any_element());
        rows.push(spacer(shown.start).into_any_element());
    }
    let list = Rc::new(List {
        id: id.to_owned(),
        context: context.to_owned(),
        current: current_key.filter(|_| same_context),
        playing,
        selecting,
        selection,
        shape,
    });
    let mut disc = None;
    for (index, track) in tracks.iter().enumerate() {
        if shown.as_ref().is_some_and(|shown| !shown.contains(&index)) {
            continue;
        }
        if list.shape.discs && track.disc_number != disc {
            disc = track.disc_number;
            let number = disc.unwrap_or(1.0) as i64;
            rows.push(
                div()
                    .pl(px(OUTSET))
                    .pb_1()
                    .pt_5()
                    .text_sm()
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child(t!("music:album.disc", number = number))
                    .into_any_element(),
            );
        }
        // Chaque rangée en vue à elle : un survol ne redessine qu'elle, un défilement aucune.
        let place = StyleRefinement::default().w_full().h(ROW).flex_none();
        let key = SharedString::from(format!("{id}-cell-{index}"));
        let list = list.clone();
        let row = move |window: &mut Window, cx: &mut App| list.row(index, window, cx);
        rows.push(cell(key, place, window, cx, row).into_any_element());
    }
    if let Some(shown) = &shown {
        rows.push(spacer(tracks.len() - shown.end).into_any_element());
    }
    // Le voile d'une rangée déborde d'autant à gauche qu'à droite ; ses numéros s'alignent sur la page.
    div().ml(px(-OUTSET)).mr(px(-12.0)).flex().flex_col().children(rows)
}

/// Ce que les rangées d'une liste ont en commun, tel que la page l'a dit à son dernier rendu.
struct List {
    id: String,
    context: String,
    /// La clé du titre en cours, s'il joue dans le contexte de cette liste.
    current: Option<String>,
    playing: bool,
    selecting: bool,
    selection: super::selection::ListRef,
    shape: ListShape,
}

impl List {
    fn row(&self, index: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let (shape, tracks) = (&self.shape, &self.selection.tracks);
        let track = &tracks[index];
        let current = self.current.as_deref() == Some(track.key.as_str());
        let number = if shape.track_numbers {
            track.track_number.map_or(index + 1, |number| number as usize)
        } else {
            index + 1
        };
        let (list, context) = (tracks.clone(), self.context.clone());
        let on_play: Rc<dyn Fn(&mut App)> = Rc::new(move |cx: &mut App| {
            if current {
                actions::simple("toggle", cx);
            } else {
                actions::play_list(&list, index, Some(context.clone()), cx);
            }
        });
        let (click_list, click_key) = (self.selection.clone(), track.key.clone());
        let on_click = move |modifiers: gpui::Modifiers, cx: &mut App| {
            super::selection::click(click_list.clone(), click_key.clone(), modifiers, on_play.clone(), cx);
        };
        let (select_list, select_key) = (self.selection.clone(), track.key.clone());
        let on_select: super::track_row::OnSelect =
            Rc::new(move |gesture, cx| super::selection::apply(select_list.clone(), &select_key, gesture, cx));
        track_row(
            SharedString::from(format!("{}-row-{index}", self.id)),
            track,
            shape.row,
            RowState {
                number,
                current,
                playing: current && self.playing,
                index,
                reorder: shape.reorder.clone(),
                mark_library: shape.mark_library,
                grip_space: false,
                remove: shape.removable.as_ref().and_then(|from| {
                    // Une rangée en attente de l'extension se retire aussi : son opération est annulée.
                    // Une suggestion d'Enrichir n'est pas dans la playlist : rien à en retirer.
                    from.entries
                        .get(index)
                        .filter(|entry| !crate::data::enrich::is_row(entry))
                        .map(|_| RemoveFrom {
                            playlist: from.playlist.clone(),
                            name: from.name.clone(),
                        })
                }),
                selected: super::selection::selected(&self.id, &track.key, cx),
                selecting: self.selecting,
                on_select: Some(on_select),
            },
            on_click,
            window,
            cx,
        )
    }
}

/// La hauteur d'une rangée (`track_row`).
const ROW: Pixels = px(super::list_window::ROW_HEIGHT);

/// La cale de `count` rangées non construites.
fn spacer(count: usize) -> Div {
    div().flex_none().h(ROW * count as f32)
}
