//! L'OUVERTURE d'un menu ancré : il NAÎT de son bouton — échelle 0,9 → 1 sur un ressort court, opacité en 128 ms, depuis
//! le coin d'ancrage. Le même geste partout, verre natif ou pas : la référence web gardait hors verre un pas plus
//! timide (0,96, 180 ms), et Linux comme Windows n'avaient que lui (25/12/2026). Ouvert au CLAVIER : d'un coup ;
//! mouvement réduit : le fondu seul. Refermé, il s'éteint (`glass/surface.rs`).
//!
//! GPUI n'a pas d'échelle d'élément : la BOÎTE grandit de 96 % à 100 % depuis le coin d'ancrage
//! (mesurée à sa première image, invisible), rognée ; le contenu garde sa taille. Le verre natif suit
//! la boîte image par image (vérifié par `verre`). Au repos, le panneau reprend sa mise en page libre.
//! Écart : l'ombre du panneau est rognée le temps de l'ouverture (la boîte rogne ce qui la dépasse).
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, canvas, div,
    prelude::FluentBuilder,
};

use crate::{device, theme};

/// Le ressort `MENU_OPEN_SPRING` (réponse 0,3 s, amortissement 0,86 : un dépassement < 1 %), l'opacité en 128 ms
/// (`duration.fast × 0,8`, `easeOut`) ; mouvement réduit : le fondu seul, 160 ms.
const FROM_SCALE: f32 = 0.9;
const RESPONSE: f32 = 0.3;
const DAMPING: f32 = 0.86;
const OPACITY: Duration = Duration::from_millis(128);
/// Le ressort posé (écart au but < 0,001, `springSettleSeconds`) : 419 ms.
const SETTLE: Duration = Duration::from_millis(420);

/// `springPosition` de la référence (`theme/glass/springs.ts`) : 0 → 1, vitesse nulle au départ ;
/// amortissement < 1 (le seul employé ici).
fn spring_position(response: f32, damping: f32, t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let omega0 = std::f32::consts::TAU / response;
    let omega_d = omega0 * (1.0 - damping * damping).sqrt();
    let envelope = (-damping * omega0 * t).exp();
    1.0 - envelope * ((omega_d * t).cos() + (damping * omega0 / omega_d) * (omega_d * t).sin())
}

/// L'échelle et l'opacité à `elapsed` depuis l'ouverture ; `None` : posé.
fn frame(elapsed: Duration, reduced: bool) -> Option<(f32, f32)> {
    let t = elapsed.as_secs_f32();
    if reduced {
        let progress = t / theme::DURATION_FAST.as_secs_f32();
        return (progress < 1.0).then(|| (1.0, (theme::ease_out())(progress)));
    }
    if elapsed >= SETTLE {
        return None;
    }
    let opacity = (theme::ease_out())((t / OPACITY.as_secs_f32()).min(1.0));
    let scale = FROM_SCALE + (1.0 - FROM_SCALE) * spring_position(RESPONSE, DAMPING, t);
    Some((scale, opacity))
}

/// Ce que l'ouverture retient d'une image à l'autre (perdu quand le menu se ferme).
#[derive(Default)]
struct Opened {
    /// La taille naturelle du panneau (sa première image).
    size: Option<gpui::Size<Pixels>>,
    /// Depuis quand il grandit ; `None` : d'un coup (clavier).
    since: Option<Instant>,
    keyboard: Option<bool>,
}

#[derive(IntoElement)]
pub(crate) struct Opening {
    id: ElementId,
    panel: AnyElement,
    /// Le coin d'ancrage est à droite (sinon à gauche) ; en bas (sinon en haut).
    right: bool,
    bottom: bool,
}

impl Opening {
    pub(crate) fn new(id: ElementId, panel: impl IntoElement, right: bool, bottom: bool) -> Self {
        Self {
            id,
            panel: panel.into_any_element(),
            right,
            bottom,
        }
    }
}

impl RenderOnce for Opening {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opened = window.use_keyed_state(self.id.clone(), cx, |_, _| Opened::default());
        let by_keyboard = window.last_input_was_keyboard();
        let keyboard = opened.update(cx, |state, _| *state.keyboard.get_or_insert(by_keyboard));
        if keyboard {
            return div().child(self.panel);
        }
        let (size, since) = {
            let state = opened.read(cx);
            (state.size, state.since)
        };
        // Première image : mesurer, sans rien montrer.
        let Some(size) = size else {
            let probe = opened.clone();
            window.request_animation_frame();
            return div().relative().opacity(0.0).child(self.panel).child(
                canvas(
                    move |bounds: Bounds<Pixels>, _, cx| {
                        probe.update(cx, |state, _| {
                            state.size = Some(bounds.size);
                            state.since = Some(Instant::now());
                        })
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );
        };
        let shown = since.and_then(|since| frame(since.elapsed(), device::reduced_motion()));
        let Some((scale, eased)) = shown else {
            return div().child(self.panel);
        };
        window.request_animation_frame();
        let (right, bottom) = (self.right, self.bottom);
        div()
            .relative()
            .overflow_hidden()
            .w(size.width * scale)
            .h(size.height * scale)
            .opacity(eased)
            .child(
                div()
                    .absolute()
                    .w(size.width)
                    .h(size.height)
                    .map(|panel| if right { panel.right_0() } else { panel.left_0() })
                    .map(|panel| if bottom { panel.bottom_0() } else { panel.top_0() })
                    .child(self.panel),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_born_at_nine_tenths_and_settles_on_the_reference_spring() {
        let at = |ms: u64| frame(Duration::from_millis(ms), false);
        assert_eq!(at(0), Some((0.9, 0.0)));
        let (scale, opacity) = at(160).unwrap();
        assert!((scale - 0.9914).abs() < 0.001 && opacity == 1.0);
        // Le dépassement (< 1 %) puis le repos.
        assert!(at(300).unwrap().0 > 1.0);
        assert_eq!(at(420), None);
    }

    #[test]
    fn with_reduced_motion_it_only_fades() {
        assert_eq!(frame(Duration::from_millis(80), true).unwrap().0, 1.0);
        assert_eq!(frame(Duration::from_millis(160), true), None);
    }
}
