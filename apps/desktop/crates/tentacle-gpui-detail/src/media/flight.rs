//! LE VOL DE L'AFFICHE — `DetailOpenOverlay.tsx`, `DetailFlight.tsx` : au clic d'une carte, son
//! visuel (posé par la carte du kit, `cards::set_detail_origin`) vole de sa place jusqu'à l'affiche
//! de la fiche pendant que la page quittée s'efface ; l'affiche attend qu'il se pose, puis il se
//! retire. La fiche, dessous, est dans son état FINAL (pas de cascade : `skipsEntrance`).
//!
//! GPUI n'a pas de transformation : le visuel est une boîte dont la place et la taille sont posées à
//! chaque image (une seule boîte, 240 à 320 ms).
use std::time::{Duration, Instant};

use std::sync::Arc;

use gpui::{AnyElement, App, Bounds, Corners, Pixels, RenderImage, Window, div, prelude::*, px};
use tentacle_gpui_kit::cards::{self, DetailOrigin};
use tentacle_gpui_kit::{page, theme};

use crate::paint::art::{self, Art, Fit};

/// `TRAVEL_MIN_S`, `TRAVEL_MAX_S`, `TRAVEL_WAIT_RATIO` : plus la fiche s'est fait attendre, plus le
/// vol prend son temps — dans ces bornes.
const TRAVEL_MIN: f32 = 0.24;
const TRAVEL_MAX: f32 = 0.32;
const TRAVEL_WAIT_RATIO: f32 = 0.4;
/// `ASPECT_TOLERANCE` : au-delà, les deux visuels n'ont pas la même forme — pas de vol, un fondu.
const ASPECT_TOLERANCE: f32 = 0.06;
/// Le retrait du visuel posé (`LIFT` : `duration.pageOut`).
const LIFT: Duration = Duration::from_millis(120);
/// Le rayon d'une carte (`--radius-lg`), celui du visuel au départ.
const CARD_RADIUS: f32 = 12.0;

pub struct Flight {
    origin: DetailOrigin,
    /// Le décollage : la fiche vient de se montrer.
    took_off: Option<(Instant, Duration)>,
    landed: Option<Instant>,
}

/// La garde de la porte (`HOLD_GUARD_MS` du web) : au-delà, la fiche se montre quand même.
const HOLD_GUARD: Duration = Duration::from_millis(1300);

/// La durée du vol d'après l'attente entre le clic et la fiche prête.
pub fn travel(waited: Duration) -> Duration {
    Duration::from_secs_f32((TRAVEL_MIN + waited.as_secs_f32() * TRAVEL_WAIT_RATIO).min(TRAVEL_MAX))
}

/// Les deux visuels ont-ils la même forme (`sameAspect`) ?
pub fn same_aspect(from: (f32, f32), to: (f32, f32)) -> bool {
    let (a, b) = (from.0 / from.1, to.0 / to.1);
    ((a - b).abs() / b) <= ASPECT_TOLERANCE
}

/// La boîte du visuel à la part `t` du vol : il glisse vers sa cible et grandit d'un seul facteur
/// (`flightToTransform` : translation, puis échelle depuis son coin haut gauche).
pub fn frame_at(from: [f32; 4], to: [f32; 4], t: f32) -> [f32; 4] {
    let scale = 1.0 + (to[2] / from[2] - 1.0) * t;
    [
        from[0] + (to[0] - from[0]) * t,
        from[1] + (to[1] - from[1]) * t,
        from[2] * scale,
        from[3] * scale,
    ]
}

impl Flight {
    /// L'origine posée par la carte cliquée pour ce titre, s'il y en a une.
    pub fn take(cx: &mut App, item_id: &str) -> Option<Self> {
        cards::take_detail_origin(cx, item_id).map(|origin| Self {
            origin,
            took_off: None,
            landed: None,
        })
    }

    /// L'affiche de la fiche reste cachée tant que le visuel ne s'est pas posé.
    pub fn conceals_poster(&self) -> bool {
        self.landed.is_none()
    }

    /// Le vol est fini et retiré : la fiche peut l'oublier.
    pub fn over(&self) -> bool {
        self.landed.is_some_and(|at| at.elapsed() >= LIFT)
    }

    /// Le visuel en vol, à poser PAR-DESSUS la page (place en points, repère de la page). `target` :
    /// la place de l'affiche de la fiche.
    pub fn element(
        &mut self,
        target: Bounds<Pixels>,
        poster: Option<(Arc<RenderImage>, String)>,
        revealed: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        // Le visuel de la carte ; s'il n'est pas décodé sous cette adresse (la carte le décode à SA
        // taille, sous une autre clé du cache), l'affiche de la fiche, déjà décodée : le même visuel —
        // sans quoi le vol se posait d'emblée, invisible (constaté au banc).
        let image = Art::fetch(self.origin.image_url.as_deref(), window, cx);
        let picked = match (image.image().cloned(), self.origin.image_url.clone()) {
            (Some(picture), Some(url)) => Some((picture, url)),
            _ => poster,
        };
        let Some((picture, url)) = picked else {
            // Rien à faire voler (pas d'image, ou pas encore là) : l'affiche se montre.
            self.landed.get_or_insert_with(|| Instant::now() - LIFT);
            return None;
        };
        // Le repère de la page commence à droite de la colonne.
        let place = page::place();
        let from = [
            f32::from(self.origin.bounds.origin.x - place.left),
            f32::from(self.origin.bounds.origin.y - place.top),
            f32::from(self.origin.bounds.size.width),
            f32::from(self.origin.bounds.size.height),
        ];
        let to = [
            f32::from(target.origin.x),
            f32::from(target.origin.y),
            f32::from(target.size.width),
            f32::from(target.size.height),
        ];
        let flies = from[2] > 0.0 && from[3] > 0.0 && same_aspect((from[2], from[3]), (to[2], to[3]));
        let now = Instant::now();
        // Le DÉCOLLAGE part avec le fondu de la page quittée (`openingStep({ revealed })`) : tant que la
        // coquille la tient, le visuel reste à sa place, dessous. Le signal est celui de la porte
        // d'arrivée (`ArrivalClaim::revealed` : la coquille réveille la fiche à cet instant).
        if self.took_off.is_none() && !revealed && self.origin.at.elapsed() < HOLD_GUARD {
            return Some(self.visual(from, from, 0.0, 1.0, picture, url));
        }
        let (took_off, duration) = *self
            .took_off
            .get_or_insert_with(|| (now, travel(now.saturating_duration_since(self.origin.at))));
        let part = if flies {
            ((now - took_off).as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0)
        } else {
            // Pas la même forme : le visuel reste à sa place et se retire (`FlightFade`).
            1.0
        };
        if part >= 1.0 {
            self.landed.get_or_insert(now);
        }
        let lift = match self.landed {
            Some(at) => 1.0 - (theme::ease_out())((at.elapsed().as_secs_f32() / LIFT.as_secs_f32()).clamp(0.0, 1.0)),
            None => 1.0,
        };
        if lift <= 0.0 {
            return None;
        }
        window.request_animation_frame();
        let eased = (theme::ease_out())(part);
        let frame = if flies { frame_at(from, to, eased) } else { from };
        Some(self.visual(from, frame, eased, lift, picture, url))
    }

    /// Le visuel à sa place `frame` ; `lifted` : l'avancée du vol (l'ombre soulevée paraît avec lui).
    fn visual(
        &self,
        from: [f32; 4],
        frame: [f32; 4],
        lifted: f32,
        opacity: f32,
        picture: Arc<RenderImage>,
        url: String,
    ) -> AnyElement {
        let [x, y, width, height] = frame;
        let radius = px(CARD_RADIUS * width / from[2].max(1.0));
        // L'ombre du visuel soulevé (`--elev-3`) paraît avec le vol.
        let shadow = theme::elev_3()
            .into_iter()
            .map(|mut layer| {
                layer.color = layer.color.opacity(lifted);
                layer
            })
            .collect::<Vec<_>>();
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(width))
            .h(px(height))
            .rounded(radius)
            .shadow(shadow)
            .opacity(opacity)
            .child(art::painted(
                picture,
                url,
                Fit::Cover {
                    focus_x: 0.5,
                    focus_y: 0.5,
                },
                Corners::all(radius),
            ))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_duree_du_vol_suit_l_attente_dans_ses_bornes() {
        assert_eq!(travel(Duration::ZERO), Duration::from_secs_f32(0.24));
        assert_eq!(travel(Duration::from_millis(100)), Duration::from_secs_f32(0.28));
        assert_eq!(travel(Duration::from_secs(2)), Duration::from_secs_f32(0.32));
    }

    #[test]
    fn une_affiche_vole_vers_une_affiche_pas_vers_une_vignette() {
        assert!(same_aspect((180.0, 270.0), (240.0, 360.0)));
        assert!(same_aspect((151.0, 226.5), (240.0, 360.0)));
        assert!(!same_aspect((320.0, 180.0), (240.0, 360.0)));
    }

    #[test]
    fn le_visuel_part_de_sa_place_et_se_pose_sur_l_affiche() {
        let (from, to) = ([100.0, 200.0, 120.0, 180.0], [64.0, 484.0, 240.0, 360.0]);
        assert_eq!(frame_at(from, to, 0.0), from);
        assert_eq!(frame_at(from, to, 1.0), to);
        assert_eq!(frame_at(from, to, 0.5), [82.0, 342.0, 180.0, 270.0]);
    }
}
