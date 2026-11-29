//! L'ARRIVÉE de la fiche (`detailArrival.ts`, `detailTransition.ts`, `theme/motion.ts`) :
//!
//! 1. rien ne se montre avant que le décor, l'affiche et le logo soient décodés — 800 ms au plus
//!    après l'arrivée du titre (`ARRIVAL_HOLD_MS`) ; une fiche montrée ne se recache jamais ;
//! 2. puis le texte de la scène entre en CASCADE (`textCascadeArrival` : 20 ms, puis 30 ms par
//!    ligne ; chaque ligne `fadeUp` : 10 points de montée, 220 ms, `easeOut`) — sauf quand la
//!    fiche ne s'OUVRE pas (`skipsEntrance`) : on revient du lecteur, ou l'app s'est ouverte dessus.
use std::time::{Duration, Instant};

use gpui::{Animation, AnimationExt, App, ElementId, IntoElement, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::{page, route, theme};

use super::MediaPage;

/// `ARRIVAL_HOLD_MS`.
const HOLD: Duration = Duration::from_millis(800);
/// `textCascadeArrival` : `delayChildren`, `staggerChildren`.
const CASCADE_DELAY: Duration = Duration::from_millis(20);
const CASCADE_STAGGER: Duration = Duration::from_millis(30);
/// `fadeUp` : la course d'une ligne.
const RISE: f32 = 10.0;

pub struct Arrival {
    /// Le titre est arrivé (départ du plafond).
    known_at: Option<Instant>,
    /// La fiche s'est montrée : elle ne se recache plus.
    shown: bool,
    /// La fiche rend son état FINAL d'emblée (`skipsEntrance`).
    skip_entrance: bool,
}

/// Ce que la scène reçoit pour jouer (ou non) son entrée.
#[derive(Clone, Copy)]
pub struct Cascade {
    skip: bool,
}

impl Arrival {
    /// `flying` : le visuel d'une carte vole vers l'affiche — la fiche rend son état final.
    pub fn new(flying: bool, cx: &App) -> Self {
        Self {
            known_at: None,
            shown: false,
            // Rien derrière dans l'historique : l'app s'est ouverte sur cette fiche — personne n'a
            // cliqué sur rien, elle ne joue rien (`landingPath`). Sortie du lecteur : on la retrouve.
            skip_entrance: flying || !route::can_go_back(cx) || route::can_go_forward(cx),
        }
    }

    /// La fiche attend-elle encore ses images ? À appeler à chaque rendu une fois le titre connu.
    pub fn holding(&mut self, art_settled: bool, window: &Window) -> bool {
        if self.shown {
            return false;
        }
        let known_at = *self.known_at.get_or_insert_with(Instant::now);
        if art_settled || known_at.elapsed() >= HOLD {
            self.shown = true;
            return false;
        }
        // Le plafond tombe sans qu'aucune image n'arrive : on repasse à l'image suivante.
        window.request_animation_frame();
        true
    }

    pub fn cascade(&self) -> Cascade {
        Cascade {
            skip: self.skip_entrance,
        }
    }
}

impl MediaPage {
    /// La PORTE D'ARRIVÉE (`usePageArrivalGate`) : la fiche est prête quand sa vue et ses trois images
    /// sont là (`holding` faux) — jamais en attendant similaires, saisons ni extras ; un échec se montre
    /// aussitôt. Pose les repères de la mesure (contenu ; image principale). Rend « montrée » : la page
    /// quittée a commencé de s'effacer (le vol de l'affiche part de là ; les sections se demandent).
    pub(crate) fn report_arrival(&mut self, holding: bool, backdrop: bool, cx: &mut gpui::Context<Self>) -> bool {
        self.gate.report(
            page::Arrival {
                ready: !holding,
                instant: false,
            },
            cx,
        );
        if !holding {
            page::mark_arrival(page::ArrivalMark::Content, cx);
            if backdrop {
                page::mark_arrival(page::ArrivalMark::MainImage, cx);
            }
        }
        self.gate.revealed(cx)
    }
}

/// Une animation d'entrée retardée : GPUI n'a pas de délai, la courbe le porte.
fn delayed(delay: Duration, duration: Duration) -> Animation {
    let total = delay + duration;
    let start = delay.as_secs_f32() / total.as_secs_f32();
    let ease = theme::ease_out();
    Animation::new(total).with_easing(move |t| {
        if t <= start {
            0.0
        } else {
            ease(((t - start) / (1.0 - start)).clamp(0.0, 1.0))
        }
    })
}

impl Cascade {
    fn delay(index: usize) -> Duration {
        CASCADE_DELAY + CASCADE_STAGGER * index as u32
    }

    /// `fadeUp` : la `index`-ième ligne de la cascade monte de 10 points en apparaissant.
    pub fn rise<E>(&self, id: impl Into<ElementId>, index: usize, element: E) -> gpui::AnyElement
    where
        E: IntoElement + 'static,
    {
        if self.skip {
            return element.into_any_element();
        }
        // La montée ne déplace rien d'autre : un décalage RELATIF (le `transform` du CSS).
        div()
            .relative()
            .child(element)
            .with_animation(id, delayed(Self::delay(index), theme::DURATION_BASE), |wrapper, t| {
                wrapper.opacity(t).top(px(RISE * (1.0 - t)))
            })
            .into_any_element()
    }

    /// `fadeIn` / `logoReveal` : la `index`-ième ligne apparaît sans bouger.
    pub fn fade<E>(&self, id: impl Into<ElementId>, index: usize, element: E) -> gpui::AnyElement
    where
        E: IntoElement + Styled + 'static,
    {
        if self.skip {
            return element.into_any_element();
        }
        element
            .with_animation(id, delayed(Self::delay(index), theme::DURATION_BASE), |element, t| {
                element.opacity(t)
            })
            .into_any_element()
    }

    /// L'affiche : son propre fondu (`duration.slow`, `easeOut`), hors cascade.
    pub fn poster<E>(&self, id: impl Into<ElementId>, element: E) -> gpui::AnyElement
    where
        E: IntoElement + Styled + 'static,
    {
        if self.skip {
            return element.into_any_element();
        }
        element
            .with_animation(
                id,
                Animation::new(theme::DURATION_SLOW).with_easing(theme::ease_out()),
                |element, t| element.opacity(t),
            )
            .into_any_element()
    }
}
