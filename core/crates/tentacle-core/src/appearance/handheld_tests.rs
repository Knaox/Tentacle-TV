//! Les couleurs que seul un téléphone ou une tablette porte (`handheld.rs`, `colors.rs`).
use super::super::color::Srgb;
use super::super::colors::Schemes;
use super::super::oklch::{READABLE, contrast, lch, over, turn};
use super::super::themes;
use super::*;

/// « Tout brun », et deux films presque sans couleur.
const BROWN: Skin = Skin::new(48.0, 0.085, 50.0, 0.17, 0.77);
const NIGHT: Skin = Skin::new(240.0, 0.02, 245.0, 0.022, 0.87);

fn worn(film: Option<Skin>, mode: FilmMode) -> Schemes {
    Schemes::of(&Handheld::of(Place::Page, Skin::BRAND, film, mode))
}

/// Des films de toutes les teintes, du gris au plus franc.
fn films() -> Vec<Skin> {
    let mut all = vec![Skin::GRAPHITE, NIGHT, BROWN];
    for hue in (0..360).step_by(24) {
        for (chroma, key_chroma) in [(0.012, 0.022), (0.03, 0.06), (0.06, 0.085), (0.085, 0.15), (0.1, 0.2)] {
            for key_light in [0.67, 0.87] {
                let hue = hue as f32;
                all.push(Skin::new(hue, chroma, hue + 140.0, key_chroma, key_light).clamped());
            }
        }
    }
    all
}

#[test]
fn a_film_without_color_ends_its_gesture_in_the_softened_theme() {
    for film in [NIGHT, Skin::GRAPHITE] {
        let schemes = worn(Some(film), FilmMode::Blend);
        for colors in [schemes.dark, schemes.light] {
            let stops = colors.action.stops.map(Srgb::to_hex);
            assert_eq!(stops, ["#7c3aed", "#993ad0", "#ae3cb0", "#ba4291", "#c04d76"]);
        }
    }
}

#[test]
fn a_gesture_changes_nothing_for_a_film_that_has_its_color() {
    for film in films().into_iter().filter(|film| film.key_chroma >= OWN_COLOR) {
        let hand = Handheld::of(Place::Page, Skin::BRAND, Some(film), FilmMode::Blend).look;
        assert_eq!(hand, Look::page(Skin::BRAND, Some(film), FilmMode::Blend));
    }
}

#[test]
fn every_gesture_reads_in_white_and_its_color_never_jumps() {
    for theme in &themes::READY {
        for film in films() {
            let action = Handheld::of(Place::Page, theme.skin, Some(film), FilmMode::Blend)
                .look
                .action[0];
            for i in 0..=8 {
                assert!(contrast(action.ink, action.at(i as f32 / 8.0)) >= 4.5, "{film:?}");
            }
        }
        // Du gris au franc, l'arrivée glisse : deux films voisins n'ont pas deux boutons.
        let end = |milli: i32| {
            let film = Skin {
                key_chroma: milli as f32 / 1000.0,
                ..NIGHT
            };
            Handheld::of(Place::Page, theme.skin, Some(film), FilmMode::Blend)
                .look
                .action[0]
                .end
        };
        for milli in 1..120 {
            let (a, b) = (end(milli - 1), end(milli));
            let step = (a.r - b.r).abs().max((a.g - b.g).abs()).max((a.b - b.b).abs());
            assert!(step < 0.06, "{} à {milli} : {step}", theme.id);
        }
    }
}

#[test]
fn a_vivid_film_does_not_flood_a_light_page() {
    let page = worn(Some(BROWN), FilmMode::Blend).light;
    let calm = lch(page.palette.surface_0);
    assert!((calm.chroma - 0.024).abs() < 0.001, "{calm:?}");
    assert!((lch(page.palette.surface_1).chroma - 0.017).abs() < 0.001);
    // Au plus près : ni la clarté, ni les encres, ni la couleur vive, ni le sombre.
    let own = BROWN.stage().palette(true);
    assert!((calm.light - lch(own.surface_0).light).abs() < 0.002);
    assert_eq!(
        (page.palette.text_primary, page.palette.accent),
        (own.text_primary, own.accent)
    );
    assert_eq!(page.palette.surface_sheet, page.palette.surface_1);
    assert_eq!(
        worn(Some(BROWN), FilmMode::Blend).dark.palette,
        BROWN.stage().palette(false)
    );
}

#[test]
fn a_chosen_theme_keeps_its_full_voice() {
    for theme in &themes::READY {
        for (place, film, mode) in [
            (Place::Own, None, FilmMode::Blend),
            (Place::Page, Some(BROWN), FilmMode::Keep),
            (Place::Frame, Some(BROWN), FilmMode::Blend),
        ] {
            let hand = Handheld::of(place, theme.skin, film, mode);
            assert_eq!(hand.look, Look::of(place, theme.skin, film, mode));
            assert_eq!(hand.palette(true), theme.skin.palette(true), "{}", theme.id);
        }
    }
}

#[test]
fn every_text_still_reads_on_the_calmer_grounds() {
    for film in films() {
        let p = worn(Some(film), FilmMode::Blend).light.palette;
        for ground in [p.surface_0, p.surface_1, p.surface_2, p.surface_3] {
            for ink in [p.text_primary, p.text_secondary, p.text_tertiary, p.text_quaternary] {
                assert!(contrast(ink, ground) >= 4.5, "{film:?}");
            }
        }
        for ground in [p.surface_0, p.surface_1] {
            assert!(contrast(p.accent, over(p.accent_soft, ground)) >= 4.5, "{film:?}");
        }
    }
}

#[test]
fn in_the_light_a_scene_keeps_the_color_of_its_film() {
    for skin in films().into_iter().chain(themes::READY.map(|theme| theme.skin)) {
        let schemes = Schemes::of(&Handheld::of(Place::Own, skin, None, FilmMode::Blend));
        let (night, day) = (schemes.dark.material.stage, schemes.light.material.stage);
        assert_eq!(night, schemes.dark.palette.surface_0);
        assert!((lch(day).light - 0.28).abs() < 0.003);
        if skin.chroma > 0.02 {
            assert!(turn(skin.hue, lch(day).hue).abs() < 4.0, "{skin:?}");
        }
        assert!(contrast(schemes.light.material.on_media, day) >= 7.0);
        assert!(contrast(schemes.dark.palette.text_tertiary, day) >= READABLE);
    }
}

#[test]
fn the_light_glass_is_a_panel_and_its_star_is_seen() {
    let schemes = worn(None, FilmMode::Blend);
    let (panel, material) = (schemes.light.palette.surface_1, schemes.light.material);
    assert_eq!(
        (material.glass, material.glass_bar),
        (panel.fade(0.66), panel.fade(0.78))
    );
    assert_eq!(material.glass_solid, panel.fade(0.96));
    assert_eq!(schemes.dark.material.star.to_hex(), "#ffd166");
    assert!(contrast(material.star, schemes.light.palette.surface_0) >= 3.0);
    let own = Schemes::of(&Handheld::of(Place::Own, Skin::BRAND, None, FilmMode::Blend)).light;
    let written = [own.material.glass, own.material.glass_bar, own.material.glass_solid].map(Srgb::to_hex);
    assert_eq!(written, ["#f1edfda8", "#f1edfdc7", "#f1edfdf5"]);
}
