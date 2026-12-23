//! L'OUVERTURE EN RIDEAUX DE COULEURS : au lancement, des bandes montent et descendent, se referment
//! autour de la mascotte et du nom, puis s'ouvrent sur l'app. Sans son.
//!
//! Le contrat :
//! - la racine appelle `layer` à CHAQUE rendu, en dernier : ce qu'elle rend couvre toute la fenêtre ;
//! - l'app naît et se dessine DESSOUS, sans rien attendre d'elle : la première image utile n'est pas
//!   retardée (`launch_clock`). L'ouverture ne charge rien ; elle ne suit que l'horloge, donc finit même
//!   si le serveur ne répond pas ;
//! - une fois par processus ; un clic ou une touche la passe ; mouvement réduit : un simple fondu ;
//! - jamais sur un banc (sauf `TENTACLE_OPENING=1` ; `=8` : huit fois plus lente, pour la capturer), ni au retour d'une mise à jour, ni quand le réglage
//!   « Animation d'ouverture » est coupé sur l'appareil (`SETTING`).
mod colors;
mod curtains;
mod timeline;

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, IntoElement, Rgba, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::paint::ambient;
use tentacle_gpui_kit::{bench, device, icons, theme};

use timeline::Moment;

/// Le réglage d'appareil, le même que sur le mobile : absent ou `true`, elle se joue ; `false`, non.
pub(crate) const SETTING: &str = "tentacle_boot_intro";
/// Un geste la passe : elle s'efface en ce temps.
const SKIP: Duration = Duration::from_millis(120);

struct Play {
    /// La première image dessinée : c'est elle qui lance l'horloge, pas l'ouverture de la fenêtre.
    since: Instant,
    skipped: Option<Instant>,
    /// Les couleurs des bandes, choisies à la première bande.
    colors: Option<Vec<Rgba>>,
    _keys: Subscription,
}

thread_local! {
    static WANTED: Cell<bool> = const { Cell::new(false) };
    /// De combien l'horloge est ralentie (un banc) ; 1 sinon.
    static SLOWED: Cell<f32> = const { Cell::new(1.0) };
    static PLAY: RefCell<Option<Play>> = const { RefCell::new(None) };
}

/// Au lancement, juste avant la fenêtre. `wanted` : ce lancement montre-t-il l'ouverture ?
pub(crate) fn begin(wanted: bool) {
    let args: Vec<String> = std::env::args().collect();
    let bench_asks = std::env::var("TENTACLE_OPENING")
        .ok()
        .and_then(|value| value.parse::<f32>().ok());
    SLOWED.set(bench_asks.unwrap_or(1.0).max(1.0));
    WANTED.set((wanted || bench_asks.is_some()) && crate::update::resume_route(&args).is_none());
}

fn set_off(cx: &mut App) -> Play {
    let keys = cx.intercept_keystrokes(|_, _, cx| {
        if skip(cx) {
            // La touche qui la passe n'écrit rien dans l'app.
            cx.stop_propagation();
        }
    });
    Play {
        since: Instant::now(),
        skipped: None,
        colors: None,
        _keys: keys,
    }
}

/// Un geste : elle s'efface. Faux si elle ne se joue pas (ou plus).
fn skip(cx: &mut App) -> bool {
    let first = PLAY.with_borrow_mut(|play| match play {
        Some(play) if play.skipped.is_none() => {
            play.skipped = Some(Instant::now());
            true
        }
        _ => false,
    });
    if first {
        cx.refresh_windows();
    }
    first
}

/// Finie : la racine ne la redemande plus.
fn end() {
    WANTED.set(false);
    // L'abonnement au clavier tombe avec elle.
    PLAY.take();
}

/// Son calque, tant qu'elle se joue.
pub(crate) fn layer(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    if !WANTED.get() {
        return None;
    }
    let started = PLAY.with_borrow(Option::is_some);
    if !started {
        if device::get(SETTING, cx).as_deref() == Some("false") {
            end();
            return None;
        }
        let play = set_off(cx);
        PLAY.set(Some(play));
    }
    let still = device::reduced_motion();
    let (elapsed, skipped) = PLAY.with_borrow(|play| {
        play.as_ref().map_or((Duration::MAX, None), |play| {
            (
                play.since.elapsed().div_f32(SLOWED.get()),
                play.skipped.map(|at| at.elapsed()),
            )
        })
    });
    let leaving = skipped.map_or(0.0, |since| since.as_secs_f32() / SKIP.as_secs_f32());
    let length = if still { timeline::FADE } else { timeline::LENGTH };
    if elapsed >= length || leaving >= 1.0 {
        end();
        return None;
    }
    window.request_animation_frame();
    let moment = Moment::at(elapsed);
    let shown = 1.0 - leaving;
    let screen = div()
        .id("opening")
        .absolute()
        .inset_0()
        .occlude()
        .children(bench::probe("opening"))
        .on_any_mouse_down(|_, _, cx| {
            skip(cx);
        });
    if still {
        let left = 1.0 - elapsed.as_secs_f32() / timeline::FADE.as_secs_f32();
        return Some(
            screen
                .bg(ambient::ink())
                .opacity(shown * left)
                .child(emblem(1.0, window, cx))
                .into_any_element(),
        );
    }
    let colors = PLAY.with_borrow_mut(|play| {
        let play = play.as_mut()?;
        if play.colors.is_none() && moment.bands_started() {
            play.colors = Some(colors::bands());
        }
        play.colors.clone()
    });
    Some(
        screen
            .opacity(shown)
            .child(curtains::curtains(moment, colors.unwrap_or_default(), window))
            .child(emblem(moment.emblem(), window, cx))
            .into_any_element(),
    )
}

/// La mascotte et le nom, au milieu.
fn emblem(opacity: f32, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let frame = curtains::Frame::of(window.viewport_size());
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .opacity(opacity)
        .text_color(theme::palette().text_primary)
        .child(icons::mascot(px(frame.mascot), cx))
        .child(title("Tentacle TV", TitleSize::D1).max_width(px(frame.width - 24.0)))
}
