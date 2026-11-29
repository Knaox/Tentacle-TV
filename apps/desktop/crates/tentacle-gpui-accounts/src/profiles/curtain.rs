//! Le RIDEAU d'ARRIVÉE dans un profil (`ProfileCurtain.tsx`, `ProfileArrival.tsx`) : l'écran se
//! couvre au nom du profil choisi (son rond de 112 et son nom au centre), l'app du profil se pose
//! DESSOUS (l'accueil demande ses rangées), puis le rideau se lève. Rien de l'ancien profil ne se
//! voit entre les deux, et aucune attente ne se montre : c'est la réponse de la référence au
//! « chargement » d'un profil (D-8).
//!
//! Durées de la référence : chute `fadeIn 200ms` + `animate-scale-in` (0,96 → 1, `--duration-menu-in`)
//! du rond et du nom ; tenu au moins 450 ms (`HOLD_AFTER_RELOAD_MS` : la page se pose dessous), puis
//! jusqu'au calme du réseau, 650 ms au plus (`IDLE_TIMEOUT_MS`) ; levée en `opacity 260ms ease-out`.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Global, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::*, px,
};
use tentacle_gpui_kit::{activity, layers, page, theme};

use super::avatar::family_avatar;
use super::model::Tile;
use crate::text::tracked_line;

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
    let p = theme::palette();
    let ease = theme::ease_out();
    let content = div()
        .flex()
        .flex_col()
        .items_center()
        .child(family_avatar(&tile, px(112.0), "curtain"))
        .child(div().mt(px(20.0)).child(tracked_line(
            tile.name.clone(),
            theme::HEADING_1,
            p.text_primary,
            window,
        )));
    let content = content
        .relative()
        .with_animation(
            SharedString::from(format!("curtain-content-{serial}")),
            Animation::new(theme::DURATION_MENU_IN).with_easing(ease.clone()),
            // `scaleIn` : GPUI ne met pas un élément à l'échelle — l'arrivée se joue en fondu et
            // en remontée de 2 points (l'écart d'une échelle de 0,96 sur ce bloc).
            |content, t| content.opacity(t).top(px(2.0 * (1.0 - t))),
        )
        .into_any_element();
    let screen = div()
        .id("profile-curtain")
        .occlude()
        .absolute()
        // Sous le bandeau des feux, jamais par-dessus (`ProfileCurtain.tsx` : `top: var(--hote-bandeau)`).
        .left_0()
        .right_0()
        .bottom_0()
        .top(theme::BAND_HEIGHT)
        .bg(p.surface_0)
        .flex()
        .items_center()
        .justify_center()
        .child(content);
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
