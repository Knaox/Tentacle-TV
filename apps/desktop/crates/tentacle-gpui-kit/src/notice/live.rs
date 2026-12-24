//! CE QUI BOUGE : un avis arrive en glissant d'en haut, les autres s'écartent, il repart plus vite qu'il n'est venu. Tout
//! se calcule ici, sans rien dessiner ; au repos, rien ne demande d'image.
use std::time::{Duration, Instant};

use gpui::{Pixels, SharedString};

use super::Notice;
use super::pile::{self, Arrived};
use crate::{device, theme};

/// Ce qui sépare deux avis.
const GAP: f32 = 8.0;
/// Il arrive, il repart ; et la hauteur dont il tombe.
pub(super) const ENTER: Duration = Duration::from_millis(280);
const EXIT: Duration = Duration::from_millis(150);
const FALL: f32 = 14.0;
/// Le temps de rejoindre une place qui bouge (une moitié du chemin à chaque fois).
const FOLLOW: f32 = 0.055;

/// Un avis à l'écran.
pub(super) struct Live {
    pub notice: Notice,
    pub born: Instant,
    pub leaving: Option<Instant>,
    /// Sa hauteur, mesurée ; rien ne se montre avant.
    pub height: Option<Pixels>,
    /// Où il est, où il va.
    pub y: Option<f32>,
}

/// Les avis à l'écran, du haut au bas.
#[derive(Default)]
pub(super) struct Lives {
    pub live: Vec<Live>,
    /// Quand chaque clé est arrivée : l'ordre de la pile.
    arrivals: Vec<(SharedString, u64)>,
    count: u64,
    last: Option<Instant>,
}

impl Lives {
    /// Met à jour ce qui est à l'écran d'après ce que les sources disent.
    pub fn follow(&mut self, said: Vec<Notice>, now: Instant) {
        self.arrivals.retain(|(key, _)| said.iter().any(|one| one.key == *key));
        let mut all = Vec::with_capacity(said.len());
        for notice in said {
            let known = self
                .arrivals
                .iter()
                .find(|(key, _)| *key == notice.key)
                .map(|(_, order)| *order);
            let order = known.unwrap_or_else(|| {
                self.count += 1;
                self.arrivals.push((notice.key.clone(), self.count));
                self.count
            });
            all.push(Arrived { notice, order });
        }
        let chosen = pile::choose(all);
        let mut next: Vec<Live> = Vec::with_capacity(chosen.len());
        for one in chosen {
            let before = self.live.iter().position(|live| live.notice.key == one.notice.key);
            let mut live = before.map_or(
                Live {
                    notice: one.notice.clone(),
                    born: now,
                    leaving: None,
                    height: None,
                    y: None,
                },
                |at| self.live.swap_remove(at),
            );
            live.notice = one.notice;
            // Il partait et revient : il repart de là où il en est.
            if live.leaving.take().is_some() {
                live.born = now;
            }
            next.push(live);
        }
        // Ceux qui ne se disent plus s'en vont, à leur place.
        for mut gone in self.live.drain(..) {
            let since = *gone.leaving.get_or_insert(now);
            if now.saturating_duration_since(since) < EXIT && gone.height.is_some() {
                next.push(gone);
            }
        }
        self.live = next;
    }

    /// Rapproche chacun de sa place. Rend vrai tant que quelque chose bouge.
    pub fn settle(&mut self, now: Instant) -> bool {
        let still = device::reduced_motion();
        let step = self.last.map_or(1.0, |last| {
            let elapsed = (now - last).as_secs_f32().min(0.05);
            1.0 - (-elapsed / FOLLOW).exp()
        });
        let (mut top, mut moving) = (0.0, false);
        for live in &mut self.live {
            let Some(height) = live.height else {
                moving = true;
                continue;
            };
            if live.leaving.is_some() {
                moving = true;
                continue;
            }
            let from = live.y.unwrap_or(top);
            let near = still || (top - from).abs() < 0.4;
            let y = if near { top } else { from + (top - from) * step };
            live.y = Some(y);
            moving |= !near || now.saturating_duration_since(live.born) < ENTER;
            top += f32::from(height) + GAP;
        }
        self.last = moving.then_some(now);
        moving
    }
}

/// Ce que l'arrivée ou le départ font d'un avis : son opacité, et ce qui le sépare encore de sa place.
pub(super) fn travel(live: &Live, now: Instant) -> (f32, f32) {
    let fall = if device::reduced_motion() { 0.0 } else { FALL };
    if let Some(since) = live.leaving {
        let t = (now.saturating_duration_since(since).as_secs_f32() / EXIT.as_secs_f32()).min(1.0);
        return (1.0 - t, -fall * 0.5 * t);
    }
    if live.height.is_none() {
        return (0.0, 0.0);
    }
    let t = (now.saturating_duration_since(live.born).as_secs_f32() / ENTER.as_secs_f32()).min(1.0);
    let t = theme::ease_out()(t);
    (t, -fall * (1.0 - t))
}
