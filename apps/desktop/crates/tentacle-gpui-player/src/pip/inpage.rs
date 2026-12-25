//! Le PiP de la vidéo PEINTE PAR GPUI (Linux, X11) : une CARTE dans la fenêtre de l'application, un
//! calque de racine au-dessus de la page. Aucune fenêtre : X11 refuse les popups de GPUI, et l'image
//! n'est pas une surface à prêter — la place de la vidéo (`video_slot`) la peint à la taille de la
//! carte, le fil de rendu de mpv suit cette taille. Le cadre (`bezel.rs`) et les boutons
//! (`overlay.rs`) sont ceux de la fenêtre PiP.
//!
//! La règle de Linux (05/12, demande 5 de Damien) : la main porte la carte OÙ ELLE VEUT dans la
//! zone de la page — posée exactement où on la lâche, jamais un emplacement forcé, jamais hors de la
//! page (`docked::clamp`) ; 45 % de la fenêtre au plus. La molette change sa taille (10 % par cran),
//! le double clic revient au lecteur. Sa place tient pour la session (`LAST_AT`).

use std::cell::{Cell, RefCell};

use gpui::{
    AnyElement, App, DispatchPhase, EntityId, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent,
    MouseUpEvent, ParentElement, ScrollDelta, SharedString, StatefulInteractiveElement, Styled, WeakEntity, Window,
    canvas, div, px,
};
use tentacle_gpui_kit::{layers, theme};

use super::geometry::{PipFrame, wheel_factor, wheel_lines};
use super::overlay;
use super::rules::{Box2, MIN_VIDEO_WIDTH};
use crate::video::{Player, video_slot};

mod controls;

/// Au-dessus des avis et des modales, comme la fenêtre PiP des autres systèmes.
const RANK: u16 = layers::TOAST + 100;
/// La part de la fenêtre que la carte ne dépasse pas.
const MAX_SHARE: f64 = 0.45;

struct Card {
    player: WeakEntity<Player>,
    title: SharedString,
    /// La largeur demandée de l'image, en points (bornée au rendu).
    width: f64,
    /// Le coin haut-gauche de la carte (cadre compris), repère de la fenêtre ; `None` : en bas à droite.
    at: Option<(f64, f64)>,
    /// Le glisser en cours : l'écart du pointeur au coin de la carte.
    grab: Option<(f64, f64)>,
    /// Le coin MONTRÉ au dernier rendu (gardé dans la page) : la place retenue au lâcher.
    shown: Option<(f64, f64)>,
    /// La zone et le ratio du dernier rendu (la molette grandit la carte depuis son coin proche).
    last: Option<(Box2, f64)>,
    hovered: bool,
}

thread_local! {
    static CARD: RefCell<Option<Card>> = const { RefCell::new(None) };
    static LAST_AT: Cell<Option<(f64, f64)>> = const { Cell::new(None) };
}

/// Ouvre la carte du lecteur `player` (ou change sa largeur si elle l'est déjà).
pub(crate) fn open(player: WeakEntity<Player>, width: f64, title: String) {
    CARD.with(|card| {
        let mut card = card.borrow_mut();
        match card
            .as_mut()
            .filter(|open| open.player.entity_id() == player.entity_id())
        {
            Some(open) => open.width = width,
            None => {
                *card = Some(Card {
                    player,
                    title: title.into(),
                    width,
                    at: LAST_AT.get(),
                    grab: None,
                    shown: None,
                    last: None,
                    hovered: false,
                });
            }
        }
    });
}

/// Ferme la carte de ce lecteur ; rend sa largeur (`None` : aucune carte à lui).
pub(crate) fn close(player: EntityId) -> Option<f64> {
    CARD.with(|card| {
        let mut card = card.borrow_mut();
        if card.as_ref()?.player.entity_id() != player {
            return None;
        }
        let closed = card.take()?;
        if closed.at.is_some() {
            LAST_AT.set(closed.at);
        }
        Some(closed.width)
    })
}

/// Le calque de la carte (l'app : `stage/pip.rs` ; le banc du lecteur : son épreuve `pip-inpage`).
pub fn register(cx: &mut App) {
    layers::register(cx, RANK, layer);
}

fn with_card<R>(f: impl FnOnce(&mut Card) -> R) -> Option<R> {
    CARD.with(|card| card.borrow_mut().as_mut().map(f))
}

/// PUR : le cadre de la carte (image + liseré + ombre) dans `zone`. L'image : `width` bornée (256
/// au moins, 45 % de la zone et la zone moins ses marges au plus), ratio tenu ; la carte gardée
/// dans la zone ; sans place, en bas à droite.
pub(crate) fn card_box(zone: &Box2, frame: PipFrame, width: f64, aspect: f64, at: Option<(f64, f64)>) -> Box2 {
    let margin = super::docked::margin();
    let inset = 2.0 * frame.inset();
    let aspect = if aspect > 0.0 { aspect } else { 16.0 / 9.0 };
    let most = (zone.width * MAX_SHARE)
        .min(zone.width - 2.0 * margin - inset)
        .min((zone.height - 2.0 * margin - inset) * aspect)
        .max(1.0);
    let w = width.min(most).max(MIN_VIDEO_WIDTH.min(most));
    let size = (w + inset, w / aspect + inset);
    let corner = (
        zone.x + zone.width - margin - size.0,
        zone.y + zone.height - margin - size.1,
    );
    let (x, y) = super::docked::clamp(zone, size, margin, at.unwrap_or(corner));
    Box2 {
        x,
        y,
        width: size.0,
        height: size.1,
    }
}

/// PUR : la largeur et le coin haut-gauche après un cran de molette — la largeur bornée comme au
/// rendu (jamais de crans « dans le vide » au plafond), le coin de la carte le plus PROCHE d'un bord
/// de la zone immobile (la règle commune du PiP de Linux).
pub(crate) fn grown(
    zone: &Box2,
    frame: PipFrame,
    aspect: f64,
    width: f64,
    at: (f64, f64),
    factor: f64,
) -> (f64, (f64, f64)) {
    let before = card_box(zone, frame, width, aspect, Some(at));
    let after = card_box(zone, frame, width * factor, aspect, Some((before.x, before.y)));
    let right = before.x + before.width / 2.0 > zone.x + zone.width / 2.0;
    let bottom = before.y + before.height / 2.0 > zone.y + zone.height / 2.0;
    let x = if right {
        before.x + before.width - after.width
    } else {
        before.x
    };
    let y = if bottom {
        before.y + before.height - after.height
    } else {
        before.y
    };
    (after.width - 2.0 * frame.inset(), (x, y))
}

fn grow(card: &mut Card, factor: f64) {
    let (Some((zone, aspect)), Some(at)) = (card.last, card.shown) else {
        card.width *= factor;
        return;
    };
    let (width, at) = grown(&zone, PipFrame::of_platform(), aspect, card.width, at, factor);
    card.width = width;
    card.at = Some(at);
}

fn layer(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let (player, title, width, at, hovered, grabbing) = CARD.with(|card| {
        let card = card.borrow();
        let card = card.as_ref()?;
        Some((
            card.player.upgrade()?,
            card.title.clone(),
            card.width,
            card.at,
            card.hovered,
            card.grab.is_some(),
        ))
    })?;
    let viewport = window.viewport_size();
    let zone = Box2 {
        x: 0.0,
        y: 0.0,
        width: f64::from(f32::from(viewport.width)),
        height: f64::from(f32::from(viewport.height)),
    };
    let frame = PipFrame::of_platform();
    let (aspect, paused, position, duration) = {
        let player = player.read(cx);
        let state = player.state();
        let position = state.position_seconds.unwrap_or(0.0);
        let duration = state.duration_seconds.unwrap_or(0.0);
        (player.inner.picture_aspect(), state.paused, position, duration)
    };
    let card = card_box(&zone, frame, width, aspect, at);
    with_card(|open| {
        open.shown = Some((card.x, card.y));
        open.last = Some((zone, aspect));
    });
    let level = if hovered || paused || grabbing { 1.0 } else { 0.0 };
    let inset = frame.inset() as f32;
    let picture = div()
        .absolute()
        .top(px(inset))
        .left(px(inset))
        .right(px(inset))
        .bottom(px(inset))
        .bg(theme::hex(0x000000))
        .child(video_slot(player.clone()))
        .child(overlay::scrims(level, false))
        .child(controls::controls(&player, paused, position, duration, level, &title));
    Some(
        div()
            .id("pip.inpage")
            .absolute()
            .left(px(card.x as f32))
            .top(px(card.y as f32))
            .w(px(card.width as f32))
            .h(px(card.height as f32))
            .occlude()
            .on_hover(|hovered, window, _| {
                with_card(|card| card.hovered = *hovered);
                window.refresh();
            })
            .on_mouse_down(MouseButton::Left, {
                let player = player.downgrade();
                move |event, window, cx| {
                    if event.click_count >= 2 {
                        let _ = player.update(cx, |player, cx| player.exit_pip(true, cx));
                        return;
                    }
                    let (x, y) = (
                        f64::from(f32::from(event.position.x)),
                        f64::from(f32::from(event.position.y)),
                    );
                    with_card(|open| open.grab = Some((x - card.x, y - card.y)));
                    window.refresh();
                }
            })
            .on_scroll(|event, window, _| {
                let up = match event.delta {
                    ScrollDelta::Lines(_) => wheel_lines(f64::from(window.wheel_lines(event).y)),
                    ScrollDelta::Pixels(points) => f64::from(f32::from(points.y)),
                };
                if up != 0.0 {
                    let factor = wheel_factor(-up, event.modifiers.control);
                    with_card(|card| grow(card, factor));
                    window.refresh();
                }
            })
            .child(picture)
            .child(super::bezel::bezel(frame, if hovered { 1.0 } else { 0.0 }))
            .child(follow_hand(grabbing))
            .children(tentacle_gpui_kit::bench::probe("player.pip-inpage"))
            .into_any_element(),
    )
}

/// Pendant un glisser, la main est suivie dans TOUTE la fenêtre (elle quitte la carte quand elle
/// va vite) ; la carte se pose où la main la lâche, gardée dans la page au rendu suivant.
fn follow_hand(grabbing: bool) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            if !grabbing {
                return;
            }
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let (x, y) = (
                    f64::from(f32::from(event.position.x)),
                    f64::from(f32::from(event.position.y)),
                );
                with_card(|open| match (open.grab, event.pressed_button) {
                    (Some((dx, dy)), Some(MouseButton::Left)) => open.at = Some((x - dx, y - dy)),
                    _ => open.grab = None,
                });
                window.refresh();
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _| {
                if phase == DispatchPhase::Bubble {
                    // Lâchée : la place gardée dans la page est celle qui reste.
                    with_card(|open| {
                        open.grab = None;
                        open.at = open.shown.or(open.at);
                    });
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .size_full()
}

#[cfg(test)]
mod tests;
