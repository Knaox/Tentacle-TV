//! Les ÉTOILES d'une note : cinq étoiles, dix demi-crans. Survoler un demi-cran montre la note
//! qu'il poserait, cliquer la pose. Le dessin seul : qui l'emploie garde le cran visé et envoie.
use std::rc::Rc;

use gpui::{App, Div, Rgba, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon};

use crate::look;

/// Le côté d'une étoile.
pub const STAR: f32 = 26.0;

/// L'or des étoiles pleines (constant : la note se lit pareil en sombre et en clair).
const GOLD: Rgba = theme::hex(0xF5C518);

/// Le demi-cran survolé (`None` : le pointeur a quitté les étoiles).
pub type OnAim = Rc<dyn Fn(Option<u8>, &mut Window, &mut App)>;
/// Le demi-cran choisi (1 à 10).
pub type OnPick = Rc<dyn Fn(u8, &mut Window, &mut App)>;

/// La valeur que pose le demi-cran `half` (1 à 10) entre `min` et `max`, calée sur le pas.
pub fn half_value(half: u8, min: f64, max: f64, step: f64) -> f64 {
    let raw = max * f64::from(half) / 10.0;
    let step = if step > 0.0 { step } else { 0.5 };
    let snapped = ((raw / step).round() * step * 1e6).round() / 1e6;
    snapped.clamp(min, max)
}

/// Combien de demi-crans (0 à 10) une valeur allume.
pub fn lit_halves(value: f64, max: f64) -> u8 {
    if max <= 0.0 {
        return 0;
    }
    // Entre 0 et 10 : la conversion ne perd rien.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let halves = (value / max * 10.0).round().clamp(0.0, 10.0) as u8;
    halves
}

/// La rangée d'étoiles : `lit` demi-crans allumés ; `enabled` : elle se survole et se clique.
pub fn stars(key: &str, lit: u8, enabled: bool, on_aim: OnAim, on_pick: OnPick) -> Stateful<Div> {
    let p = theme::palette();
    let leave = on_aim.clone();
    let mut row = div()
        .id(look::id(key, "stars"))
        .flex()
        .items_center()
        .on_hover(move |hovered, window, cx| {
            if !*hovered {
                leave(None, window, cx);
            }
        });
    for star in 0..5_u8 {
        let mut cell = div()
            .relative()
            .size(px(STAR))
            .child(icon(Icon::Star, px(STAR), p.text_quaternary));
        // L'étoile pleine, rognée à sa moitié ou entière.
        let filled = lit.saturating_sub(star * 2).min(2);
        if filled > 0 {
            cell = cell.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .h(px(STAR))
                    .w(px(if filled == 1 { STAR / 2.0 } else { STAR }))
                    .overflow_hidden()
                    .child(icon(Icon::StarFill, px(STAR), GOLD)),
            );
        }
        for side in 0..2_u8 {
            let half = star * 2 + side + 1;
            let (aim, pick) = (on_aim.clone(), on_pick.clone());
            cell = cell.child(
                div()
                    .id(look::id(key, &format!("half-{half}")))
                    .absolute()
                    .top_0()
                    .left(px(f32::from(side) * STAR / 2.0))
                    .w(px(STAR / 2.0))
                    .h(px(STAR))
                    .when(enabled, |zone| {
                        zone.cursor_pointer()
                            .on_hover(move |hovered, window, cx| {
                                if *hovered {
                                    aim(Some(half), window, cx);
                                }
                            })
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                pick(half, window, cx);
                            })
                    }),
            );
        }
        row = row.child(cell);
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_half_steps_cover_the_scale_on_its_step() {
        assert_eq!(half_value(1, 0.5, 10.0, 0.5), 1.0);
        assert_eq!(half_value(7, 0.5, 10.0, 0.5), 7.0);
        assert_eq!(half_value(10, 0.5, 10.0, 0.5), 10.0);
        // Une échelle sur 5, par demi-étoiles.
        assert_eq!(half_value(3, 0.5, 5.0, 0.5), 1.5);
        // Le plancher : jamais sous `min`.
        assert_eq!(half_value(1, 2.0, 10.0, 1.0), 2.0);
    }

    #[test]
    fn a_value_lights_its_half_steps() {
        assert_eq!(lit_halves(7.0, 10.0), 7);
        assert_eq!(lit_halves(2.5, 5.0), 5);
        assert_eq!(lit_halves(0.0, 10.0), 0);
        assert_eq!(lit_halves(99.0, 10.0), 10);
    }
}
