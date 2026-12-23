//! « CHANGER DE PROFIL » (`WhoIsWatchingHost.tsx`, `switchScreenStore.ts`) : « Qui regarde ? »
//! plein écran, posé SUR l'app (un calque de racine), ouvert depuis le menu du compte. Le même
//! écran qu'à l'ouverture — mêmes profils, même pavé, même case « Ne plus proposer » (cochée si
//! l'appareil ne propose déjà plus : la décocher puis choisir un profil REND la question à
//! l'ouverture, D-18) ; en plus, « Annuler » et Échap rendent la page telle qu'on l'avait
//! laissée — rien n'est démonté dessous.
//!
//! Durées de la référence : entrée `fadeIn 200ms`, sortie `opacity 150ms` (les fondus des modales).
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, AppContext, Entity, Global, IntoElement, ParentElement, Styled, Window,
    div, prelude::*,
};
use tentacle_gpui_kit::{layers, theme};

use super::screen::WhoIsWatching;

const ENTER: Duration = Duration::from_millis(200);
const EXIT: Duration = Duration::from_millis(150);
/// Sous le rideau d'arrivée (`z-[8000]` sous `z-[9000]`), au-dessus de tout le reste.
const RANK: u16 = layers::TOAST + 40;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Opening,
    Closing,
}

#[derive(Default)]
struct SwitchScreen {
    open: Option<(Entity<WhoIsWatching>, Phase)>,
    serial: usize,
}

impl Global for SwitchScreen {}

pub fn install(cx: &mut App) {
    cx.set_global(SwitchScreen::default());
    layers::register(cx, RANK, render);
}

/// Ouvre l'écran (rien s'il l'est déjà).
pub fn open(window: &mut Window, cx: &mut App) {
    open_on(None, window, cx);
}

/// Le même, sur un profil déjà désigné : son code, ou son ouverture.
pub(super) fn open_on(wanted: Option<String>, window: &mut Window, cx: &mut App) {
    if cx
        .try_global::<SwitchScreen>()
        .is_some_and(|screen| screen.open.is_some())
    {
        return;
    }
    let mode = super::mode_of(cx);
    let view = cx.new(|cx| {
        let mut screen = WhoIsWatching::switching(mode, window, cx);
        screen.wanted = wanted;
        screen
    });
    let screen = cx.default_global::<SwitchScreen>();
    screen.serial += 1;
    screen.open = Some((view, Phase::Opening));
    cx.refresh_windows();
}

/// L'écran est-il ouvert ?
pub fn is_open(cx: &App) -> bool {
    cx.try_global::<SwitchScreen>()
        .is_some_and(|screen| screen.open.is_some())
}

/// « Annuler », Échap, son propre profil retrouvé : l'écran s'efface (150 ms) sur la page.
pub fn close(cx: &mut App) {
    let serial = {
        let screen = cx.default_global::<SwitchScreen>();
        let Some(open) = screen.open.as_mut() else { return };
        open.1 = Phase::Closing;
        screen.serial
    };
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(EXIT).await;
        cx.update(|cx| {
            let screen = cx.default_global::<SwitchScreen>();
            if screen.serial == serial {
                screen.open = None;
            }
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Retiré d'un coup : le rideau d'arrivée le couvre déjà.
pub fn dismiss(cx: &mut App) {
    cx.default_global::<SwitchScreen>().open = None;
    cx.refresh_windows();
}

fn render(_: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let screen = cx.try_global::<SwitchScreen>()?;
    let (view, phase) = screen.open.clone()?;
    let serial = screen.serial;
    // Toute la fenêtre, feux de macOS compris : les portraits vont bord à bord. Les gestes, eux, se
    // posent à côté des feux (`view.rs`, D-28).
    let body = div()
        .id("profile-switch-screen")
        .occlude()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .top_0()
        .bg(theme::palette().surface_0)
        .child(view);
    let ease = theme::ease_out();
    Some(match phase {
        Phase::Opening => body
            .with_animation(
                ("profile-switch-in", serial),
                Animation::new(ENTER).with_easing(ease),
                |body, t| body.opacity(t),
            )
            .into_any_element(),
        Phase::Closing => body
            .with_animation(
                ("profile-switch-out", serial),
                Animation::new(EXIT).with_easing(ease),
                |body, t| body.opacity(1.0 - t),
            )
            .into_any_element(),
    })
}
