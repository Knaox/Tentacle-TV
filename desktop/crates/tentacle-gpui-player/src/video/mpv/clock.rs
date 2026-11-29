//! L'HORLOGE du lecteur, DATÉE — pour Watch Together (`mpvClock.ts` de la référence).
//!
//! L'état publié du lecteur porte une position étranglée à 8 Hz et sans heure : lue telle quelle,
//! elle date de jusqu'à 125 ms, d'un montant qui varie. Ici, chaque valeur est datée À SA LECTURE
//! sur le fil d'évènements de mpv (heure murale, ms) : qui la lit plus tard sait de quand elle est.
//!
//! Deux horloges : `time-pos` est la position de l'IMAGE affichée (elle avance par sauts d'une
//! image, 42 ms à 24 i/s) ; `audio-pts` est l'horloge du SON — continue, celle qu'on entend, de
//! même nature que le `currentTime` d'un navigateur. Deux lecteurs comparés sur l'horloge du son
//! n'ont pas ce biais d'une image. Elle ne vaut qu'en lecture : en pause, après un saut ou pendant
//! un remplissage du cache elle est figée ou périmée, et l'image fait foi.
//!
//! Une mesure d'AVANT un changement d'allure (pause, reprise, saut, cache vide) ne s'extrapole
//! jamais : prise à l'arrêt il y a dix secondes, elle ferait croire le lecteur dix secondes plus loin.

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use super::node::Node;

/// Au-delà, l'horloge du son est périmée (mpv n'en dit plus rien quand rien ne joue).
const AUDIO_MAX_AGE_MS: f64 = 400.0;
/// Au-delà, les deux horloges ne parlent pas du même instant (saut en vol) : l'image fait foi.
const AUDIO_MAX_GAP_S: f64 = 1.0;

/// Une position du flux (secondes) et l'heure murale (ms depuis 1970) de sa mesure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClockSample {
    pub position: f64,
    pub at_ms: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Samples {
    video: Option<ClockSample>,
    audio: Option<ClockSample>,
    restarts: u64,
    /// L'heure du dernier changement d'allure : une mesure plus ancienne ne s'extrapole pas.
    pace_since_ms: f64,
}

/// Les dernières mesures, écrites par le fil d'évènements de mpv, lues par l'interface.
#[derive(Default)]
pub struct PlayClock {
    samples: Mutex<Samples>,
}

/// L'heure murale, en millisecondes (fraction gardée) — la même base que le moteur (`now_ms`).
pub fn wall_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| since.as_micros() as f64 / 1_000.0)
}

/// L'échantillon à retenir à `now_ms` : le son s'il est frais et cohérent avec l'image, sinon l'image.
pub fn pick_sample(video: Option<ClockSample>, audio: Option<ClockSample>, now_ms: f64) -> Option<ClockSample> {
    let video = video?;
    match audio {
        Some(audio)
            if audio.position.is_finite()
                && now_ms - audio.at_ms <= AUDIO_MAX_AGE_MS
                && (audio.position - video.position).abs() <= AUDIO_MAX_GAP_S =>
        {
            Some(audio)
        }
        _ => Some(video),
    }
}

/// La position à dire à `now_ms`. `moving` : le lecteur avance vraiment (ni pause, ni saut, ni cache
/// vide) — alors la mesure la plus juste d'APRÈS le dernier changement d'allure, avec son heure ;
/// sinon (à l'arrêt, ou rien de mesuré depuis) la dernière position de l'image, vraie maintenant.
fn position_at(samples: &Samples, now_ms: f64, moving: bool) -> Option<ClockSample> {
    let still = ClockSample {
        position: samples.video?.position,
        at_ms: now_ms,
    };
    if !moving {
        return Some(still);
    }
    let fresh = |sample: &ClockSample| sample.at_ms >= samples.pace_since_ms;
    Some(pick_sample(samples.video.filter(fresh), samples.audio.filter(fresh), now_ms).unwrap_or(still))
}

impl PlayClock {
    fn write(&self, change: impl FnOnce(&mut Samples)) {
        if let Ok(mut samples) = self.samples.lock() {
            change(&mut samples);
        }
    }

    /// Une propriété de mpv, à sa lecture sur le fil d'évènements. Faux : elle n'est qu'à l'horloge
    /// (`audio-pts`, à chaque image) — elle ne remonte pas à l'interface.
    pub fn heard(&self, name: &str, value: &Node) -> bool {
        let at_ms = wall_ms();
        match (name, value.as_f64()) {
            ("time-pos", Some(position)) => self.write(|samples| samples.video = Some(ClockSample { position, at_ms })),
            ("audio-pts", Some(position)) => {
                self.write(|samples| samples.audio = Some(ClockSample { position, at_ms }))
            }
            ("pause" | "paused-for-cache" | "seeking", _) => self.pace_changed(),
            _ => {}
        }
        name != "audio-pts"
    }

    /// L'allure change (pause, reprise, saut, cache) : les mesures d'avant ne s'extrapolent plus, et
    /// l'horloge du son d'avant ne dit plus rien.
    pub fn pace_changed(&self) {
        let at_ms = wall_ms();
        self.write(|samples| {
            samples.pace_since_ms = at_ms;
            samples.audio = None;
        });
    }

    /// `playback-restart` : la lecture repart (première image, saut abouti).
    pub fn restarted(&self) {
        self.pace_changed();
        self.write(|samples| samples.restarts += 1);
    }

    /// Un fichier s'ouvre : rien de ce qui a été mesuré ne le concerne.
    pub fn reset(&self) {
        self.write(|samples| *samples = Samples::default());
    }

    /// La position du lecteur à dire maintenant, et de quand elle date (`position_at`).
    pub fn position(&self, moving: bool) -> Option<ClockSample> {
        let samples = *self.samples.lock().ok()?;
        position_at(&samples, wall_ms(), moving)
    }

    /// Le nombre de `playback-restart` vus : un saut abouti en ajoute un.
    pub fn restarts(&self) -> u64 {
        self.samples.lock().map_or(0, |samples| samples.restarts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(position: f64, at_ms: f64) -> Option<ClockSample> {
        Some(ClockSample { position, at_ms })
    }

    #[test]
    fn the_sound_clock_is_kept_while_it_is_fresh_and_close_to_the_picture() {
        // Les cas de `mpvClock.test.ts` : son frais → le son ; périmé, absent, ou loin de l'image → l'image.
        assert_eq!(
            pick_sample(at(10.0, 1_000.0), at(10.02, 1_050.0), 1_100.0),
            at(10.02, 1_050.0)
        );
        assert_eq!(
            pick_sample(at(10.0, 1_000.0), at(10.02, 500.0), 1_100.0),
            at(10.0, 1_000.0)
        );
        assert_eq!(pick_sample(at(10.0, 1_000.0), None, 1_100.0), at(10.0, 1_000.0));
        assert_eq!(
            pick_sample(at(50.0, 1_000.0), at(10.02, 1_050.0), 1_100.0),
            at(50.0, 1_000.0)
        );
        assert_eq!(
            pick_sample(at(10.0, 1_000.0), at(f64::NAN, 1_050.0), 1_100.0),
            at(10.0, 1_000.0)
        );
        // Sans image mesurée, rien : la position n'est pas connue.
        assert_eq!(pick_sample(None, at(10.0, 1_050.0), 1_100.0), None);
    }

    #[test]
    fn a_measure_from_before_a_change_of_pace_is_never_extrapolated() {
        let mut samples = Samples {
            video: at(12.0, 1_000.0),
            audio: at(12.01, 1_010.0),
            ..Samples::default()
        };
        // En lecture : le son, à l'heure de sa mesure.
        assert_eq!(position_at(&samples, 1_100.0, true), at(12.01, 1_010.0));
        // À l'arrêt : l'image, vraie maintenant.
        assert_eq!(position_at(&samples, 9_000.0, false), at(12.0, 9_000.0));
        // La lecture reprend dix secondes plus tard : rien de mesuré depuis → l'image, maintenant
        // (jamais 12 s datée d'il y a dix secondes, que le moteur prolongerait jusqu'à 22 s).
        samples.pace_since_ms = 11_000.0;
        assert_eq!(position_at(&samples, 11_020.0, true), at(12.0, 11_020.0));
        // La première mesure d'après fait foi, avec son heure.
        samples.video = at(12.04, 11_040.0);
        assert_eq!(position_at(&samples, 11_060.0, true), at(12.04, 11_040.0));
        assert_eq!(position_at(&Samples::default(), 1.0, true), None);
    }

    #[test]
    fn the_clock_hears_mpv_and_keeps_the_sound_clock_for_itself() {
        let clock = PlayClock::default();
        assert!(clock.heard("time-pos", &Node::Double(3.0)));
        assert!(
            !clock.heard("audio-pts", &Node::Double(3.01)),
            "le son ne remonte pas à l'interface"
        );
        assert_eq!(clock.position(true).map(|sample| sample.position), Some(3.01));
        // Une pause : l'horloge du son d'avant est oubliée.
        assert!(clock.heard("pause", &Node::Flag(true)));
        assert_eq!(clock.position(false).map(|sample| sample.position), Some(3.0));
        clock.restarted();
        assert_eq!(clock.restarts(), 1);
        clock.reset();
        assert_eq!(clock.position(true), None);
        assert_eq!(clock.restarts(), 0);
    }
}
