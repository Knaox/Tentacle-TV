//! LES TÉMOINS ÉPHÉMÈRES du lecteur — le badge central (lecture / pause, son coupé / rétabli)
//! et la pilule de saut (« +30 s ») : leurs décisions, PURES.
//!
//! Portage à l'identique de `apps/web/src/hooks/playbackFlashState.ts` (`decideFlash`, `arm`)
//! et de l'accumulation de `useSkipFlash.ts`. Le badge se déduit de l'état `paused`, et le
//! lecteur se met lui-même en pause pour des raisons qui ne sont pas des intentions : quatre
//! règles s'y croisent — le démarrage qui n'est pas une bascule, les armements comptés du
//! glissement, leur péremption, et l'état inerte d'un rechargement de source. Aucun accès au
//! temps : `now` est passé par l'appelant.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Durée de validité d'un armement non consommé, en ms.
pub const FLASH_EXPIRY_MS: f64 = 3000.0;

/// Ce que le badge doit montrer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackFlashKind")]
pub enum FlashKind {
    Pause,
    Play,
    Mute,
    Unmute,
}

/// Le dernier état observé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "PlaybackFlashSeen")]
pub struct FlashSeen {
    pub paused: bool,
    pub muted: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "PlaybackFlashState")]
pub struct FlashState {
    /// `null` avant le premier passage.
    pub previous: Option<FlashSeen>,
    /// La lecture a-t-elle démarré une première fois ?
    pub started: bool,
    /// Horodatages des armements en attente.
    pub arms: Vec<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "PlaybackFlashInput")]
pub struct FlashInput {
    pub paused: bool,
    pub muted: bool,
    /// Le lecteur n'est pas dans un état stable (rechargement de source).
    pub inert: bool,
    pub now: f64,
}

/// Le nouvel état, et le badge éventuel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "PlaybackFlashStep")]
pub struct FlashStep {
    pub state: FlashState,
    pub kind: Option<FlashKind>,
}

/// Ajoute un armement : la prochaine bascule de pause sera avalée.
pub fn arm(mut state: FlashState, now: f64) -> FlashState {
    state.arms.push(now);
    state
}

/// Faut-il annoncer quelque chose ? L'ordre des règles compte :
///  1. avant le premier départ, on suit sans rien dire — un lecteur qui monte passe par la
///     pause puis la lecture, et personne n'a rien demandé ;
///  2. état inerte : on suit sans annoncer, y compris à la sortie de cet état ;
///  3. une bascule de pause consomme un armement s'il en reste un valide ;
///  4. la coupure du son ne compte que si la pause n'a pas bougé — un seul badge à la fois.
pub fn decide_flash(state: FlashState, input: FlashInput) -> FlashStep {
    let FlashInput {
        paused,
        muted,
        inert,
        now,
    } = input;
    let before = state.previous;
    let mut next = FlashState {
        previous: Some(FlashSeen { paused, muted }),
        ..state
    };
    if !next.started {
        next.started = !paused;
        return FlashStep {
            state: next,
            kind: None,
        };
    }
    let Some(before) = before.filter(|_| !inert) else {
        return FlashStep {
            state: next,
            kind: None,
        };
    };
    if before.paused != paused {
        let valid: Vec<f64> = next
            .arms
            .iter()
            .copied()
            .filter(|at| now - at < FLASH_EXPIRY_MS)
            .collect();
        let swallowed = !valid.is_empty();
        next.arms = valid.into_iter().skip(1).collect();
        let kind = (!swallowed).then_some(if paused { FlashKind::Pause } else { FlashKind::Play });
        return FlashStep { state: next, kind };
    }
    let kind = (before.muted != muted).then_some(if muted { FlashKind::Mute } else { FlashKind::Unmute });
    FlashStep { state: next, kind }
}

/// La pilule de saut (`useSkipFlash`) : des sauts DANS LE MÊME SENS s'additionnent tant que
/// la pilule est montrée (« +30 s » puis « +60 s ») ; un saut dans l'autre sens repart de lui.
pub fn skip_accumulate(shown: f64, delta: f64) -> f64 {
    if shown != 0.0 && shown.signum() == delta.signum() {
        shown + delta
    } else {
        delta
    }
}
