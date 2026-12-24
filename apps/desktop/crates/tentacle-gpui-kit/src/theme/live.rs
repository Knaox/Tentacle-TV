//! LA PEAU EN COURS et le passage de l'une à l'autre : le thème au repos, le film qui l'éclaire, ce que
//! l'utilisateur veut entre eux. `palette()` rend le résultat à toute l'app, aucun écran ne le sait.
//!
//! Le passage dure 700 ms, en `ease-out`, par le plus court chemin des teintes, et repart de ce qui
//! est À L'ÉCRAN quand on l'interrompt. La racine le mène (`drive`) : une image complète seulement
//! quand les couleurs ont bougé d'un pas visible, rien du tout quand rien ne bouge. Mouvement
//! réduit : les couleurs changent d'un coup.
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use gpui::{App, Rgba, Window};

use super::dress::{self, FilmMode, Look, Worn};
use super::oklch::oklch;
use super::skin::Skin;

/// Le passage d'une peau à l'autre.
pub const PASSAGE: Duration = Duration::from_millis(700);
/// Les pas d'un passage : au-delà, l'œil ne voit plus la marche.
const STEPS: f32 = 48.0;

/// La page et le cadre, tels qu'on les voit.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair {
    page: Look,
    frame: Look,
}

impl Pair {
    fn mix(self, to: Self, t: f32) -> Self {
        Self {
            page: self.page.mix(to.page, t),
            frame: self.frame.mix(to.frame, t),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Passage {
    from: Pair,
    to: Pair,
    length: Duration,
    /// Posé à la PREMIÈRE image du passage : une page lente à naître n'en mange pas le début.
    start: Option<Instant>,
    step: i32,
}

impl Passage {
    /// Le pas atteint après `elapsed`, et si c'est le dernier. PUR.
    fn step_at(&self, elapsed: Duration) -> (i32, bool) {
        if elapsed >= self.length {
            return (STEPS as i32, true);
        }
        let t = elapsed.as_secs_f32() / self.length.as_secs_f32();
        ((super::ease_out()(t) * STEPS).round() as i32, false)
    }
}

struct State {
    theme: Skin,
    mode: FilmMode,
    film: Option<Skin>,
    /// La page porte le thème à PLEINE voix (`film::own_theme`).
    own: bool,
    shown: Pair,
    passage: Option<Passage>,
    /// Les couleurs suivent la main (`show_theme`) : rien d'autre ne doit partir en fondu derrière elles.
    by_hand: bool,
}

impl State {
    fn target(&self) -> Pair {
        let page = if self.own && self.film.is_none() {
            Look::frame(self.theme, None, self.mode)
        } else {
            Look::page(self.theme, self.film, self.mode)
        };
        Pair {
            page,
            frame: Look::frame(self.theme, self.film, self.mode),
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new({
        let mut state = State {
            theme: Skin::BRAND,
            mode: FilmMode::default(),
            film: None,
            own: false,
            shown: Pair { page: Look::video(None), frame: Look::video(None) },
            passage: None,
            by_hand: false,
        };
        state.shown = state.target();
        state
    });
    /// La racine mène un passage (une seule chaîne d'images à la fois).
    static DRIVING: Cell<bool> = const { Cell::new(false) };
}

/// Le thème de l'utilisateur, au repos.
pub fn theme() -> Skin {
    STATE.with_borrow(|state| state.theme)
}

/// Le film à l'écran, s'il y en a un.
pub fn film() -> Option<Skin> {
    STATE.with_borrow(|state| state.film)
}

pub fn film_mode() -> FilmMode {
    STATE.with_borrow(|state| state.mode)
}

/// Le bord gauche d'une scène (`--edge`) : il se souvient de la colonne, sauf si le film prend tout.
pub(crate) fn edge() -> Rgba {
    STATE.with_borrow(|state| match (state.film, state.mode) {
        (Some(_), FilmMode::Keep | FilmMode::Blend) => {
            oklch(0.2, (state.theme.chroma * 1.25).min(0.1), state.theme.hue, 1.0)
        }
        _ => super::page_palette().surface_0,
    })
}

/// La peau que la page porte à cette image (en route pendant un passage).
pub fn skin() -> Skin {
    STATE.with_borrow(|state| state.shown.page.skin)
}

/// Les couleurs sont-elles en train de changer ?
pub fn moving() -> bool {
    STATE.with_borrow(|state| state.passage.is_some())
}

/// Vers quelle peau la page est en route, et où elle en est (parts du temps du passage) ; `None` : au repos.
pub(crate) fn heading() -> Option<(Skin, f32)> {
    STATE.with_borrow(|state| {
        let passage = state.passage?;
        let gone = passage.start.map_or(Duration::ZERO, |start| start.elapsed());
        let t = gone.as_secs_f32() / passage.length.as_secs_f32().max(0.001);
        Some((passage.to.page.skin, t.min(1.0)))
    })
}

/// Les couleurs suivent-elles un curseur qu'on tire ? Les lumières du fond aussi, alors, sans fondu.
pub(crate) fn by_hand() -> bool {
    STATE.with_borrow(|state| state.by_hand)
}

/// L'utilisateur change de thème.
pub fn set_theme(theme: Skin, cx: &mut App) {
    change(cx, |state| state.theme = theme);
}

/// L'utilisateur change ce qui se passe avec un film.
pub fn set_film_mode(mode: FilmMode, cx: &mut App) {
    change(cx, |state| state.mode = mode);
}

/// Un film paraît à l'écran (la page prend ses couleurs), ou n'y est plus (`None`).
pub fn set_film(film: Option<Skin>, cx: &mut App) {
    change(cx, |state| state.film = film);
}

/// La page porte le thème entier, pas sa version discrète. Un film l'emporte.
pub(crate) fn set_own(own: bool, cx: &mut App) {
    change(cx, |state| state.own = own);
}

/// Avant la première image : le thème de l'utilisateur, sans passage.
pub fn start(theme: Skin, mode: FilmMode) {
    STATE.with_borrow_mut(|state| {
        state.theme = theme;
        state.mode = mode;
        state.passage = None;
        state.shown = state.target();
        wear(state);
    });
}

/// Un thème montré TOUT DE SUITE (un curseur qu'on tire) : pas de passage à courir après la main.
pub fn show_theme(theme: Skin, cx: &mut App) {
    let changed = STATE.with_borrow_mut(|state| {
        // La main a bougé de côté : la même valeur ne redessine rien.
        if state.theme == theme && state.passage.is_none() {
            return false;
        }
        state.theme = theme;
        state.passage = None;
        state.by_hand = true;
        state.shown = state.target();
        wear(state);
        true
    });
    if changed {
        cx.refresh_windows();
    }
}

fn change(cx: &mut App, edit: impl FnOnce(&mut State)) {
    let length = if crate::device::reduced_motion() {
        Duration::ZERO
    } else {
        PASSAGE
    };
    let changed = STATE.with_borrow_mut(|state| {
        edit(state);
        let to = state.target();
        // Déjà là, ou déjà en route vers là : un film redit à chaque rendu ne relance rien.
        let going = state.passage.map_or(state.shown, |passage| passage.to);
        if going == to {
            return false;
        }
        state.by_hand = false;
        state.passage = Some(Passage {
            from: state.shown,
            to,
            length,
            start: None,
            step: -1,
        });
        true
    });
    if changed {
        cx.refresh_windows();
    }
}

fn wear(state: &State) {
    dress::wear(Worn::new(state.shown.page, state.shown.frame, state.film));
}

/// Avance le passage jusqu'à `now` ; rend vrai si les couleurs ont bougé.
fn advance(now: Instant) -> bool {
    STATE.with_borrow_mut(|state| {
        let Some(mut passage) = state.passage else {
            return false;
        };
        let start = *passage.start.get_or_insert(now);
        let (step, last) = passage.step_at(now.saturating_duration_since(start));
        let moved = step != passage.step;
        passage.step = step;
        state.passage = (!last).then_some(passage);
        if moved || last {
            state.shown = if last {
                passage.to
            } else {
                passage.from.mix(passage.to, step as f32 / STEPS)
            };
            wear(state);
        }
        moved || last
    })
}

/// Le passage en cours se finit TOUT DE SUITE : pendant un voyage (`shell/voyage`), la page qui grandit porte déjà ses
/// couleurs, et c'est elle qui les répand — un passage par-dessus redessinerait tout à chaque image, pour rien.
pub fn finish(cx: &mut App) {
    let ended = STATE.with_borrow_mut(|state| {
        let passage = state.passage.take()?;
        state.shown = passage.to;
        wear(state);
        Some(())
    });
    if ended.is_some() {
        cx.refresh_windows();
    }
}

/// La racine l'appelle à chaque rendu : un passage en cours se poursuit d'image en image, puis tout
/// s'arrête.
pub fn drive(window: &mut Window) {
    if moving() && !DRIVING.replace(true) {
        window.on_next_frame(step);
    }
}

fn step(window: &mut Window, cx: &mut App) {
    if advance(Instant::now()) {
        cx.refresh_windows();
    }
    if moving() {
        window.on_next_frame(step);
    } else {
        DRIVING.set(false);
    }
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
