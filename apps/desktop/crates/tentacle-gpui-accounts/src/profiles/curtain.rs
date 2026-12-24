//! Le RIDEAU d'ARRIVÉE dans un profil : son portrait à toute la fenêtre et son nom — la colonne choisie
//! s'est ouverte, il la prolonge. L'app du profil se pose DESSOUS (l'accueil demande ses rangées), puis
//! le rideau se lève. Rien de l'ancien profil ne se voit entre les deux, et aucune attente ne se montre
//! (D-8).
//!
//! Puis le portrait SE RANGE : de toute la fenêtre à l'avatar au pied de la colonne, pendant que l'app monte autour de
//! lui (`kit::motion::homecoming`). L'app se clique dès la première image.
//!
//! Durées : sur la colonne ouverte, il est la même image et la remplace d'un coup ; d'un code tapé, il se fond en 90 ms.
//! Tenu au moins 100 ms, puis jusqu'au calme du réseau, 650 ms au plus. Mouvement réduit : il se lève en 260 ms.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, Corners, Global, IntoElement, ParentElement, Pixels, SceneFade,
    SharedString, Size, Styled, Window, canvas, div, fill, point, prelude::*, px, size,
};
use tentacle_gpui_kit::motion::homecoming::{self, Homecoming};
use tentacle_gpui_kit::motion::plane::{Shown, onto, plane};
use tentacle_gpui_kit::{activity, layers, page, theme};

use super::column::foot;
use super::letter::initial;
use super::model::Tile;
use super::portrait::{Room, foot_veil, full_picture, paper, portrait};
use super::strips;
use super::view::NAME_BOTTOM;

const FALL: Duration = Duration::from_millis(90);
const HOLD: Duration = Duration::from_millis(100);
/// On regarde si la page est prête à ce rythme.
const LOOK: Duration = Duration::from_millis(16);
const IDLE_TIMEOUT: Duration = Duration::from_millis(650);
/// La sortie de la page quittée (`PAGE_HOLD_*` de la coquille) : au plus ce temps de plus.
const EXIT_TIMEOUT: Duration = Duration::from_millis(1600);
const LIFT: Duration = Duration::from_millis(260);
/// Le portrait est rangé bien avant ; il ne se dessine plus dès qu'il y est.
const PUT_AWAY: Duration = Duration::from_millis(1200);
/// Au-dessus de tout (`z-[9000]`), avis compris.
const RANK: u16 = layers::TOAST + 50;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Falling,
    /// Il tient l'écran.
    Down,
    /// Il se fond (mouvement réduit).
    Leaving,
    /// Il se range en avatar.
    Landing,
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

/// Le rideau tombe au nom de ce profil ; il se lèvera seul sur ce qui s'est posé dessous. `open` : son portrait tient
/// déjà toute la fenêtre, le rideau en est la suite. Rend ce qu'il met à la couvrir.
pub fn fall(tile: Tile, open: bool, cx: &mut App) -> Duration {
    let (phase, falls) = if open {
        (Phase::Down, Duration::ZERO)
    } else {
        (Phase::Falling, FALL)
    };
    let serial = {
        let curtain = cx.default_global::<Curtain>();
        curtain.serial += 1;
        curtain.shown = Some((tile, phase));
        curtain.serial
    };
    homecoming::cover(true);
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(falls + HOLD).await;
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
            cx.background_executor().timer(LOOK).await;
            waited += LOOK;
        }
        let (phase, length) = if cx.update(|_| homecoming::begin()) {
            (Phase::Landing, PUT_AWAY)
        } else {
            (Phase::Leaving, LIFT + Duration::from_millis(40))
        };
        if !set_phase(cx, serial, Some(phase)) {
            return;
        }
        cx.background_executor().timer(length).await;
        if set_phase(cx, serial, None) {
            cx.update(super::offer::reconsider);
        }
    })
    .detach();
    falls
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
        homecoming::cover(false);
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
        opens: None,
    };
    if phase == Phase::Landing {
        return homecoming::now().map(|home| landing(tile, home, room, window, cx));
    }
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
        Phase::Down => screen.into_any_element(),
        Phase::Leaving => screen
            .with_animation(
                SharedString::from(format!("curtain-lift-{serial}")),
                Animation::new(LIFT).with_easing(ease),
                |screen, t| screen.opacity(1.0 - t),
            )
            .into_any_element(),
        Phase::Landing => return None,
    })
}

/// Le portrait, en route vers le rond du compte : sa photo recadrée, ou son initiale, dans un cadre qui s'arrondit.
fn landing(tile: Tile, home: Homecoming, room: Room, window: &mut Window, cx: &mut App) -> AnyElement {
    let viewport = window.viewport_size();
    let whole = Bounds::new(point(px(0.0), px(0.0)), viewport);
    let (frame, radius) = home.portrait(viewport);
    let opacity = home.portrait_opacity();
    let carried = |opacity: f32| Shown {
        zoom: Some(onto(whole, frame, frame.size.height / viewport.height, frame)),
        opacity,
        ..Shown::PLAIN
    };
    let picture = full_picture(&tile, room, window, cx);
    let letter = picture.is_none().then(|| {
        let letter = initial(&tile, room.column, room.height);
        plane(carried(opacity), div().absolute().inset_0().child(letter))
    });
    let paper = paper(&tile);
    let paint = move |_, (), window: &mut Window, _: &mut App| {
        window.set_scene_fade(Some(SceneFade { opacity, marks: None }));
        let corners = Corners::all(radius);
        window.paint_quad(fill(frame, paper).corner_radii(corners));
        if let Some(picture) = picture {
            let pixels = picture.size(0).map(|side| side.0 as f32);
            let shown = covering(frame, size(px(pixels.width), px(pixels.height)));
            let _ = window.paint_image(frame, shown, corners, picture, 0, false);
        }
        window.set_scene_fade(None);
    };
    let words = div().absolute().inset_0().child(foot_veil()).child(foot(
        &quiet(tile),
        viewport.width - px(80.0),
        NAME_BOTTOM,
        false,
        window,
    ));
    div()
        .absolute()
        .inset_0()
        .child(canvas(|_, _, _| (), paint).absolute().size_full())
        .children(letter)
        .child(plane(carried(home.words_opacity()), words))
        .into_any_element()
}

/// Où poser l'image entière, au milieu, pour qu'elle couvre ce cadre.
fn covering(frame: Bounds<Pixels>, image: Size<Pixels>) -> Bounds<Pixels> {
    let scale = (frame.size.width / image.width).max(frame.size.height / image.height);
    Bounds::centered_at(frame.center(), size(image.width * scale, image.height * scale))
}

/// Le profil qui arrive : son nom seul, plus rien à savoir avant de l'ouvrir.
pub(super) fn quiet(mut tile: Tile) -> Tile {
    tile.needs_pin = false;
    tile.locked = false;
    tile.caption = None;
    tile
}
