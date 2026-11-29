//! La PRÉSENCE de l'habillage : visible ou effacé, et où en est le geste (`.lgp-nude`,
//! `playerGlassMaterialize`) — apparition en 340 ms décalée par forme (`--lgp-order` × 30 ms,
//! après 28 ms), sortie plus rapide (180 ms). Pur : l'horloge est donnée.

use std::time::{Duration, Instant};

use super::tokens::{ENTER, ENTER_START, EXIT, STAGGER, ease_enter, ease_exit};

/// `--lg-player-native-lag` : le retard d'une sortie.
const EXIT_LAG: Duration = Duration::from_millis(8);
/// Le plus grand `--lgp-order` posé (le rond de sortie et le titre).
const LAST_ORDER: u32 = 2;

#[derive(Clone, Copy, Debug)]
pub struct Presence {
    shown: bool,
    since: Instant,
    /// Le niveau d'où part le geste en cours (un geste interrompu repart d'où il en était).
    from: f32,
}

impl Presence {
    pub fn new(shown: bool, now: Instant) -> Self {
        Self {
            shown,
            // Posé d'emblée : pas de geste au montage.
            since: now.checked_sub(ENTER * 4).unwrap_or(now),
            from: if shown { 0.0 } else { 1.0 },
        }
    }

    pub fn shown(&self) -> bool {
        self.shown
    }

    /// Bascule ; rend vrai si l'état change.
    pub fn set(&mut self, shown: bool, now: Instant) -> bool {
        if self.shown == shown {
            return false;
        }
        self.from = self.level(now, 0);
        self.shown = shown;
        self.since = now;
        true
    }

    /// De 0 (effacé) à 1 (posé), pour la forme de rang `order`.
    pub fn level(&self, now: Instant, order: u32) -> f32 {
        let elapsed = now.saturating_duration_since(self.since);
        if self.shown {
            let delay = ENTER_START + STAGGER * order;
            let t = progress(elapsed, delay, ENTER);
            self.from + (1.0 - self.from) * ease_enter()(t)
        } else {
            let t = progress(elapsed, EXIT_LAG, EXIT);
            self.from * (1.0 - ease_exit()(t))
        }
    }

    /// Le geste est fini pour toutes les formes : plus d'image à redemander.
    pub fn settled(&self, now: Instant) -> bool {
        let elapsed = now.saturating_duration_since(self.since);
        if self.shown {
            elapsed >= ENTER_START + STAGGER * LAST_ORDER + ENTER
        } else {
            elapsed >= EXIT_LAG + EXIT
        }
    }

    /// Encore à l'écran (visible, ou en train de sortir).
    pub fn mounted(&self, now: Instant) -> bool {
        self.shown || !self.settled(now)
    }
}

fn progress(elapsed: Duration, delay: Duration, span: Duration) -> f32 {
    if elapsed <= delay {
        return 0.0;
    }
    ((elapsed - delay).as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shown_chrome_is_settled_at_mount() {
        let now = Instant::now();
        let presence = Presence::new(true, now);
        assert!(presence.settled(now));
        assert!((presence.level(now, 2) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn hiding_fades_faster_than_showing() {
        let start = Instant::now();
        let mut presence = Presence::new(true, start);
        assert!(presence.set(false, start));
        assert!(presence.mounted(start + Duration::from_millis(100)));
        assert!(presence.level(start + Duration::from_millis(100), 0) < 1.0);
        assert!(!presence.mounted(start + Duration::from_millis(200)));
        assert!(presence.set(true, start + Duration::from_millis(200)));
        // Les formes arrivent décalées : le rang 2 part après le rang 0.
        let mid = start + Duration::from_millis(200 + 60);
        assert!(presence.level(mid, 0) > presence.level(mid, 2));
        assert!(presence.settled(start + Duration::from_millis(200 + 28 + 60 + 340)));
    }

    #[test]
    fn an_interrupted_exit_resumes_from_where_it_was() {
        let start = Instant::now();
        let mut presence = Presence::new(true, start);
        presence.set(false, start);
        let mid = start + Duration::from_millis(90);
        let before = presence.level(mid, 0);
        presence.set(true, mid);
        assert!((presence.level(mid, 0) - before).abs() < 1e-4);
    }
}
