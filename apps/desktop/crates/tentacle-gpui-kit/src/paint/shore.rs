//! LE RIVAGE : en clair, le passage d'une scène sombre à la page claire, SOUS elle, dans un espace à lui — ni voile
//! sur l'image, ni mot dedans. La nuit du film s'y lève : sa teinte ne bouge pas, sa clarté monte, et sa couleur
//! se renforce au milieu (en OKLCH), là où un dégradé ordinaire passerait par un gris boueux.
//!
//! ```ignore
//! div().child(scène).children(shore::below(window)).child(la_suite)      // rien en sombre, ni sans scène sombre
//! div().child(scène).children(shore::across(window)).child(la_suite)     // la page commence après la colonne
//! ```
//! La colonne, qui calcule ce qui est derrière elle (`frost`), voit le même passage : aucune ligne à faire pour elle.
use gpui::{Axis, Bounds, Canvas, Div, ParentElement, Pixels, Rgba, Styled, Window, canvas, div, point, px};

use super::slices;
use crate::page;
use crate::theme::oklch::{lch, oklch};
use crate::theme::{self, ThemeMode, live};

/// Sa hauteur : une part de celle de la page, entre ces bornes.
const SHARE: f32 = 0.185;
const LOWEST: f32 = 110.0;
const HIGHEST: f32 = 190.0;
/// La fin du passage a déjà la couleur de la page : ce qui suit peut y commencer.
const TAIL: f32 = 26.0;
/// Les couleurs du dégradé : assez pour qu'aucune marche ne se voie.
const STEPS: usize = 40;

/// Ce que la couleur gagne au milieu, au plus ; une scène presque grise garde une brume à peine teintée.
const BLOOM: f32 = 0.09;
const MIST: f32 = 0.03;

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// La couleur du passage en `t` (0 : la scène, 1 : la page), et ce qu'elle cache de la page (elle peut avoir ses
/// lumières). PUR.
fn between(night: Rgba, day: Rgba, hue: f32, t: f32) -> Rgba {
    let (from, to) = (lch(night), lch(day));
    let line = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let bloom = (from.chroma * 2.0).clamp(MIST, BLOOM) * 4.0 * t * (1.0 - t);
    let light = line(from.light, to.light, ease(t));
    let color = oklch(light, line(from.chroma, to.chroma, t) + bloom, hue, 1.0);
    Rgba {
        a: 1.0 - ease(((t - 0.7) / 0.3).clamp(0.0, 1.0)),
        ..color
    }
}

/// La même, aux couleurs de la page à cette image.
pub(super) fn color_at(t: f32) -> Rgba {
    between(
        theme::dark_page_ground(),
        theme::page_palette().surface_0,
        live::skin().hue,
        t.clamp(0.0, 1.0),
    )
}

/// Sa hauteur dans cette fenêtre. PUR.
fn height_in(page: f32) -> f32 {
    (page * SHARE).clamp(LOWEST, HIGHEST)
}

/// Le passage, à poser juste sous une scène sombre de toute la largeur ; `None` en sombre, où la scène se fond déjà.
pub fn below(window: &Window) -> Option<Canvas<()>> {
    if theme::mode() == ThemeMode::Dark || !page::dark_scene() {
        return None;
    }
    let height = height_in(f32::from(page::height(window)));
    Some(
        canvas(
            |bounds: Bounds<Pixels>, _, cx| page::shore_height(bounds.size.height, cx),
            |bounds, (), window, _| {
                let colors: Vec<Rgba> = (0..=STEPS).map(|step| color_at(step as f32 / STEPS as f32)).collect();
                // Un pixel sous la scène : aucune ligne claire au raccord.
                let bounds = Bounds::from_corners(bounds.origin - point(px(0.0), px(1.0)), bounds.bottom_right());
                slices::paint(bounds, px(0.0), &colors, Axis::Vertical, window);
            },
        )
        .flex_none()
        .w_full()
        .h(px(height))
        .mb(px(-TAIL)),
    )
}

/// Le même, dans une page dont le contenu commence déjà après la colonne (une fiche, Octave) : il en ressort des deux
/// côtés, comme l'image de sa scène.
pub fn across(window: &Window) -> Option<Div> {
    let shore = below(window)?;
    Some(div().ml(-page::bleed()).mr(-page::bleed_right()).child(shore))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::oklch::turn;
    use crate::theme::{Skin, SkinPalettes, themes};

    fn skins() -> Vec<Skin> {
        let films = (0..360).step_by(20).flat_map(|hue| {
            [0.004, 0.03, 0.085].map(|chroma| Skin::new(hue as f32, chroma, hue as f32 + 90.0, 0.15, 0.8))
        });
        themes::READY.iter().map(|theme| theme.skin).chain(films).collect()
    }

    #[test]
    fn the_passage_starts_in_the_scene_ends_in_the_page_and_never_turns_grey() {
        for skin in skins() {
            let (night, day) = (skin.dark().surface_0, skin.light().surface_0);
            let at = |t: f32| between(night, day, skin.hue, t);
            let same = |a: Rgba, b: Rgba| (a.r - b.r).abs().max((a.g - b.g).abs()).max((a.b - b.b).abs()) < 0.02;
            assert!(same(at(0.0), night) && at(0.0).a == 1.0, "{skin:?}");
            assert!(same(at(1.0), day) && at(1.0).a == 0.0, "{skin:?}");
            let least = lch(night).chroma.min(lch(day).chroma);
            let mut last = lch(night).light - 0.001;
            for step in 0..=60 {
                let color = lch(at(step as f32 / 60.0));
                assert!(
                    color.light >= last - 0.002,
                    "la clarté monte toujours : {skin:?} {step}"
                );
                assert!(
                    color.chroma >= least - 0.004,
                    "ni gris ni boue : {skin:?} {step} {color:?}"
                );
                // Dans le presque noir, l'arrondi du gamut tourne la teinte de quelques degrés qu'aucun œil ne voit.
                if color.chroma > 0.02 && color.light > 0.3 {
                    assert!(
                        turn(color.hue, skin.hue).abs() < 4.0,
                        "la même teinte : {skin:?} {step} {color:?}"
                    );
                }
                last = color.light;
            }
            // Au cœur du passage, la couleur est plus forte qu'aux deux bouts.
            assert!(lch(at(0.5)).chroma > least + 0.02, "{skin:?}");
        }
    }

    #[test]
    fn no_step_shows_and_a_small_window_keeps_a_short_passage() {
        assert_eq!(
            (height_in(900.0).round(), height_in(500.0), height_in(1600.0)),
            (167.0, LOWEST, HIGHEST)
        );
        for skin in skins() {
            let at = |t: f32| between(skin.dark().surface_0, skin.light().surface_0, skin.hue, t);
            let mut colors = (0..=STEPS).map(|step| lch(at(step as f32 / STEPS as f32)).light);
            let first = colors.next().unwrap_or_default();
            colors.fold(first, |last, light| {
                // Entre deux couleurs voisines, un dégradé droit : moins de cinq centièmes de clarté.
                assert!(light - last < 0.05, "{skin:?}");
                light
            });
        }
    }
}
