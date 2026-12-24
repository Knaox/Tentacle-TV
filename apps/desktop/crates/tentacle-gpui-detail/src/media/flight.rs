//! LE VOL DE L'AFFICHE : au clic d'une carte, son visuel (posé par la carte du kit,
//! `cards::set_detail_origin`) part de sa place, grandit jusqu'à la scène de la fiche et s'y fond — la
//! fiche s'ouvre DEPUIS son affiche. Dessous, elle est dans son état final (pas de cascade).
//!
//! GPUI n'a pas de transformation : le visuel est une boîte dont la place et la taille sont posées à
//! chaque image, son image toujours recadrée pour la remplir. Mouvement réduit : pas de vol.
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Bounds, Corners, Pixels, RenderImage, Window, div, prelude::*, px};
use tentacle_gpui_kit::cards::{self, DetailOrigin};
use tentacle_gpui_kit::{device, page, theme};

use crate::paint::art::{self, Art, Fit};

/// Plus la fiche s'est fait attendre, plus le vol prend son temps — dans ces bornes.
const TRAVEL_MIN: f32 = 0.34;
const TRAVEL_MAX: f32 = 0.42;
const TRAVEL_WAIT_RATIO: f32 = 0.4;
/// La part du vol où le visuel est entier ; ensuite il se fond dans la scène.
const HELD: f32 = 0.22;
/// Le rayon d'une carte, celui du visuel au départ.
const CARD_RADIUS: f32 = 12.0;
/// La garde de la porte (`HOLD_GUARD_MS` du web) : au-delà, la fiche se montre quand même.
const HOLD_GUARD: Duration = Duration::from_millis(1300);
/// La page de la carte est partie depuis le clic : une fiche qui répond plus tard n'a plus d'où faire voler.
const LATE: Duration = Duration::from_millis(200);

pub struct Flight {
    origin: DetailOrigin,
    /// Le décollage : la fiche vient de se montrer.
    took_off: Option<(Instant, Duration)>,
    over: bool,
}

/// La durée du vol d'après l'attente entre le clic et la fiche prête. PUR.
pub fn travel(waited: Duration) -> Duration {
    Duration::from_secs_f32((TRAVEL_MIN + waited.as_secs_f32() * TRAVEL_WAIT_RATIO).min(TRAVEL_MAX))
}

/// La boîte du visuel (gauche, haut, largeur, hauteur) à la part `t` du vol. PUR.
pub fn frame_at(from: [f32; 4], to: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
}

/// Ce qu'on voit du visuel à la part `t` du vol. PUR.
pub fn opacity_at(t: f32) -> f32 {
    1.0 - ((t - HELD) / (1.0 - HELD)).clamp(0.0, 1.0)
}

impl Flight {
    /// L'origine posée par la carte cliquée pour ce titre, s'il y en a une.
    pub fn take(cx: &mut App, item_id: &str) -> Option<Self> {
        let origin = cards::take_detail_origin(cx, item_id)?;
        let size = origin.bounds.size;
        (size.width > px(0.0) && size.height > px(0.0)).then_some(Self {
            origin,
            took_off: None,
            over: device::reduced_motion(),
        })
    }

    /// Demande le visuel dès l'arrivée, pendant que la fiche se prépare : il est décodé au décollage.
    pub fn warm(&self, window: &mut Window, cx: &mut App) {
        if !self.over {
            Art::fetch(self.origin.image_url.as_deref(), window, cx);
        }
    }

    /// Le vol est fini : la fiche peut l'oublier.
    pub fn over(&self) -> bool {
        self.over
    }

    /// Le visuel en vol, à poser PAR-DESSUS la page. `target` : la boîte de l'image de la scène, repère
    /// de la page (son contenu commence à droite de la colonne).
    pub fn element(
        &mut self,
        target: Bounds<Pixels>,
        poster: Option<(Arc<RenderImage>, String)>,
        revealed: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        self.over |= self.took_off.is_none() && self.origin.at.elapsed() > LATE;
        if self.over {
            return None;
        }
        // Le visuel de la carte ; à défaut l'affiche de la fiche, déjà là : le même visuel.
        let image = Art::fetch(self.origin.image_url.as_deref(), window, cx);
        let picked = match (image.image().cloned(), self.origin.image_url.clone()) {
            (Some(picture), Some(url)) => Some((picture, url)),
            _ => poster,
        };
        let Some((picture, url)) = picked else {
            // Pas encore décodé : on l'attend tant que la page quittée tient, pas au-delà.
            self.over = revealed || image.settled();
            return None;
        };
        let place = page::place();
        let bounds = self.origin.bounds;
        let from = [
            f32::from(bounds.origin.x - place.left),
            f32::from(bounds.origin.y - place.top),
            f32::from(bounds.size.width),
            f32::from(bounds.size.height),
        ];
        let to = [
            f32::from(target.origin.x),
            f32::from(target.origin.y),
            f32::from(target.size.width),
            f32::from(target.size.height),
        ];
        // Le DÉCOLLAGE part avec le fondu de la page quittée : tant que la coquille la tient, le visuel
        // reste à sa place, dessous.
        if self.took_off.is_none() && !revealed && self.origin.at.elapsed() < HOLD_GUARD {
            return Some(visual(from, 1.0, 1.0, picture, url));
        }
        let now = Instant::now();
        let waited = now.saturating_duration_since(self.origin.at);
        let (took_off, duration) = *self.took_off.get_or_insert_with(|| (now, travel(waited)));
        let part = ((now - took_off).as_secs_f32() / duration.as_secs_f32()).min(1.0);
        if part >= 1.0 {
            self.over = true;
            return None;
        }
        window.request_animation_frame();
        let eased = theme::ease_out()(part);
        Some(visual(
            frame_at(from, to, eased),
            opacity_at(part),
            1.0 - eased,
            picture,
            url,
        ))
    }
}

/// Le visuel à sa place ; `rounded` : la part de ses coins de carte.
fn visual(
    [x, y, width, height]: [f32; 4],
    opacity: f32,
    rounded: f32,
    picture: Arc<RenderImage>,
    url: String,
) -> AnyElement {
    let radius = px(CARD_RADIUS * rounded);
    let fit = Fit::Cover {
        focus_x: 0.5,
        focus_y: 0.3,
    };
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
        .opacity(opacity)
        .child(art::painted(picture, url, fit, Corners::all(radius)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flight_lasts_as_long_as_the_wait_within_bounds() {
        assert_eq!(travel(Duration::ZERO), Duration::from_secs_f32(TRAVEL_MIN));
        assert_eq!(travel(Duration::from_secs(2)), Duration::from_secs_f32(TRAVEL_MAX));
        assert!(travel(Duration::from_millis(100)) > travel(Duration::ZERO));
    }

    #[test]
    fn the_picture_leaves_its_place_whole_and_melts_into_the_scene() {
        let (from, to) = ([100.0, 200.0, 120.0, 180.0], [-226.0, 0.0, 1440.0, 810.0]);
        assert_eq!((frame_at(from, to, 0.0), frame_at(from, to, 1.0)), (from, to));
        assert_eq!((opacity_at(0.0), opacity_at(HELD), opacity_at(1.0)), (1.0, 1.0, 0.0));
    }
}
