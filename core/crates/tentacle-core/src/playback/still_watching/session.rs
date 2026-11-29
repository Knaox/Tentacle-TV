//! « Vous regardez encore ? » — la RÈGLE, horloge injectée : le même
//! minuteur pour le web, le bureau, le mobile et les téléviseurs.
//! L'adaptateur de chaque lecteur ne fait que rapporter les gestes, cadencer
//! `still_watching_tick` et appliquer la pause demandée.
//!
//! Portage à l'identique de `playback/stillWatchingSession.ts` (shared) :
//! - `watching` : le temps de LECTURE s'accumule (une pause, un chargement ne
//!   comptent pas) ; tout geste le remet à zéro. Le compteur traverse les
//!   épisodes : c'est l'enchaînement sans un geste qui pose la question ;
//! - `asking` : l'encart est là, le compte à rebours court ; un geste qui
//!   prouve une présence (une touche, un clic, « Continuer ») ramène à
//!   `watching` ;
//! - `paused` : le compte à rebours a expiré, la lecture est mise en pause et
//!   l'encart dit « Lecture en pause ». On en sort en RELANÇANT la lecture —
//!   par « Reprendre » ou par n'importe quel autre chemin —, jamais par un
//!   simple geste : il faut pouvoir cliquer « Reprendre » sans que l'encart
//!   disparaisse sous le pointeur.
//!
//! Le TypeScript rend la MÊME session quand rien ne change (comparaison par
//! identité) ; ici, une session ÉGALE : l'appelant compare par valeur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings::StillWatchingSettings;
use crate::playback::recovery::{js_max, js_min};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum StillWatchingPhase {
    Watching,
    Asking,
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingSession {
    pub phase: StillWatchingPhase,
    /// Le temps de lecture accumulé depuis le dernier geste.
    pub watched_ms: f64,
    /// Le dernier `tick` où la lecture tournait ; `null` sinon.
    pub last_tick_at: Option<f64>,
    /// Le début de la question.
    pub asked_at: Option<f64>,
    /// Le début de la pause demandée.
    pub paused_at: Option<f64>,
}

/// Un écart entre deux `tick` plus long que ceci n'est pas de la lecture :
/// l'appareil dormait, l'onglet était gelé. On n'en compte que ce plafond.
pub const STILL_WATCHING_MAX_TICK_GAP_MS: f64 = 5_000.0;

/// Le temps laissé au lecteur pour obéir à la pause. Passé ce délai, une
/// lecture qui tourne en `paused` est une REPRISE voulue (touche média,
/// casque, télécommande Jellyfin) : on ne la combat pas.
pub const STILL_WATCHING_PAUSE_GRACE_MS: f64 = 3_000.0;

pub const fn initial_still_watching_session() -> StillWatchingSession {
    StillWatchingSession {
        phase: StillWatchingPhase::Watching,
        watched_ms: 0.0,
        last_tick_at: None,
        asked_at: None,
        paused_at: None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StillWatchingTickInput {
    pub now: f64,
    pub playing: bool,
    pub settings: StillWatchingSettings,
}

/// La pause : tout de suite, l'encart passe à « Lecture en pause ».
fn paused(session: &StillWatchingSession, now: f64) -> StillWatchingSession {
    StillWatchingSession {
        phase: StillWatchingPhase::Paused,
        paused_at: Some(now),
        last_tick_at: None,
        ..*session
    }
}

/// Avance le minuteur.
pub fn still_watching_tick(session: &StillWatchingSession, input: &StillWatchingTickInput) -> StillWatchingSession {
    let StillWatchingTickInput { now, playing, settings } = *input;
    if !settings.enabled {
        let pristine = session.phase == StillWatchingPhase::Watching
            && session.watched_ms == 0.0
            && session.last_tick_at.is_none();
        return if pristine {
            *session
        } else {
            initial_still_watching_session()
        };
    }
    if session.phase == StillWatchingPhase::Paused {
        let settled = session
            .paused_at
            .is_some_and(|at| now - at >= STILL_WATCHING_PAUSE_GRACE_MS);
        return if playing && settled {
            still_watching_continue(now)
        } else {
            *session
        };
    }
    if session.phase == StillWatchingPhase::Asking {
        let expired = session.asked_at.is_some_and(|at| now - at >= settings.countdown_ms);
        return if expired { paused(session, now) } else { *session };
    }
    let elapsed = match session.last_tick_at {
        Some(last_tick_at) if playing => js_min(STILL_WATCHING_MAX_TICK_GAP_MS, js_max(0.0, now - last_tick_at)),
        _ => 0.0,
    };
    let watched_ms = session.watched_ms + elapsed;
    let last_tick_at = playing.then_some(now);
    if watched_ms >= settings.after_ms {
        return StillWatchingSession {
            phase: StillWatchingPhase::Asking,
            watched_ms,
            last_tick_at: None,
            asked_at: Some(now),
            paused_at: None,
        };
    }
    StillWatchingSession {
        watched_ms,
        last_tick_at,
        ..*session
    }
}

/// Un geste qui prouve une présence. En lecture : le compteur repart de
/// zéro. Pendant la question : c'est une réponse. En pause : rien (voir
/// l'en-tête).
pub fn still_watching_activity(session: &StillWatchingSession, now: f64) -> StillWatchingSession {
    match session.phase {
        StillWatchingPhase::Paused => *session,
        StillWatchingPhase::Watching if session.watched_ms == 0.0 => *session,
        StillWatchingPhase::Watching => StillWatchingSession {
            last_tick_at: session.last_tick_at,
            ..initial_still_watching_session()
        },
        StillWatchingPhase::Asking => still_watching_continue(now),
    }
}

/// « Continuer » / « Reprendre » : retour à la lecture, compteur à zéro.
pub fn still_watching_continue(now: f64) -> StillWatchingSession {
    StillWatchingSession {
        last_tick_at: Some(now),
        ..initial_still_watching_session()
    }
}

/// « Mettre en pause » pendant la question : la pause tout de suite, l'encart
/// passe à « Lecture en pause ».
pub fn still_watching_pause_now(session: &StillWatchingSession, now: f64) -> StillWatchingSession {
    if session.phase == StillWatchingPhase::Asking {
        paused(session, now)
    } else {
        *session
    }
}

/// Le lecteur doit-il (encore) être mis en pause ? Seulement pendant le délai
/// de grâce.
pub fn still_watching_needs_pause(session: &StillWatchingSession, playing: bool, now: f64) -> bool {
    if session.phase != StillWatchingPhase::Paused || !playing {
        return false;
    }
    session
        .paused_at
        .is_some_and(|at| now - at < STILL_WATCHING_PAUSE_GRACE_MS)
}

/// Le temps qui reste avant la pause, pendant la question ; 0 sinon. Jamais
/// plus que le décompte : une horloge lue AVANT la question (le premier rendu
/// de l'encart garde celle de son dernier battement) ne l'allonge pas — la
/// barre, armée une fois sur ce temps, se viderait bien après la pause.
pub fn still_watching_remaining_ms(session: &StillWatchingSession, now: f64, settings: &StillWatchingSettings) -> f64 {
    let Some(asked_at) = session.asked_at.filter(|_| session.phase == StillWatchingPhase::Asking) else {
        return 0.0;
    };
    let elapsed = js_max(0.0, now - asked_at);
    js_max(0.0, settings.countdown_ms - elapsed)
}
