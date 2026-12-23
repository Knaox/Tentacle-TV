//! AUCUNE PEAU N'EST ILLISIBLE : toutes celles qu'un curseur, un code ou une image peuvent donner
//! (plus de deux mille), en sombre et en clair. Aucun texte ni bouton sous 4,5:1.
use gpui::Rgba;

use super::action::Action;
use super::dress::{Dress, FilmMode, Look};
use super::generated::tokens::Palette;
use super::oklch::{contrast, over};
use super::skin::Skin;
use super::{ThemeMode, themes};

const AA: f32 = 4.5;
const BOTH: [ThemeMode; 2] = [ThemeMode::Dark, ThemeMode::Light];

/// Le pire de ce qu'on a vu, et où.
#[derive(Default)]
struct Worst(Option<(f32, String)>);

impl Worst {
    fn see(&mut self, what: &str, skin: Skin, mode: ThemeMode, ink: Rgba, ground: Rgba) {
        let ratio = contrast(over(ink, ground), ground);
        if self.0.as_ref().is_none_or(|(worst, _)| ratio < *worst) {
            self.0 = Some((ratio, format!("{what} : {ratio:.2} en {mode:?}, {skin:?}")));
        }
    }

    fn holds(self) {
        let (ratio, text) = self.0.expect("rien contrôlé");
        assert!(ratio >= AA, "{text}");
        println!("au pire {text}");
    }
}

/// Toutes les peaux : chaque teinte tous les 12 degrés, la vive à quatre distances du fond, aux
/// intensités et aux clartés extrêmes ; et les huit thèmes.
fn every_skin() -> Vec<Skin> {
    let mut all: Vec<Skin> = themes::READY.iter().map(|theme| theme.skin).collect();
    let (low, high) = Skin::KEY_LIGHT;
    for hue in (0..360).step_by(12) {
        for chroma in [0.0, 0.05, Skin::MAX_CHROMA] {
            for away in [0, 45, 130, 220] {
                for (key_chroma, key_light) in [
                    (0.0, high),
                    (0.12, low),
                    (Skin::MAX_KEY_CHROMA, low),
                    (0.15, 0.8),
                    (0.2, high),
                ] {
                    let hue = hue as f32;
                    all.push(Skin::new(hue, chroma, hue + away as f32, key_chroma, key_light).clamped());
                }
            }
        }
    }
    all
}

fn texts(p: &Palette) -> [(&'static str, Rgba); 4] {
    [
        ("principal", p.text_primary),
        ("secondaire", p.text_secondary),
        ("tertiaire", p.text_tertiary),
        ("quaternaire", p.text_quaternary),
    ]
}

#[test]
fn every_text_reads_on_every_surface() {
    let skins = every_skin();
    assert!(skins.len() > 1000);
    let mut worst = Worst::default();
    for skin in skins {
        for (mode, p) in BOTH.into_iter().zip([skin.dark(), skin.light()]) {
            let grounds = [
                p.surface_0,
                p.surface_1,
                p.surface_2,
                p.surface_3,
                p.surface_4,
                p.surface_dropdown,
            ];
            for ground in grounds {
                for (name, ink) in texts(&p) {
                    worst.see(name, skin, mode, ink, ground);
                }
            }
            // Une puce, un bouton simple, une ligne survolée : un voile sur la page ou un panneau.
            for ground in [p.surface_0, p.surface_1] {
                for veil in [p.fill_subtle, p.fill_soft, p.fill_medium] {
                    for (name, ink) in &texts(&p)[..3] {
                        worst.see(name, skin, mode, *ink, over(veil, ground));
                    }
                }
                worst.see(
                    "bouton simple",
                    skin,
                    mode,
                    p.cta_secondary_fg,
                    over(p.cta_secondary_bg_hover, ground),
                );
            }
        }
    }
    worst.holds();
}

#[test]
fn every_key_and_every_state_read() {
    let mut worst = Worst::default();
    for skin in every_skin() {
        for (mode, p) in BOTH.into_iter().zip([skin.dark(), skin.light()]) {
            for ground in [p.surface_0, p.surface_1, p.surface_dropdown] {
                worst.see("couleur vive", skin, mode, p.accent, ground);
                worst.see("étiquette vive", skin, mode, p.accent, over(p.accent_soft, ground));
                for (name, ink, veil) in [
                    ("réussite", p.status_success_fg, p.status_success_bg),
                    ("attention", p.status_warning_fg, p.status_warning_bg),
                    ("erreur", p.status_error_fg, p.status_error_bg),
                    ("information", p.status_info_fg, p.status_info_bg),
                ] {
                    worst.see(name, skin, mode, ink, over(veil, ground));
                }
            }
            worst.see("sur la vive", skin, mode, p.on_accent, p.accent);
            worst.see("puce choisie", skin, mode, p.cta_primary_fg, p.cta_primary_bg);
        }
    }
    worst.holds();
}

/// Le dégradé tel que la carte graphique le peint quand un écran le pose en `Background`
/// (`ColorSpace::Oklab`), puis tel que le bouton du kit le peint (`Action::at`), en neuf points.
fn along(action: Action) -> impl Iterator<Item = Rgba> {
    use super::oklch::{lch, oklch};
    let ab = |c: Rgba| {
        let c = lch(c);
        let (sin, cos) = c.hue.to_radians().sin_cos();
        [c.light, c.chroma * cos, c.chroma * sin]
    };
    let (from, to) = (ab(action.start), ab(action.end));
    (0..=8)
        .map(move |i| {
            let t = i as f32 / 8.0;
            let [l, a, b] = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * t);
            oklch(l, a.hypot(b), b.atan2(a).to_degrees(), 1.0)
        })
        .chain((0..=8).map(move |i| action.at(i as f32 / 8.0)))
}

#[test]
fn every_main_button_reads_whatever_the_theme_and_the_film() {
    let mut worst = Worst::default();
    let films = every_skin();
    for theme in themes::READY
        .iter()
        .map(|theme| theme.skin)
        .chain(films.iter().copied().step_by(61))
    {
        for film in films.iter().step_by(7) {
            for how in [FilmMode::Keep, FilmMode::Blend, FilmMode::Take] {
                for look in [Look::page(theme, Some(*film), how), Look::frame(theme, None, how)] {
                    for (mode, action) in BOTH.into_iter().zip(look.action) {
                        for ground in along(action) {
                            worst.see("geste principal", *film, mode, action.ink, ground);
                        }
                    }
                }
            }
        }
    }
    worst.holds();
}

#[test]
fn what_lies_on_a_video_is_never_violet() {
    for film in [None, Some(Skin::BRAND)] {
        let dress = Dress::new(Look::video(film));
        let p = dress.palette(ThemeMode::Dark);
        for ground in [p.surface_0, p.surface_1, p.surface_2, p.surface_dropdown] {
            let spread = ground.r.max(ground.g).max(ground.b) - ground.r.min(ground.g).min(ground.b);
            assert!(spread < 0.02, "{ground:?}");
        }
    }
}

/// Un dégradé en ligne droite ne traverse jamais le gris, quel que soit le film.
#[test]
fn a_straight_gradient_never_goes_through_grey() {
    use super::oklch::lch;
    for hue in (0..360).step_by(10) {
        let film = Skin::new(hue as f32, 0.06, hue as f32, 0.16, 0.8);
        let (start, end) = Action::blend(Skin::BRAND, Some(film)).straight();
        let middle = gpui::Rgba {
            r: (start.r + end.r) / 2.0,
            g: (start.g + end.g) / 2.0,
            b: (start.b + end.b) / 2.0,
            a: 1.0,
        };
        assert!(lch(middle).chroma > 0.09, "{hue}° : {:.3}", lch(middle).chroma);
    }
}
