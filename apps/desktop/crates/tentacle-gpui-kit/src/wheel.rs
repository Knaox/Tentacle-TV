//! LA MOLETTE ET LES PISTES HORIZONTALES — à qui revient un geste (F-6, 24/11/2026).
//!
//! Damien : « je scroll, et mon scroll s'arrête parce qu'il va scroller les extraits de saison
//! plutôt que continuer à scroller la page. Pareil tout en bas : il scrolle casting et équipe. »
//! La règle, pour TOUTE l'app :
//!
//! - une piste horizontale ne prend QUE le geste horizontal : deux doigts de côté, la molette
//!   inclinable, Maj + molette (chaque plateforme la rend déjà en déplacement horizontal) ;
//! - une molette VERTICALE la traverse toujours : elle va à la page, jamais reprise de côté.
//!   Écart VOULU à la référence, dont `useHorizontalScroll` reprenait `deltaY` sur les bandes de
//!   la fiche : Chromium garde à la page un geste commencé sur la page, GPUI donne chaque cran à
//!   ce qui passe sous le pointeur — la page s'arrêtait net au milieu d'un défilement ;
//! - un geste que la piste a pris ne va pas plus loin : GPUI ne l'arrête pas de lui-même, et une
//!   zone verticale sans verrou d'axe reprendrait le déplacement horizontal À LA VERTICALE.
//!
//! `.horizontal_track()` est la SEULE façon de faire défiler de côté : un essai refuse tout
//! défilement horizontal écrit à la main ailleurs dans `apps/desktop/crates`.
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{
    Axis, Div, ElementId, Global, Pixels, Point, ScrollEvent, Stateful, TouchPhase, Window, canvas, prelude::*, px,
};

/// Deux crans à moins de ça : le même geste (`SCROLL_EVENT_SEPARATION` de GPUI).
const SAME_GESTURE: Duration = Duration::from_millis(28);
/// Le verrou d'un geste saute quand l'autre axe l'emporte de 1,9 fois, sur 6 points au moins
/// (`UNLOCK_PERCENT`, `UNLOCK_LOWER_BOUND` de GPUI).
const UNLOCK_RATIO: f32 = 1.9;
const UNLOCK_FLOOR: f32 = 6.0;

/// L'axe d'un geste PRÉCIS (pavé tactile, souris tactile) : pris à son premier cran, gardé
/// jusqu'à ce que l'autre axe l'emporte nettement. La même règle que le verrou que GPUI pose sur
/// la piste (`restrict_scroll_to_axis`), redite ici pour décider de la PROPAGATION — la piste et
/// la page ne se partagent jamais un geste.
#[derive(Clone, Copy, Debug, Default)]
pub struct AxisLatch {
    last: Option<Instant>,
    axis: Option<Axis>,
}

impl AxisLatch {
    /// Un cran du geste : son axe, ou `None` quand rien ne le verrouille (les deux passent).
    pub fn feed(&mut self, dx: f32, dy: f32, phase: TouchPhase, now: Instant) -> Option<Axis> {
        if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            *self = Self::default();
            return None;
        }
        let (x, y) = (dx.abs(), dy.abs());
        if x == 0.0 && y == 0.0 {
            if phase == TouchPhase::Started {
                *self = Self::default();
            }
            return None;
        }
        let starts = phase == TouchPhase::Started
            || self
                .last
                .is_none_or(|last| now.saturating_duration_since(last) >= SAME_GESTURE);
        if starts {
            self.axis = Some(dominant(dx, dy));
        } else if x.max(y) >= UNLOCK_FLOOR {
            match self.axis {
                Some(Axis::Vertical) if x > y && x >= y * UNLOCK_RATIO => self.axis = None,
                Some(Axis::Horizontal) if y > x && y >= x * UNLOCK_RATIO => self.axis = None,
                _ => {}
            }
        }
        self.last = Some(now);
        self.axis
    }
}

/// L'axe qui l'emporte dans un cran ; à égalité, la verticale (la page).
fn dominant(dx: f32, dy: f32) -> Axis {
    if dx.abs() > dy.abs() {
        Axis::Horizontal
    } else {
        Axis::Vertical
    }
}

/// Les CRANS que la molette vient de donner avec cet évènement, signés (`y` positif : vers le haut). Sous Linux et
/// Windows, un cran glisse sur plusieurs images (`vendor/gpui-pre`, retouche n° 9) : la première les porte tous, les
/// suivantes zéro. Pour ce qui avance d'un cran à la fois ; ce qui défile lit `delta`. Un pavé tactile n'en donne aucun.
pub fn notches(event: &ScrollEvent, window: &Window) -> Point<f32> {
    window
        .wheel_lines(event)
        .map(|lines| as_notches(lines, cfg!(target_os = "macos")))
}

/// Trois lignes font un cran ; macOS les accélère à son gré, chaque évènement y vaut un cran.
fn as_notches(lines: f32, accelerated: bool) -> f32 {
    match (lines == 0.0, accelerated) {
        (true, _) => 0.0,
        (_, true) => lines.signum(),
        (_, false) => lines / 3.0,
    }
}

/// Ce cran revient-il à la piste horizontale sous le pointeur ? Vrai : elle le garde, il ne va
/// pas plus loin. Faux : il continue vers la page.
pub fn track_takes(latch: &mut AxisLatch, dx: f32, dy: f32, precise: bool, phase: TouchPhase, now: Instant) -> bool {
    if !precise {
        // Un cran de molette : son axe se lit sur lui seul.
        return dominant(dx, dy) == Axis::Horizontal;
    }
    match latch.feed(dx, dy, phase, now) {
        Some(axis) => axis == Axis::Horizontal,
        None => dominant(dx, dy) == Axis::Horizontal,
    }
}

/// Le geste de molette en cours dans l'app (un pointeur, un geste).
#[derive(Default)]
struct Gesture(AxisLatch);

impl Global for Gesture {}

/// Une PISTE qui défile de côté — rangée de cartes, onglets, casting.
pub trait HorizontalTrack {
    /// La piste défile à l'horizontale et ne prend que le geste horizontal ; la molette
    /// verticale la traverse (en-tête du module). À la place de `overflow_x_scroll()`.
    fn horizontal_track(self) -> Self;
}

thread_local! {
    /// Les bandes (haut, bas) où une piste défile de côté : un geste horizontal y est à elle.
    static BANDS: RefCell<HashMap<ElementId, (Pixels, Pixels)>> = RefCell::new(HashMap::new());
}

/// Une piste occupe-t-elle cette hauteur de la fenêtre ? (Le glissé à deux doigts de la coquille, qui
/// revient en arrière, lui laisse alors le geste.)
pub fn over_track(at: gpui::Point<Pixels>) -> bool {
    BANDS.with_borrow(|bands| bands.values().any(|(top, bottom)| (*top..*bottom).contains(&at.y)))
}

/// La page change : ses pistes s'en vont avec elle.
pub fn forget_tracks() {
    BANDS.with_borrow_mut(HashMap::clear);
}

impl HorizontalTrack for Stateful<Div> {
    fn horizontal_track(mut self) -> Self {
        // Sa bande, relevée à chaque placement (elle suit le défilement de la page).
        let id = self.interactivity().element_id.clone();
        let probe = id.map(|id| {
            canvas(
                move |bounds, _, _| {
                    BANDS.with_borrow_mut(|bands| bands.insert(id, (bounds.top(), bounds.bottom())));
                },
                |_, _, _, _| {},
            )
            // Un point de large : GPUI compte cet enfant, PUIS ajoute les marges de la piste — large comme
            // elle, il rendait défilable, dans le vide, une rangée qui tient à l'écran.
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(px(1.0))
        });
        self.children(probe)
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            // Appelé APRÈS le défilement de la piste, AVANT celui de la page (ordre de GPUI).
            .on_scroll(|event: &ScrollEvent, window, cx| {
                let delta = event.delta.pixel_delta(window.line_height());
                let latch = &mut cx.default_global::<Gesture>().0;
                if track_takes(
                    latch,
                    f32::from(delta.x),
                    f32::from(delta.y),
                    event.delta.precise(),
                    event.touch_phase,
                    Instant::now(),
                ) {
                    cx.stop_propagation();
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const MOVED: TouchPhase = TouchPhase::Moved;

    #[test]
    fn a_vertical_wheel_always_goes_through_a_track() {
        let mut latch = AxisLatch::default();
        let now = Instant::now();
        // La molette d'une souris, un cran vers le bas : à la page.
        assert!(!track_takes(&mut latch, 0.0, -60.0, false, MOVED, now));
        // Maj + molette (rendue horizontale par la plateforme), molette inclinable : à la piste.
        assert!(track_takes(&mut latch, -60.0, 0.0, false, MOVED, now));
        // À égalité, la page.
        assert!(!track_takes(&mut latch, 40.0, 40.0, false, MOVED, now));
    }

    #[test]
    fn a_trackpad_gesture_keeps_the_axis_it_started_on() {
        let mut latch = AxisLatch::default();
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        // Deux doigts vers le bas : le geste est à la page…
        assert!(!track_takes(&mut latch, 1.0, -12.0, true, TouchPhase::Started, at(0)));
        // … et le reste quand le doigt dérive de côté sans l'emporter nettement.
        assert!(!track_takes(&mut latch, -9.0, -8.0, true, MOVED, at(8)));
        assert!(!track_takes(&mut latch, -5.0, -4.0, true, MOVED, at(16)));
        // Franchement de côté (1,9 fois, 6 points) : le verrou saute, le cran va à la piste.
        assert!(track_takes(&mut latch, -20.0, -2.0, true, MOVED, at(24)));
        // Un geste neuf, de côté : à la piste, même si la main monte un peu.
        assert!(track_takes(&mut latch, -14.0, 2.0, true, TouchPhase::Started, at(400)));
        assert!(track_takes(&mut latch, -6.0, 7.0, true, MOVED, at(408)));
        // La fin du geste ne déplace rien et lève le verrou.
        assert!(!track_takes(&mut latch, 0.0, 0.0, true, TouchPhase::Ended, at(416)));
        assert!(!track_takes(&mut latch, 0.0, -30.0, true, MOVED, at(424)));
    }

    #[test]
    fn a_pause_starts_a_new_gesture() {
        let mut latch = AxisLatch::default();
        let start = Instant::now();
        assert!(track_takes(&mut latch, -30.0, 0.0, true, MOVED, start));
        // Sans phase (plateformes qui ne la disent pas) : 28 ms de silence font un geste neuf.
        let later = start + Duration::from_millis(60);
        assert!(!track_takes(&mut latch, -2.0, -30.0, true, MOVED, later));
    }

    #[test]
    fn three_lines_make_a_notch_and_a_fine_wheel_gives_fractions() {
        assert_eq!(as_notches(3.0, false), 1.0);
        assert_eq!(as_notches(-6.0, false), -2.0);
        assert_eq!(as_notches(0.375, false), 0.125);
        // macOS : un évènement, un cran, quelle que soit son accélération.
        assert_eq!(as_notches(-0.1, true), -1.0);
        assert_eq!(as_notches(7.0, true), 1.0);
        assert_eq!(as_notches(0.0, true), 0.0);
    }

    /// La garde de F-6 : aucun défilement horizontal écrit à la main dans les crates du bureau —
    /// il reprendrait la molette verticale de la page. Tout passe par `.horizontal_track()`.
    #[test]
    fn every_horizontal_scroller_goes_through_the_track() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("desktop/crates");
        let needles = [concat!("overflow_x", "_scroll("), concat!("overflow", "_scroll(")];
        let mut found = Vec::new();
        let mut pending = vec![crates.to_path_buf()];
        while let Some(dir) = pending.pop() {
            for entry in std::fs::read_dir(&dir).expect("dossier lisible").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    pending.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs")
                    && !path.ends_with("tentacle-gpui-kit/src/wheel.rs")
                {
                    let source = std::fs::read_to_string(&path).unwrap_or_default();
                    if needles.iter().any(|needle| source.contains(needle)) {
                        found.push(path.strip_prefix(crates).unwrap_or(&path).display().to_string());
                    }
                }
            }
        }
        assert!(
            found.is_empty(),
            "défilement horizontal écrit à la main (employer `wheel::HorizontalTrack`) : {found:?}"
        );
    }
}
