//! L'INTERRUPTEUR commun (`.ctl-switch` de `theme/controls.css`, `ToggleSwitch.tsx`) : 44 × 24 en
//! pilule, `--fill-strong` éteint, l'ACCENT allumé (le `::before` qui paraît en fondu,
//! `--duration-hover`) ; le pouce blanc de 20 (ombre `0 1px 3px` à 0,45) glisse de 2 à 22 en
//! 200 ms (`--ease-out`). Désactivé : opacité 0,4.
//!
//! ```ignore
//! Switch::new("reco-trending", on).on_change(|on, window, cx| …)
//! ```
//! Clavier : Tab l'atteint, Entrée et Espace le basculent ; l'anneau `ring-2` (`--border-focus`,
//! collé au bord) au focus clavier. Écart : l'appui ne rétrécit pas (GPUI n'a pas de transformation).
//!
//! ⚠️ La position et la couleur se lisent TOUJOURS sur `on` (D-42) : le glissement n'est qu'un
//! chemin vers elle, ARMÉ par le clic et compté au temps. Avant, un « dernier état montré » gardé
//! sous l'identifiant comptait les bascules ; deux interrupteurs au même identifiant (un par membre
//! de la Famille) se le volaient à chaque image, le glissement repartait sans cesse de l'AUTRE bout
//! — rond à gauche sur la piste rose, à droite sur la grise, jamais en butée.
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, BoxShadow, ElementId, Hsla, IntoElement, RenderOnce, Window, div, point, prelude::*, px};

use crate::theme::{self, hex, hex_alpha};

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    on: bool,
    disabled: bool,
    on_change: Option<OnChange>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            disabled: false,
            on_change: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }
}

const OFF_X: f32 = 2.0;
const ON_X: f32 = 22.0;
const SLIDE: Duration = Duration::from_millis(200);
/// Un clic dont l'appelant ne rend jamais l'état demandé (refus, attente du serveur) est oublié.
const ARMED_FOR: Duration = Duration::from_secs(5);

/// Le glissement armé par un clic : vers `target`, commencé au premier rendu qui MONTRE `target`
/// (un appelant qui attend la réponse du serveur glisse à son arrivée, pas au clic).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slide {
    target: bool,
    armed_at: Instant,
    started: Option<Instant>,
}

#[derive(Default)]
struct Armed {
    slide: Option<Slide>,
}

/// Où en est le pouce : `progress` de 0 (l'autre bout) à 1 (posé sur `on`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    progress: f32,
    tint: f32,
    moving: bool,
}

const AT_REST: Frame = Frame {
    progress: 1.0,
    tint: 1.0,
    moving: false,
};

/// La règle, pure : la position se lit sur `on`, le glissement n'y mène que s'il vise `on`.
fn frame(slide: &mut Option<Slide>, on: bool, now: Instant) -> Frame {
    let Some(current) = slide.as_mut() else {
        return AT_REST;
    };
    if current.target != on {
        if now.duration_since(current.armed_at) > ARMED_FOR {
            *slide = None;
        }
        return AT_REST;
    }
    let started = *current.started.get_or_insert(now);
    let elapsed = now.duration_since(started);
    if elapsed >= SLIDE {
        *slide = None;
        return AT_REST;
    }
    let ratio = |of: Duration| (elapsed.as_secs_f32() / of.as_secs_f32()).clamp(0.0, 1.0);
    Frame {
        progress: theme::ease_out()(ratio(SLIDE)),
        tint: ratio(theme::DURATION_HOVER),
        moving: true,
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let armed = window.use_keyed_state(self.id.clone(), cx, |_, _| Armed::default());
        let on = self.on;
        let now = Instant::now();
        let shown = armed.update(cx, |armed, _| frame(&mut armed.slide, on, now));
        if shown.moving {
            window.request_animation_frame();
        }
        let (from, to) = if on { (OFF_X, ON_X) } else { (ON_X, OFF_X) };
        // La bordure transparente de 1 décale le contenu : le pouce se pose à 2 du bord EXTÉRIEUR.
        let left = from + (to - from) * shown.progress - 1.0;
        // Le `::before` d'accent (inset -1, sous le pouce) : plein allumé, absent éteint, en fondu.
        let accent = if on { shown.tint } else { 1.0 - shown.tint };
        let thumb = div()
            .absolute()
            .top(px(1.0))
            .left(px(left))
            .size(px(20.0))
            .rounded(theme::RADIUS_PILL)
            .bg(hex(0xFFFFFF))
            .shadow(vec![BoxShadow {
                color: Hsla::from(hex_alpha(0, 0.45)),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(3.0),
                spread_radius: px(0.0),
                inset: false,
            }]);
        let disabled = self.disabled;
        let change = self.on_change;
        let focus = (!disabled).then(|| crate::focus::handle(self.id.clone(), window, cx));
        let ring = focus
            .as_ref()
            .is_some_and(|focus| crate::focus::shows_ring(focus, window));
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .w(px(44.0))
            .h(px(24.0))
            .rounded(theme::RADIUS_PILL)
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(p.fill_strong)
            .when(accent > 0.0, |switch| {
                switch.child(
                    div()
                        .absolute()
                        .top(px(-1.0))
                        .left(px(-1.0))
                        .w(px(44.0))
                        .h(px(24.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.accent)
                        .opacity(accent),
                )
            })
            .when(disabled, |switch| switch.opacity(0.4))
            .when(!disabled, |switch| switch.cursor_pointer())
            .child(thumb)
            .when_some(focus, |switch, focus| switch.track_focus(&focus))
            .when(ring, |switch| switch.child(crate::focus::ring(theme::RADIUS_PILL, 0.0)))
            .when_some(change.filter(|_| !disabled), |switch, change| {
                switch.on_click(move |_, window, cx| {
                    armed.update(cx, |armed, _| {
                        armed.slide = Some(Slide {
                            target: !on,
                            armed_at: Instant::now(),
                            started: None,
                        })
                    });
                    change(!on, window, cx)
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn armed(target: bool, at: Instant) -> Option<Slide> {
        Some(Slide {
            target,
            armed_at: at,
            started: None,
        })
    }

    #[test]
    fn au_repos_le_pouce_est_pose_sur_l_etat() {
        let now = Instant::now();
        assert_eq!(frame(&mut None, true, now), AT_REST);
        assert_eq!(frame(&mut None, false, now), AT_REST);
    }

    #[test]
    fn deux_interrupteurs_au_meme_identifiant_ne_glissent_plus_sans_fin() {
        // Les deux membres de la Famille : l'un allumé, l'autre coupé, un même état partagé.
        let t0 = Instant::now();
        let mut slide = None;
        for image in 0..20 {
            let now = t0 + Duration::from_millis(16 * image);
            assert_eq!(frame(&mut slide, true, now), AT_REST);
            assert_eq!(frame(&mut slide, false, now), AT_REST);
        }
    }

    #[test]
    fn un_clic_glisse_vers_l_etat_rendu_puis_se_pose() {
        let t0 = Instant::now();
        let mut slide = armed(true, t0);
        let first = frame(&mut slide, true, t0);
        assert!(first.moving && first.progress == 0.0);
        let mid = frame(&mut slide, true, t0 + Duration::from_millis(100));
        assert!(mid.moving && mid.progress > 0.5 && mid.progress < 1.0);
        assert_eq!(frame(&mut slide, true, t0 + Duration::from_millis(200)), AT_REST);
        assert!(slide.is_none());
    }

    #[test]
    fn le_glissement_attend_que_l_appelant_rende_l_etat() {
        let t0 = Instant::now();
        let mut slide = armed(true, t0);
        // Le serveur n'a pas encore répondu : l'interrupteur reste où il est.
        assert_eq!(frame(&mut slide, false, t0 + Duration::from_millis(300)), AT_REST);
        let arrival = t0 + Duration::from_millis(600);
        assert!(frame(&mut slide, true, arrival).moving);
    }

    #[test]
    fn un_clic_jamais_rendu_est_oublie() {
        let t0 = Instant::now();
        let mut slide = armed(true, t0);
        frame(&mut slide, false, t0 + ARMED_FOR + Duration::from_millis(1));
        assert!(slide.is_none());
    }
}
