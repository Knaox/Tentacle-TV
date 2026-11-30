//! LA GARDE D'APRÈS-SAUT (I-1 : « après −10 s / +30 s, parfois la vidéo passe en accéléré pour
//! rattraper le son »).
//!
//! Le mécanisme est celui de mpv (`player/video.c`, mode `video-sync=audio`) : si, au redémarrage
//! d'un saut, l'image se retrouve EN RETARD sur l'horloge du son — horodatages du son discontinus
//! dans le flux (un HLS transcodé dont le transcodage repart), première image présentée tard (GPU
//! occupé par l'habillage qui s'anime au saut), décodeur matériel lent à repartir —, mpv rattrape en
//! COURANT : `time_frame` négatif (images affichées sans attendre) et `adjust_sync`, qui raccourcit
//! chaque image de 40 % tant que l'écart dépasse 0,3 s. 0,5 s d'écart, c'est ~2 s de vidéo à ×1,7.
//!
//! La garde regarde l'écart (`avsync`) pendant les quelques secondes qui suivent la reprise d'un
//! saut, et s'il devient visible, RÉALIGNE d'un coup : un saut exact à la position du SON (celle
//! qu'on entend) — un arrêt sur image bref au lieu d'une course de plusieurs secondes. Une seule
//! correction par saut, jamais sur son propre saut (aucune boucle). Hors de la fenêtre : rien n'est
//! lu, rien ne coûte.

/// La fenêtre surveillée après la reprise d'un saut.
pub const WINDOW_MS: f64 = 4_000.0;
/// Au-delà, la course se voit (mpv la lance à 0,3 s ; à 0,25 s on la devance).
pub const VISIBLE_AV_S: f64 = 0.25;
/// L'écart se relit à ce rythme dans la fenêtre (le fil d'évènements tourne à la cadence des images).
pub const POLL_MS: f64 = 50.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    /// Rien à surveiller.
    #[default]
    Idle,
    /// Un saut est en vol : sa reprise ouvrira la fenêtre.
    Seeking,
    /// La lecture est repartie après un saut, à cette heure (ms) ; dernière lecture de l'écart.
    Watching { since_ms: f64, polled_ms: f64 },
    /// La correction est partie : son propre saut ne rouvre pas de fenêtre.
    Correcting,
}

/// La décision : réaligner à la position du son.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Realign {
    pub to_seconds: f64,
    pub avsync: f64,
}

#[derive(Debug, Default)]
pub struct SeekGuard {
    phase: Phase,
}

impl SeekGuard {
    /// mpv commence un saut (`MPV_EVENT_SEEK`).
    pub fn on_seek(&mut self) {
        if self.phase != Phase::Correcting {
            self.phase = Phase::Seeking;
        }
    }

    /// La lecture repart (`MPV_EVENT_PLAYBACK_RESTART`) : après un saut, la fenêtre s'ouvre ; après
    /// la correction, elle reste fermée.
    pub fn on_restart(&mut self, now_ms: f64) {
        self.phase = match self.phase {
            Phase::Seeking => Phase::Watching {
                since_ms: now_ms,
                polled_ms: f64::NEG_INFINITY,
            },
            _ => Phase::Idle,
        };
    }

    /// Faut-il relire l'écart maintenant ? (La lecture coûte un appel synchrone à mpv.)
    pub fn wants_poll(&mut self, now_ms: f64) -> bool {
        match self.phase {
            Phase::Watching { since_ms, .. } if now_ms - since_ms > WINDOW_MS => {
                self.phase = Phase::Idle;
                false
            }
            Phase::Watching { polled_ms, .. } => now_ms - polled_ms >= POLL_MS,
            _ => false,
        }
    }

    /// L'écart relu : `avsync` (son − image, s), la position du son, et si le lecteur avance
    /// (`core-idle` faux : ni pause, ni saut, ni cache vide). Rend la correction à jouer.
    pub fn on_poll(
        &mut self,
        now_ms: f64,
        avsync: Option<f64>,
        audio_pts: Option<f64>,
        moving: bool,
    ) -> Option<Realign> {
        let Phase::Watching { since_ms, .. } = self.phase else {
            return None;
        };
        self.phase = Phase::Watching {
            since_ms,
            polled_ms: now_ms,
        };
        let (Some(avsync), Some(to_seconds)) = (avsync, audio_pts) else {
            return None;
        };
        if !moving || !avsync.is_finite() || !to_seconds.is_finite() || avsync.abs() < VISIBLE_AV_S {
            return None;
        }
        self.phase = Phase::Correcting;
        Some(Realign {
            to_seconds: to_seconds.max(0.0),
            avsync,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn watching(guard: &mut SeekGuard, at: f64) {
        guard.on_seek();
        guard.on_restart(at);
    }

    #[test]
    fn a_visible_gap_after_a_seek_realigns_once_on_the_audio() {
        let mut guard = SeekGuard::default();
        watching(&mut guard, 1_000.0);
        assert!(guard.wants_poll(1_010.0));
        assert_eq!(
            guard.on_poll(1_010.0, Some(0.02), Some(40.0), true),
            None,
            "une image d'écart : rien"
        );
        assert!(!guard.wants_poll(1_030.0), "relu au plus toutes les 50 ms");
        assert!(guard.wants_poll(1_070.0));
        let realign = guard.on_poll(1_070.0, Some(0.6), Some(40.5), true).expect("réaligné");
        assert_eq!(realign.to_seconds, 40.5);
        // Le saut de correction ne rouvre pas de fenêtre : aucune boucle.
        guard.on_seek();
        guard.on_restart(1_300.0);
        assert!(!guard.wants_poll(1_400.0));
    }

    #[test]
    fn nothing_is_read_outside_the_window_or_without_a_seek() {
        let mut guard = SeekGuard::default();
        guard.on_restart(0.0); // une reprise sans saut (fin de remplissage du cache)
        assert!(!guard.wants_poll(10.0));
        watching(&mut guard, 0.0);
        assert!(!guard.wants_poll(WINDOW_MS + 1.0), "fenêtre close");
        assert!(!guard.wants_poll(WINDOW_MS + 100.0));
    }

    #[test]
    fn a_paused_or_unknown_gap_never_corrects() {
        let mut guard = SeekGuard::default();
        watching(&mut guard, 0.0);
        assert_eq!(
            guard.on_poll(60.0, Some(0.9), Some(12.0), false),
            None,
            "en pause, l'écart ne court pas"
        );
        assert_eq!(guard.on_poll(120.0, None, Some(12.0), true), None);
        assert_eq!(guard.on_poll(180.0, Some(f64::NAN), Some(12.0), true), None);
        assert!(guard.wants_poll(240.0), "toujours surveillé");
    }

    #[test]
    fn a_new_user_seek_during_the_window_restarts_it() {
        let mut guard = SeekGuard::default();
        watching(&mut guard, 0.0);
        watching(&mut guard, 3_000.0);
        assert!(guard.wants_poll(6_500.0), "la fenêtre court depuis la DERNIÈRE reprise");
    }
}
