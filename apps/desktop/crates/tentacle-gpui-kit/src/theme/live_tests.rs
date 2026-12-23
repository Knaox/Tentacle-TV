//! Les essais du passage d'une peau à l'autre (`live.rs`).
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

#[gpui::test]
fn a_page_can_wear_the_theme_at_full_voice(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        start(Skin::BRAND, FilmMode::Blend);
        let target = || STATE.with_borrow(|state| state.target().page.skin);
        assert_eq!(target(), Skin::BRAND.quiet());
        set_own(true, cx);
        assert_eq!(target(), Skin::BRAND);
        // Un film l'emporte ; parti, la page retrouve sa voix, jusqu'à la navigation.
        set_film(Some(FILM), cx);
        assert_eq!(target(), FILM.stage());
        set_film(None, cx);
        assert_eq!(target(), Skin::BRAND);
        set_own(false, cx);
        assert_eq!(target(), Skin::BRAND.quiet());
    });
}
