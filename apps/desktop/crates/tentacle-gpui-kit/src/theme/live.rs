//! LA PEAU EN COURS et le passage de l'une à l'autre : le thème au repos, le film qui l'éclaire, ce
//! que l'utilisateur veut qu'il se passe entre eux. `palette()` rend le résultat à toute l'app sans
//! qu'aucun écran ne le sache.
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
    shown: Pair,
    passage: Option<Passage>,
}

impl State {
    fn target(&self) -> Pair {
        Pair {
            page: Look::page(self.theme, self.film, self.mode),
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
            shown: Pair { page: Look::video(None), frame: Look::video(None) },
            passage: None,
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
    STATE.with_borrow_mut(|state| {
        state.theme = theme;
        state.passage = None;
        state.shown = state.target();
        wear(state);
    });
    cx.refresh_windows();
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
mod tests {
    use super::*;

    const FILM: Skin = Skin::new(208.0, 0.062, 32.0, 0.165, 0.72);

    #[gpui::test]
    fn a_film_comes_and_goes_and_leaves_the_theme(cx: &mut gpui::TestAppContext) {
        crate::device::set_reduced_motion(false);
        cx.update(|cx| {
            start(Skin::BRAND, FilmMode::Blend);
            let rest = skin();
            assert_eq!(rest, Skin::BRAND.quiet());
            set_film(Some(FILM), cx);
            let begin = Instant::now();
            assert!(advance(begin));
            // Au départ, l'écran est encore au thème ; la fin est celle du film, exactement.
            assert_eq!(skin(), rest);
            advance(begin + PASSAGE / 3);
            assert!(moving() && skin() != rest && skin() != FILM.stage());
            // Le film s'en va en plein passage : on repart de ce qui est à l'écran, sans saut.
            let on_screen = skin();
            set_film(None, cx);
            advance(begin + PASSAGE);
            assert_eq!(skin(), on_screen);
            advance(begin + PASSAGE * 2);
            assert!(!moving());
            assert_eq!(skin(), rest);
            // Plus rien ne bouge : plus rien ne se redessine.
            assert!(!advance(begin + PASSAGE * 3));
        });
    }

    #[gpui::test]
    fn the_frame_keeps_the_theme_unless_the_film_takes_it(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            start(Skin::BRAND, FilmMode::Blend);
            set_film(Some(FILM), cx);
            let frame = |mode| Look::frame(Skin::BRAND, Some(FILM), mode).skin;
            assert_eq!(frame(FilmMode::Blend), Skin::BRAND);
            assert_eq!(frame(FilmMode::Keep), Skin::BRAND);
            assert_eq!(frame(FilmMode::Take), FILM);
        });
    }

    #[test]
    fn a_passage_starts_at_zero_and_ends_at_the_last_step() {
        let pair = Pair {
            page: Look::video(None),
            frame: Look::video(None),
        };
        let passage = Passage {
            from: pair,
            to: pair,
            length: PASSAGE,
            start: None,
            step: -1,
        };
        assert_eq!(passage.step_at(Duration::ZERO), (0, false));
        assert_eq!(passage.step_at(PASSAGE), (STEPS as i32, true));
        // `ease-out` : plus de la moitié du chemin au quart du temps.
        assert!(passage.step_at(PASSAGE / 4).0 > STEPS as i32 / 2);
    }
}
