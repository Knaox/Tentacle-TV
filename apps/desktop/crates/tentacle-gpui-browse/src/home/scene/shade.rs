//! DES MOTS SUR UNE IMAGE. Le voile de la scène est large et doux ; sur un dessin chargé (des fleurs, un visage) il ne
//! suffit pas, et un voile plus fort se verrait. L'ombre suit donc les LETTRES : le même texte, sombre et translucide,
//! dessiné quelques fois autour de lui — elle borde chaque mot, et l'image reste entre les lignes. Les pastilles ont
//! leur propre fond.
use gpui::{Div, ParentElement, Rgba, SharedString, Styled, div, px};
use tentacle_gpui_kit::components::{Tone, tag};
use tentacle_gpui_kit::theme;

/// Où se posent les ombres d'un texte : tout autour, un peu plus dessous. Chacune est légère, leur somme borde la lettre.
const AROUND: [(f32, f32); 10] = [
    (-1.0, 0.0),
    (1.0, 0.0),
    (0.0, -1.0),
    (0.0, 1.0),
    (-1.5, 1.5),
    (1.5, 1.5),
    (-1.5, -1.0),
    (1.5, -1.0),
    (0.0, 2.5),
    (0.0, 3.5),
];
const EACH: f32 = 0.2;

/// L'encre d'un texte courant sur une image.
pub fn ink() -> Rgba {
    Rgba {
        a: 0.95,
        ..theme::palette().text_primary
    }
}

/// Ce texte et son ombre ; `dress` : ce qui le met en lignes (sa coupe), le même pour les deux.
pub fn shaded(text: impl Into<SharedString>, dress: impl Fn(Div) -> Div) -> Div {
    let text: SharedString = text.into();
    let dark = Rgba {
        a: EACH,
        ..theme::palette().surface_0
    };
    let shades = AROUND.map(|(x, y)| {
        let shade = div().absolute().top(px(y)).left(px(x)).w_full().text_color(dark);
        dress(shade).child(text.clone())
    });
    div()
        .relative()
        .min_w_0()
        .children(shades)
        .child(dress(div().relative()).child(text))
}

/// Une étiquette (« 4K », « 12 ») sur une image : son fond la porte.
pub fn mark(label: impl Into<SharedString>) -> Div {
    let p = theme::palette();
    let ground = Rgba { a: 0.62, ..p.surface_0 };
    tag(label, Tone::Neutral).bg(ground).text_color(p.text_primary)
}
