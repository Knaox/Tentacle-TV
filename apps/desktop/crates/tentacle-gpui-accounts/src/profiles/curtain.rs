//! Le RIDEAU d'ARRIVÉE dans un profil : son portrait à toute la fenêtre et son nom — la colonne choisie
//! s'est ouverte, il la prolonge. L'app du profil se pose DESSOUS (l'accueil demande ses rangées), puis
//! le rideau se lève. Rien de l'ancien profil ne se voit entre les deux, et aucune attente ne se montre
//! (D-8).
//!
//! Durées : chute 200 ms ; tenu au moins 450 ms (la page se pose dessous), puis jusqu'au calme du réseau,
//! 650 ms au plus ; levée en 260 ms.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Global, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::*, px,
};
use tentacle_gpui_kit::{activity, layers, page, theme};

use super::column::foot;
use super::model::Tile;
use super::portrait::{Room, foot_veil, portrait};
use super::strips;
use super::view::NAME_BOTTOM;

pub(super) const FALL: Duration = Duration::from_millis(200);
const HOLD: Duration = Duration::from_millis(450);
const IDLE_TIMEOUT: Duration = Duration::from_millis(650);
/// La sortie de la page quittée (`PAGE_HOLD_*` de la coquille) : au plus ce temps de plus.
const EXIT_TIMEOUT: Duration = Duration::from_millis(1600);
const LIFT: Duration = Duration::from_millis(260);
/// Au-dessus de tout (`z-[9000]`), avis compris.
const RANK: u16 = layers::TOAST + 50;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Falling,
    Leaving,
}

#[derive(Default)]
struct Curtain {
    shown: Option<(Tile, Phase)>,
    /// Change à chaque chute : une nouvelle arrivée rejoue le rideau.
    serial: usize,
}

impl Global for Curtain {}

pub fn install(cx: &mut App) {
    cx.set_global(Curtain::default());
    layers::register(cx, RANK, render);
}

/// Le rideau est-il baissé ?
pub fn is_down(cx: &App) -> bool {
    cx.try_global::<Curtain>()
        .is_some_and(|curtain| curtain.shown.is_some())
}

/// Le rideau tombe au nom de ce profil ; il se lèvera seul sur ce qui s'est posé dessous.
pub fn fall(tile: Tile, cx: &mut App) {
    let serial = {
        let curtain = cx.default_global::<Curtain>();
        curtain.serial += 1;
        curtain.shown = Some((tile, Phase::Falling));
        curtain.serial
    };
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(FALL + HOLD).await;
        // Le calme du réseau (l'accueil a ses rangées) ET la page quittée partie (la coquille la
        // tient jusqu'à ce que l'arrivée soit posée, puis la fond : jamais sous la levée), au plus
        // `IDLE_TIMEOUT` pour le réseau, `EXIT_TIMEOUT` pour la sortie.
        let mut waited = Duration::ZERO;
        loop {
            let (busy, leaving) = cx.update(|cx| (activity::in_flight() > 0, page::transition_in_progress(cx)));
            let network_done = !busy || waited >= IDLE_TIMEOUT;
            if (network_done && !leaving) || waited >= EXIT_TIMEOUT {
                break;
            }
            cx.background_executor().timer(Duration::from_millis(40)).await;
            waited += Duration::from_millis(40);
        }
        if !set_phase(cx, serial, Some(Phase::Leaving)) {
            return;
        }
        cx.background_executor().timer(LIFT + Duration::from_millis(40)).await;
        if set_phase(cx, serial, None) {
            cx.update(super::offer::reconsider);
        }
    })
    .detach();
}

fn set_phase(cx: &mut gpui::AsyncApp, serial: usize, phase: Option<Phase>) -> bool {
    cx.update(|cx| {
        let curtain = cx.default_global::<Curtain>();
        if curtain.serial != serial || curtain.shown.is_none() {
            return false;
        }
        match phase {
            Some(phase) => {
                if let Some(shown) = curtain.shown.as_mut() {
                    shown.1 = phase;
                }
            }
            None => curtain.shown = None,
        }
        cx.refresh_windows();
        true
    })
}

fn render(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let curtain = cx.try_global::<Curtain>()?;
    let (tile, phase) = curtain.shown.clone()?;
    let serial = curtain.serial;
    let viewport = window.viewport_size();
    let (width, height) = (f32::from(viewport.width), f32::from(viewport.height));
    // La même image qu'à l'écran d'avant : la colonne ouverte à toute la fenêtre.
    let room = Room {
        picture: px(strips::picture_width(1, width, height)),
        height: viewport.height,
        column: px(width.min(height)),
    };
    let screen = div()
        .id("profile-curtain")
        .occlude()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(theme::palette().surface_0)
        .child(portrait(&tile, room, "curtain", window, cx))
        .child(foot_veil())
        .child(foot(
            &quiet(tile),
            viewport.width - px(80.0),
            NAME_BOTTOM,
            false,
            window,
        ));
    let ease = theme::ease_out();
    Some(match phase {
        Phase::Falling => screen
            .with_animation(
                SharedString::from(format!("curtain-fall-{serial}")),
                Animation::new(FALL).with_easing(ease),
                |screen, t| screen.opacity(t),
            )
            .into_any_element(),
        Phase::Leaving => screen
            .with_animation(
                SharedString::from(format!("curtain-lift-{serial}")),
                Animation::new(LIFT).with_easing(ease),
                |screen, t| screen.opacity(1.0 - t),
            )
            .into_any_element(),
    })
}

/// Le profil qui arrive : son nom seul, plus rien à savoir avant de l'ouvrir.
fn quiet(mut tile: Tile) -> Tile {
    tile.needs_pin = false;
    tile.locked = false;
    tile.caption = None;
    tile
}
