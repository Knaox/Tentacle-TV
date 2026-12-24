//! La MODALE (`Modal.tsx` : voile `.ui-scrim`, feuille `.ui-sheet` centrée, 480 de large au plus) —
//! un calque de racine, hors des routes.
//!
//! ```ignore
//! modal::open(cx, 480.0, |window, cx| cx.new(|cx| ConfirmDelete::new(window, cx)).into());
//! modal::close(cx);            // depuis un bouton de la feuille ; Échap et le voile la ferment aussi
//! modal::open_side(cx, 520.0, |window, cx| …);  // la FEUILLE LATÉRALE (`Sheet.tsx`, `.lg-sheet`)
//! modal::open_with_primary(cx, 420.0, |window, cx| (vue, action));  // ENTRÉE joue l'action principale
//! ```
//!
//! Une modale ouverte depuis une autre s'EMPILE : celle du dessous reste dessinée sous le voile.
//!
//! La feuille latérale : toute la hauteur, à droite, `--surface-sheet`, rayon 3xl à gauche,
//! `--shadow-sheet`, voile noir à 0,55 ; elle glisse depuis la droite (`sheetIn`, `easeDrawer`) et
//! défile en elle-même. Mêmes règles que la modale : Échap, le voile, le focus rendu.
use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, Div, EntityId, FocusHandle, Global, InteractiveElement, IntoElement, KeyBinding,
    ParentElement, StatefulInteractiveElement, Styled, Window, actions, div, prelude::*, px,
};

use super::scroll_rows::scroll_rows;
use super::surfaces::{scrim, sheet};

/// La feuille latérale.
#[path = "modal_side.rs"]
mod side;
/// Une modale sous une scène plein cadre : suspendue, puis rendue.
#[path = "modal_stage.rs"]
mod stage;

/// Le rayon du verre d'une feuille (`--lg-radius-xl`).
pub(super) const SIDE_GLASS_RADIUS: f32 = 28.0;
/// Ce qu'une feuille laisse au moins au-dessus et au-dessous d'elle.
const MARGIN: f32 = 16.0;
use crate::{layers, motion, theme};

actions!(modal, [CloseModal]);

/// L'ACTION PRINCIPALE d'une modale (I-21) : ENTRÉE la joue comme un clic sur son bouton principal.
pub type Primary = Rc<dyn Fn(&mut Window, &mut App)>;

struct Open {
    view: AnyView,
    max_width: f32,
    /// La feuille LATÉRALE (sa largeur) plutôt que la feuille centrée.
    side: bool,
    /// La feuille centrée sous ce haut (`open_in_page` : sous la barre du haut) ; le voile couvre tout.
    top: f32,
    /// Le focus de la modale : Échap y arrive même si rien n'y est focalisé ; rendu à sa fermeture.
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    /// Chaque ouverture a son numéro : son entrée ne se joue qu'une fois.
    serial: usize,
    primary: Option<Primary>,
    /// Ouverte sur une SCÈNE plein cadre (`Chrome::Stage`) : sinon, suspendue sous une scène (`stage.rs`).
    on_stage: bool,
}

#[derive(Default)]
struct Modals {
    stack: Vec<Open>,
    opened: usize,
    /// Des modales étaient suspendues sous une scène à la dernière image.
    suspended: bool,
}

impl Global for Modals {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(Modals::default());
    cx.bind_keys([KeyBinding::new("escape", CloseModal, Some("Modal"))]);
    layers::register(cx, layers::MODAL, render);
}

/// Ouvre une modale par-dessus tout (une seconde s'empile sur la première).
pub fn open(cx: &mut App, max_width: f32, build: impl FnOnce(&mut Window, &mut App) -> AnyView + 'static) {
    push(cx, max_width, false, 0.0, move |window, cx| (build(window, cx), None));
}

/// Comme `open`, la feuille disant son ACTION PRINCIPALE : Entrée la joue, Échap annule (toute modale) —
/// la règle de toute confirmation du kit (I-21), jamais un cas par page.
pub fn open_with_primary(
    cx: &mut App,
    max_width: f32,
    build: impl FnOnce(&mut Window, &mut App) -> (AnyView, Primary) + 'static,
) {
    push(cx, max_width, false, 0.0, move |window, cx| {
        let (view, primary) = build(window, cx);
        (view, Some(primary))
    });
}

/// Ouvre une feuille centrée dans la PAGE (le cadre d'une page d'extension) ; son voile couvre toute la
/// fenêtre.
pub fn open_in_page(cx: &mut App, max_width: f32, build: impl FnOnce(&mut Window, &mut App) -> AnyView + 'static) {
    let top = f32::from(crate::page::place().top);
    push(cx, max_width, false, top, move |window, cx| (build(window, cx), None));
}

/// Ouvre une FEUILLE LATÉRALE de `width` points (520 : « Nouveau ticket », la fiche d'un compte).
pub fn open_side(cx: &mut App, width: f32, build: impl FnOnce(&mut Window, &mut App) -> AnyView + 'static) {
    push(cx, width, true, 0.0, move |window, cx| (build(window, cx), None));
}

fn push(
    cx: &mut App,
    max_width: f32,
    side: bool,
    top: f32,
    build: impl FnOnce(&mut Window, &mut App) -> (AnyView, Option<Primary>) + 'static,
) {
    cx.defer(move |cx| {
        let Some(window) = cx.active_window().or_else(|| cx.windows().first().copied()) else {
            return;
        };
        let _ = window.update(cx, |_, window, cx| {
            let (view, primary) = build(window, cx);
            let previous = window.focused(cx);
            let on_stage = stage::on_stage(cx);
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let modals = cx.global_mut::<Modals>();
            modals.opened += 1;
            let serial = modals.opened;
            modals.stack.push(Open {
                view,
                max_width,
                side,
                top,
                focus,
                previous,
                serial,
                primary,
                on_stage,
            });
            window.refresh();
        });
    });
}

/// Ferme la modale du dessus ; le focus revient où il était — à défaut, à la modale du dessous.
pub fn close(cx: &mut App) {
    let modals = cx.global_mut::<Modals>();
    let Some(closed) = modals.stack.pop() else {
        return;
    };
    let below = modals.stack.last().map(|open| open.focus.clone());
    if let Some(focus) = closed.previous.or(below) {
        // DIFFÉRÉ : `close` est appelé pendant une mise à jour de la fenêtre (Échap, clic sur le
        // voile), où `window.update` échoue en silence — le focus n'était jamais rendu, et la
        // feuille restée sous une confirmation n'entendait plus Échap.
        cx.defer(move |cx| {
            if let Some(window) = cx.active_window().or_else(|| cx.windows().first().copied()) {
                let _ = window.update(cx, |_, window, cx| window.focus(&focus, cx));
            }
        });
    }
    cx.refresh_windows();
}

/// Change la largeur de la modale qui montre la vue `view` (une vue qui dit sa largeur après sa lecture :
/// « Choisir les saisons » en 448) ; rien si elle n'est plus ouverte ou l'a déjà.
pub fn set_width(cx: &mut App, view: EntityId, max_width: f32) {
    let modals = cx.global_mut::<Modals>();
    let Some(open) = modals.stack.iter_mut().find(|open| open.view.entity_id() == view) else {
        return;
    };
    if (open.max_width - max_width).abs() > f32::EPSILON {
        open.max_width = max_width;
        cx.refresh_windows();
    }
}

/// Une modale est ouverte (montrée, ou suspendue sous une scène).
pub fn is_open(cx: &App) -> bool {
    !cx.global::<Modals>().stack.is_empty()
}

/// Une modale COUVRE la page : ouverte et montrée (une suspendue sous une scène ne couvre rien).
pub fn covers(cx: &App) -> bool {
    let now = crate::route::chrome(cx);
    let stack = &cx.global::<Modals>().stack;
    stack.iter().any(|open| stage::shown(open.on_stage, now))
}

/// TOUTE la pile, du dessous au dessus : une confirmation ouverte depuis une feuille latérale se pose
/// sur elle, restée en place sous son voile (`ConfirmDialog` par-dessus la `Sheet` de la référence) —
/// ne dessiner que le dessus effaçait la feuille, qui revenait remontée, son défilement perdu. Seul
/// le dessus reçoit le pointeur (son voile couvre tout) et les touches (il a le focus).
/// Une modale ouverte hors d'une scène plein cadre n'est pas dessinée tant qu'une scène occupe la
/// fenêtre (`stage.rs`).
fn render(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let now = crate::route::chrome(cx);
    stage::resume_focus(now, window, cx);
    let stack = &cx.global::<Modals>().stack;
    let stack: Vec<&Open> = stack.iter().filter(|open| stage::shown(open.on_stage, now)).collect();
    // Une modale est une SURFACE : ses boutons n'y prennent pas l'habit de verre de la page.
    match stack.as_slice() {
        [] => None,
        [only] => Some(super::surface_scope::surface_scope(layer(only, window)).into_any_element()),
        many => Some(
            super::surface_scope::surface_scope(
                div().size_full().relative().children(
                    many.iter()
                        .map(|open| div().absolute().inset_0().child(layer(open, window))),
                ),
            )
            .into_any_element(),
        ),
    }
}

/// Une modale de la pile : son voile et sa feuille (centrée ou latérale).
fn layer(open: &Open, window: &Window) -> AnyElement {
    let (view, max_width, serial, focus) = (open.view.clone(), open.max_width, open.serial, open.focus.clone());
    if open.side {
        return side::side_sheet(view, max_width, serial, focus, open.primary.clone());
    }
    // `Modal.tsx` : la feuille monte en `duration.sheetIn`, le voile paraît en `duration.fast`.
    let leaf = sheet()
        .id(("modal-sheet", serial))
        .occlude()
        .w_full()
        .max_w(px(max_width))
        .overflow_hidden()
        // Plus haute que la fenêtre (960 × 600), elle défile : ni son titre ni ses boutons ne sortent.
        .child(
            scroll_rows(
                format!("modal-body-{serial}"),
                f32::from(window.viewport_size().height) - open.top - MARGIN * 2.0,
                [view],
            )
            .flush(),
        );
    let leaf = motion::rise_in(("modal-in", serial), leaf, theme::DURATION_SHEET_IN, 16.0);
    // Le voile : `.ui-scrim` du kit (sa couleur ; un flou dessous, sur demande : `glass::setting::modal_blur`),
    // en plaque absolue — mêmes pixels que l'ancien fond, verre coupé.
    let veil = veil(("modal-scrim", serial), &focus, open.primary.clone())
        .flex()
        .items_center()
        .justify_center()
        .px(px(16.0))
        .pt(px(open.top))
        .child(scrim().absolute().inset_0())
        .child(leaf);
    motion::fade_in(("modal-veil", serial), veil, theme::DURATION_FAST).into_any_element()
}

/// Le voile d'une modale : focus, Échap, appui dehors — et Entrée, qui joue son action principale (un champ
/// ou un bouton focalisé qui traite Entrée la garde : l'évènement n'arrive au voile qu'en remontant).
pub(super) fn veil(id: (&'static str, usize), focus: &FocusHandle, primary: Option<Primary>) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .track_focus(focus)
        .key_context("Modal")
        .on_action(|_: &CloseModal, _, cx| close(cx))
        .when_some(primary, |veil, primary| {
            veil.on_key_down(move |event, window, cx| {
                let keys = &event.keystroke;
                if keys.key == "enter" && !keys.modifiers.modified() && !event.is_held {
                    cx.stop_propagation();
                    primary(window, cx);
                }
            })
        })
        .size_full()
        .occlude()
        .on_click(|_, _, cx| close(cx))
}
