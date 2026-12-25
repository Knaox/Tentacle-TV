//! L'OUVERTURE, celle du mobile : le poulpe s'assemble pendant que l'app charge, appuie sur lecture, son écran s'allume
//! SUR LE PREMIER ÉCRAN de l'app — l'accueil, « Qui regarde ? », la connexion, l'app hors ligne — et la caméra plonge
//! dedans jusqu'à l'échelle 1. Pas de transition : on arrive dans l'écran.
//!
//! La chorégraphie n'est pas d'ici : `packages/shared/src/brandIntro/`, échantillonnée par
//! `apps/desktop/tools/gen-opening.mjs` (`score.rs`). Carnet : `docs/OUVERTURE.md`.
//!
//! Le contrat :
//! - la racine appelle `frame` à CHAQUE rendu : `under` se pose en premier, SOUS toute l'app, `over` en dernier ;
//! - l'app naît et se dessine entre les deux, sans rien attendre : la première image utile n'est pas retardée. Pas
//!   prête au moment d'appuyer, le poulpe attend sur son bouton, qui scintille — huit secondes au plus ;
//! - une fois par processus ; un clic ou une touche presse le pas jusqu'à l'arrivée ; mouvement réduit : pas
//!   d'ouverture, l'encre se fond dans l'app ;
//! - jamais sur un banc (sauf `TENTACLE_OPENING=1` ; `=8` : huit fois plus lente ; `=@1160,1600` : FIGÉE à ces instants,
//!   une touche mène au suivant, puis la joue), ni au retour d'une mise à jour, ni dans Octave, ni quand le réglage « Animation
//!   d'ouverture » est coupé sur l'appareil (`SETTING`) ;
//! - LE SON, le « ta-dum » du mobile, suit l'image : préparé quand elle commence (`kit::opening_sound`), lancé à l'heure de
//!   l'appui dès qu'elle est sûre, éteint si on presse le pas. Coupé par `SOUND_SETTING`, et sans l'ouverture il n'existe pas.
mod arrival;
mod camera;
mod clock;
mod figure;
mod frames;
mod lights;
mod logo;
mod outline;
#[rustfmt::skip]
mod score;
mod stage;
mod track;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Hsla, IntoElement, Pixels, Size, Subscription, Window, deferred, div, prelude::*, rgb};
use tentacle_gpui_kit::paint::ambient;
use tentacle_gpui_kit::{bench, device, first_screen, glass, launch_clock, opening_sound};

use camera::Plan;
use clock::Clock;
use frames::Frames;
use lights::Lights;
use logo::Logo;
use stage::Moment;

/// Le réglage d'appareil, le même que sur le mobile : absent ou `true`, elle se joue ; `false`, non.
pub(crate) const SETTING: &str = "tentacle_boot_intro";
/// « Son au démarrage », la clé du mobile : absent ou `true`, il se joue ; `false`, non.
const SOUND_SETTING: &str = "tentacle_boot_sound";
/// Mouvement réduit : l'encre se fond dans l'app.
const FADE: Duration = Duration::from_millis(240);
/// Le verre natif revient ce temps après l'arrivée. À la dernière image de la plongée, les précédentes sont encore en
/// route vers l'écran : un verre né à cet instant se posait UNE image avant la page découpée pour lui — la colonne
/// floutée sous elle-même, 8 ms (relevé image par image, `winrec`). Page au repos, tout change ensemble.
const GLASS_BACK: Duration = Duration::from_millis(80);

struct Play {
    clock: Clock,
    logo: Rc<Logo>,
    lights: Lights,
    frames: Frames,
    /// La fenêtre à l'image d'avant.
    window: Size<Pixels>,
    /// Banc : les instants où elle reste figée.
    frozen: Vec<f32>,
    /// Le son a reçu son heure.
    cued: bool,
    _keys: Subscription,
}

enum State {
    /// Pas encore dessinée : la première image lance l'horloge, pas l'ouverture de la fenêtre.
    Wanted,
    Playing(Box<Play>),
    Fading(Instant),
    Over,
}

thread_local! {
    /// De combien l'horloge est ralentie (un banc) ; 1 sinon.
    static SLOWED: Cell<f32> = const { Cell::new(1.0) };
    /// Banc : les instants où elle se fige.
    static FROZEN: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static STATE: RefCell<State> = const { RefCell::new(State::Over) };
}

/// L'encre de la nuit (`BOOT_INK` du mobile) : la première image, en clair comme en sombre.
fn ink() -> Hsla {
    rgb(0x000D_0B13).into()
}

/// Ce que la racine pose sous l'app et par-dessus.
pub(crate) struct Frame {
    pub under: AnyElement,
    pub over: AnyElement,
}

/// Au lancement, juste avant la fenêtre. `wanted` : ce lancement montre-t-il l'ouverture ?
pub(crate) fn begin(wanted: bool) {
    let args: Vec<String> = std::env::args().collect();
    let asked = std::env::var("TENTACLE_OPENING").ok();
    let moments: Vec<f32> = asked
        .as_deref()
        .and_then(|asked| asked.strip_prefix('@'))
        .map(|moments| moments.split(',').filter_map(|at| at.parse().ok()).collect())
        .unwrap_or_default();
    let speed = asked.as_deref().and_then(|value| value.parse::<f32>().ok());
    let bench_asks = speed.is_some() || !moments.is_empty();
    SLOWED.set(speed.unwrap_or(1.0).max(1.0));
    FROZEN.set(moments);
    if (wanted || bench_asks) && crate::update::resume_route(&args).is_none() {
        STATE.set(State::Wanted);
    }
}

/// Un banc a demandé à la voir.
pub(crate) fn on_a_bench() -> bool {
    std::env::var_os("TENTACLE_OPENING").is_some()
}

fn set_off(window: &mut Window, cx: &mut App) -> State {
    if device::get(SETTING, cx).as_deref() == Some("false") || arrival::in_octave(cx) {
        return State::Over;
    }
    if device::reduced_motion() {
        return State::Fading(Instant::now());
    }
    // Le verre natif se pose PAR-DESSUS la fenêtre, à l'échelle 1 : il attend l'arrivée, son habit le remplace.
    glass::hold(true);
    first_screen::opening_starts();
    // Ni ralentie ni figée (un banc) : le son ne sait jouer qu'à sa vitesse.
    let whole = SLOWED.get() <= 1.0 && FROZEN.with_borrow(Vec::is_empty);
    if whole && device::get(SOUND_SETTING, cx).as_deref() != Some("false") {
        opening_sound::prepare();
    }
    let keys = cx.intercept_keystrokes(|event, _, cx| {
        hurry(cx);
        // La touche qui la presse n'écrit rien dans l'app ; un raccourci (quitter, plein écran) garde son effet.
        let held = event.keystroke.modifiers;
        if !(held.platform || held.control || event.keystroke.key == "f11") {
            cx.stop_propagation();
        }
    });
    State::Playing(Box::new(Play {
        clock: Clock::new(Instant::now(), SLOWED.get()),
        logo: Rc::new(Logo::new()),
        lights: Lights::new(),
        frames: Frames::new(),
        window: window.viewport_size(),
        frozen: FROZEN.take(),
        cued: false,
        _keys: keys,
    }))
}

/// Un clic, une touche : le reste se joue en un instant.
fn hurry(cx: &mut App) {
    STATE.with_borrow_mut(|state| {
        if let State::Playing(play) = state {
            match play.frozen.len() {
                0 => {
                    play.clock.hurry(Instant::now());
                    opening_sound::cut();
                }
                1 => {
                    // Le dernier instant quitté : elle se joue, du début (pour la filmer depuis sa première image).
                    play.frozen.clear();
                    play.clock = Clock::new(Instant::now(), SLOWED.get());
                    play.frames = Frames::new();
                }
                _ => {
                    play.frozen.remove(0);
                }
            }
        }
    });
    cx.refresh_windows();
}

/// Arrivée : l'app est à l'échelle 1, les images de l'ouverture sont rendues, le verre revient.
fn land(play: Play, window: &mut Window, cx: &mut App) {
    launch_clock::mark("ouverture : arrivée");
    play.frames.log();
    play.lights.drop_from(window);
    cx.spawn(async move |cx| {
        cx.background_executor().timer(GLASS_BACK).await;
        cx.update(|cx| {
            glass::hold(false);
            // Les vues gardées en cache ont été peintes sans lui.
            cx.refresh_windows();
        });
    })
    .detach();
    first_screen::opening_lands(cx);
}

/// Une image de plus de l'ouverture, tant qu'elle se joue. À appeler à chaque rendu de la racine.
pub(crate) fn frame(window: &mut Window, cx: &mut App) -> Option<Frame> {
    let state = match STATE.replace(State::Over) {
        State::Over => return None,
        State::Wanted => set_off(window, cx),
        state => state,
    };
    match state {
        State::Playing(play) => playing(play, window, cx),
        State::Fading(since) => fading(since, window),
        State::Wanted | State::Over => None,
    }
}

fn fading(since: Instant, window: &mut Window) -> Option<Frame> {
    let left = 1.0 - since.elapsed().as_secs_f32() / FADE.as_secs_f32();
    if left <= 0.0 {
        return None;
    }
    STATE.set(State::Fading(since));
    window.request_animation_frame();
    Some(Frame {
        under: div().into_any_element(),
        over: div().absolute().inset_0().bg(ink()).opacity(left).into_any_element(),
    })
}

fn playing(mut play: Box<Play>, window: &mut Window, cx: &mut App) -> Option<Frame> {
    let now = Instant::now();
    let size = window.viewport_size();
    if size != std::mem::replace(&mut play.window, size) && play.clock.press_at().is_some() {
        // La fenêtre change pendant la plongée : on arrive aussitôt. Avant, le logo la suit.
        play.clock.hurry(now);
        opening_sound::cut();
    }
    play.frames.note(now, play.clock.scene);
    if let Some(at) = play.frozen.first() {
        play.clock.freeze(now, *at);
    } else if play.clock.tick(now, arrival::ready(cx)) {
        land(*play, window, cx);
        return None;
    }
    if let Some(press) = play.clock.press_at() {
        launch_clock::mark("ouverture : l'appui est sûr");
        if !std::mem::replace(&mut play.cued, true) {
            opening_sound::start(press - Duration::from_secs_f32(score::SOUND_LEAD / 1000.0));
        }
    }
    window.request_animation_frame();
    let plan = Plan::of(f32::from(size.width), f32::from(size.height));
    let moment = Moment {
        view: plan.view(play.clock.scene),
        scene: play.clock.scene,
        idle: play.clock.idle,
        idle_weight: play.clock.idle_weight,
    };
    let under = stage::below(moment, &play.logo, &play.lights, ambient::ink().into());
    let over = div()
        .id("opening")
        .absolute()
        .inset_0()
        .occlude()
        .children(bench::probe("opening"))
        .on_any_mouse_down(|_, _, cx| hurry(cx))
        .children(stage::above(moment, &play.logo, &play.lights));
    STATE.set(State::Playing(play));
    Some(Frame {
        under,
        // Après TOUT ce que la fenêtre dessine, menus et avis compris : eux aussi sont dans l'écran du poulpe.
        over: deferred(over).with_priority(usize::MAX).into_any_element(),
    })
}
