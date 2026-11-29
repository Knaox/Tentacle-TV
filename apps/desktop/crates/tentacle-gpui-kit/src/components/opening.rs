//! L'OUVERTURE d'un menu ancré (`floatingMotion.ts`) : il SORT de son bouton — hors verre, opacité
//! 0 → 1 et échelle 0,96 → 1 depuis le coin d'ancrage, 180 ms, `ease-out` ; verre allumé, échelle
//! 0,9 → 1 sur un ressort court (`GLASS`). Ouvert au CLAVIER : d'un coup (`initial={false}`) ;
//! mouvement réduit : le fondu seul.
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

const FROM_SCALE: f32 = 0.96;
const DURATION: Duration = Duration::from_millis(180);

/// Verre allumé (`floatingMotion.ts`, `GLASS`) : le menu NAÎT de son bouton — échelle 0,9 → 1 sur le
/// ressort `MENU_OPEN_SPRING` (réponse 0,3 s, amortissement 0,86 : un dépassement < 1 %), opacité en
/// 128 ms (`duration.fast × 0,8`, `easeOut`) ; mouvement réduit : le fondu seul, 160 ms.
const GLASS_FROM_SCALE: f32 = 0.9;
const GLASS_RESPONSE: f32 = 0.3;
const GLASS_DAMPING: f32 = 0.86;
const GLASS_OPACITY: Duration = Duration::from_millis(128);
/// Le ressort posé (écart au but < 0,001, `springSettleSeconds`) : 419 ms.
const GLASS_SETTLE: Duration = Duration::from_millis(420);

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
fn frame(elapsed: Duration, glass: bool, reduced: bool) -> Option<(f32, f32)> {
    let t = elapsed.as_secs_f32();
    if !glass {
        let progress = t / DURATION.as_secs_f32();
        if progress >= 1.0 {
            return None;
        }
        let eased = (theme::ease_out_css())(progress);
        let scale = if reduced {
            1.0
        } else {
            FROM_SCALE + (1.0 - FROM_SCALE) * eased
        };
        return Some((scale, eased));
    }
    if reduced {
        let progress = t / theme::DURATION_FAST.as_secs_f32();
        return (progress < 1.0).then(|| (1.0, (theme::ease_out())(progress)));
    }
    if elapsed >= GLASS_SETTLE {
        return None;
    }
    let opacity = (theme::ease_out())((t / GLASS_OPACITY.as_secs_f32()).min(1.0));
    let scale = GLASS_FROM_SCALE + (1.0 - GLASS_FROM_SCALE) * spring_position(GLASS_RESPONSE, GLASS_DAMPING, t);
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
        let shown = since.and_then(|since| frame(since.elapsed(), crate::glass::enabled(), device::reduced_motion()));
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
    fn le_verre_nait_a_0_9_et_se_pose_sur_le_ressort_de_la_reference() {
        let at = |ms: u64| frame(Duration::from_millis(ms), true, false);
        assert_eq!(at(0), Some((0.9, 0.0)));
        let (scale, opacity) = at(160).unwrap();
        assert!((scale - 0.9914).abs() < 0.001 && opacity == 1.0);
        // Le dépassement (< 1 %) puis le repos.
        assert!(at(300).unwrap().0 > 1.0);
        assert_eq!(at(420), None);
    }

    #[test]
    fn hors_verre_rien_ne_change_et_le_mouvement_reduit_n_a_que_le_fondu() {
        assert_eq!(frame(Duration::from_millis(0), false, false), Some((0.96, 0.0)));
        assert_eq!(frame(Duration::from_millis(180), false, false), None);
        assert_eq!(frame(Duration::from_millis(80), true, true).unwrap().0, 1.0);
        assert_eq!(frame(Duration::from_millis(160), true, true), None);
    }
}
