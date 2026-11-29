//! La reprise d'une lecture quand un serveur tombe — la DÉCISION, commune
//! aux téléviseurs : à chaque observation, ce qu'il faut dire, s'il faut
//! sonder, s'il faut relancer le flux.
//!
//! Portage à l'identique de `player/playbackRecovery.ts` (tv-core). Mesuré au
//! simulateur (2026-10-01) : Jellyfin coupé, la lecture continue sur ce qui
//! est chargé (~8 s en transcodage, ~45 s sur PrismCore), puis s'arrête sur
//! un indicateur, sans un mot, à jamais — même au retour du serveur. D'où :
//! - tant que ça joue, on le DIT sans gêner (`degraded`) ;
//! - quand ça s'arrête, on attend le serveur et on le dit (`waiting`) ;
//! - dès qu'il répond, on relance le flux à la position (`restart`), sous la
//!   même forme — jamais le transcodage forcé d'une erreur de format ;
//! - si les relances restent vaines, serveur joignable, on rend la main à
//!   l'utilisateur (`stuck`).
//!
//! Un TRANSCODAGE qui se fait attendre n'est ni une panne ni une connexion
//! lente : le serveur travaille. Le relancer tuait ce qu'il avait déjà fait.
//! Tant que quelque chose progresse, rien de bloquant (`transcoding`) ; deux
//! minutes sans rien, la main à l'utilisateur. Le réseau n'est accusé
//! (`slow`) que MESURÉ sous le besoin du flux (`network_shortfall`).

use super::js_math::{js_max, js_min};
use super::network_shortfall::{NetworkShortfall, network_shortfall};
use super::recovery_types::{
    RecoveryCause, RecoveryCulprit, RecoveryDecision, RecoveryHealth, RecoveryInput, RecoveryPhase,
};

/// Un arrêt plus court ne dit rien : un remplissage ordinaire.
pub const STALL_GRACE_MS: f64 = 4_000.0;
/// Cadence des sondes pendant un incident.
pub const PROBE_EVERY_MS: f64 = 5_000.0;
/// Un arrêt sans coupable connu (ni serveur à terre, ni réseau mesuré trop
/// lent), hors transcodage : on relance après ce délai.
pub const SLOW_RESTART_AFTER_MS: f64 = 12_000.0;
/// Entre deux relances : le temps qu'un flux relancé démarre (mesuré :
/// 0,7 s sur PrismCore, 2,1 s en transcodage).
pub const RESTART_COOLDOWN_MS: f64 = 10_000.0;
/// Au-delà, les relances automatiques cessent : la main à l'utilisateur.
pub const MAX_VAIN_RESTARTS: f64 = 2.0;
/// Ce qui est chargé n'a pas grossi depuis : on vérifie la source.
pub const STARVING_PROBE_MS: f64 = 10_000.0;
/// Sans incident, une vérification au plus toutes les…
pub const IDLE_PROBE_EVERY_MS: f64 = 30_000.0;
/// Un transcodage sans AUCUNE progression depuis : la main à l'utilisateur.
/// Avant, la patience : un serveur lent finit par livrer.
pub const NO_PROGRESS_MS: f64 = 120_000.0;
/// Un transcodage sans aucune donnée depuis : on recharge la MÊME session, au
/// plus une fois par période. Mesuré (2026-10-02, transcodage simulé à ×0,3) :
/// après un rechargement, AVPlayer abandonne un segment lent au bout de ~6 s
/// puis ne le redemande PLUS — aucune erreur, attente sans fin, alors que le
/// serveur a produit la suite. Un élément neuf la redemande.
pub const NUDGE_AFTER_MS: f64 = 30_000.0;

/// Rien depuis `NUDGE_AFTER_MS`, et pas de rechargement plus récent :
/// recharger la même session.
pub fn nudge(now: f64, quiet_since: f64, last_reload_at: Option<f64>) -> bool {
    now - quiet_since >= NUDGE_AFTER_MS && last_reload_at.is_none_or(|at| now - at >= NUDGE_AFTER_MS)
}

/// Le plus ancien des instants connus.
fn earliest(stamps: [Option<f64>; 3]) -> Option<f64> {
    stamps.into_iter().flatten().reduce(js_min)
}

fn decision(phase: RecoveryPhase, probe: bool, restart: bool) -> RecoveryDecision {
    RecoveryDecision {
        phase,
        probe,
        restart,
        reload: None,
    }
}

pub fn decide_recovery(input: &RecoveryInput) -> RecoveryDecision {
    let now = input.now;
    if !input.started || input.ended {
        return decision(RecoveryPhase::None, false, false);
    }

    let stalled_since = input
        .stalled_since
        .filter(|since| !input.paused && now - since >= STALL_GRACE_MS);
    let since = earliest([input.lost_since, input.open_since, stalled_since]);
    let due = |every: f64| !input.probing && input.source_checked_at.is_none_or(|at| now - at >= every);
    let source_down =
        (input.source == RecoveryHealth::Down).then(|| input.source_culprit.unwrap_or(RecoveryCulprit::Media));

    let Some(since) = since else {
        // La lecture avance : on ne dit quelque chose que si un serveur est à
        // terre — la source (la lecture vit sur ce qui est chargé), ou
        // Tentacle seul (un flux direct n'en dépend pas, mais le reste de
        // l'app, si).
        let tentacle_down = (input.tentacle == RecoveryHealth::Down).then_some(RecoveryCulprit::Tentacle);
        if let Some(cause) = source_down.or(tentacle_down) {
            let phase = RecoveryPhase::Degraded {
                cause,
                ahead: input.ahead,
                since: input.down_since.unwrap_or(now),
                stream_affected: source_down.is_some(),
            };
            return decision(phase, source_down.is_some() && due(PROBE_EVERY_MS), false);
        }
        // Ce qui est chargé fond sans être remplacé : la source est peut-être
        // tombée. Une sonde le dira avant l'arrêt — sans elle, rien à dire.
        let starving = input
            .starving_since
            .is_some_and(|since| now - since >= STARVING_PROBE_MS);
        return decision(RecoveryPhase::None, starving && due(IDLE_PROBE_EVERY_MS), false);
    };

    // Ce qui manque, une fois le chemin du flux vu répondre : le serveur vu à
    // terre, la source perdue, le réseau MESURÉ trop lent — sinon un arrêt
    // sans coupable connu, qu'on ne met jamais sur le dos du réseau.
    let shortfall = network_shortfall(input.measured_bps, input.needed_bps);
    let cause = match input.down_what {
        Some(culprit) => culprit.into(),
        None if input.lost_since.is_some() => RecoveryCause::Network,
        None if shortfall.is_some() => RecoveryCause::Slow,
        None if input.transcoding => RecoveryCause::Transcode,
        None => RecoveryCause::Stall,
    };
    let network: Option<NetworkShortfall> = shortfall.filter(|_| cause == RecoveryCause::Slow);
    if input.restarting {
        let phase = RecoveryPhase::Recovering { cause, since, network };
        return decision(phase, false, false);
    }

    if let Some(culprit) = source_down {
        let phase = RecoveryPhase::Waiting {
            cause: culprit.into(),
            since,
            network: None,
        };
        return decision(phase, due(PROBE_EVERY_MS), false);
    }

    // Un transcodage qui se fait attendre — ni panne vue, ni source perdue, ni
    // « Réessayer » en attente : le serveur travaille, on attend sans rien
    // bloquer, la sonde comprise.
    let patient = input.transcoding && input.lost_since.is_none() && input.down_what.is_none() && !input.retry_asked;

    // Pas de sonde du chemin depuis l'arrêt : la faire d'abord. Un
    // « Réessayer » garde ce qu'on savait déjà ; sinon, la connexion est en cause.
    let probed_since = input.source_checked_at.is_some_and(|at| at >= since);
    if input.source != RecoveryHealth::Ok || !probed_since {
        let phase = if patient {
            RecoveryPhase::Transcoding { since }
        } else {
            let unprobed = if input.retry_asked {
                cause
            } else {
                RecoveryCause::Network
            };
            RecoveryPhase::Waiting {
                cause: input.down_what.map_or(unprobed, Into::into),
                since,
                network: None,
            }
        };
        return decision(phase, due(0.0), false);
    }

    // Le chemin du flux répond.
    let waiting = RecoveryPhase::Waiting { cause, since, network };
    // « Réessayer » : la relance, quoi qu'il en soit des relances passées.
    if input.retry_asked {
        return decision(waiting, false, true);
    }
    if patient {
        // Deux minutes sans rien — ni image, ni mémoire qui grossit : la main
        // à l'utilisateur. Une progression d'avant l'arrêt ne compte pas.
        let quiet_since = js_max(since, input.last_progress_at.unwrap_or(since));
        if now - quiet_since >= NO_PROGRESS_MS {
            return decision(RecoveryPhase::Stuck { cause, since, network }, false, false);
        }
        let phase = if cause == RecoveryCause::Slow {
            waiting
        } else {
            RecoveryPhase::Transcoding { since }
        };
        let reload = nudge(now, quiet_since, input.last_reload_at).then_some(true);
        return RecoveryDecision {
            reload,
            ..decision(phase, false, false)
        };
    }
    // Le réseau ne porte pas le flux : une relance n'y changerait rien.
    if cause == RecoveryCause::Slow {
        return decision(waiting, false, false);
    }
    if input.vain_restarts >= MAX_VAIN_RESTARTS {
        let phase = RecoveryPhase::Stuck {
            cause,
            since,
            network: None,
        };
        return decision(phase, false, false);
    }
    // Le serveur revient, ou le lecteur a perdu sa source : relancer tout de
    // suite. Un simple arrêt : laisser au remplissage sa chance.
    let ripe = input.down_since.is_some() || input.lost_since.is_some() || now - since >= SLOW_RESTART_AFTER_MS;
    let cooled = input.last_restart_at.is_none_or(|at| now - at >= RESTART_COOLDOWN_MS);
    decision(waiting, false, ripe && cooled)
}
