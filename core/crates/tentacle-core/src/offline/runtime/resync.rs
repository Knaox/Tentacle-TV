//! La RESYNCHRONISATION de l'état de visionnage, dans les deux sens, menée
//! par le cœur — le `syncPlaybackState` du mobile (`offline/resync.ts`), sur
//! le réseau du socle (`context.jellyfin()` : les deux modes).
//!
//! 1. La file locale est élaguée (rapports synchronisés de plus de sept
//!    jours, doublons).
//! 2. UNE lecture groupée de l'état serveur des titres concernés, par
//!    paquets de cinquante : les rapports en attente seuls (`pending`), ou
//!    tous les titres de l'appareil (`all`, au plus une fois par minute).
//! 3. Chaque rapport en attente est poussé, un à la fois, sauf si le serveur
//!    a vu le titre APRÈS lui ; un titre perdu pour le serveur est passé, une
//!    panne arrête le reste, qui attend en file. Un rapport au nom d'une
//!    saison ou d'une série (« Saison vue » hors ligne) rejoue le geste
//!    d'en ligne, épisode par épisode si le serveur en a vu après lui
//!    (`resync_folder`).
//! 4. L'état serveur plus récent que le local est appliqué (`reconcile`) —
//!    jamais pour un titre que le serveur vient de prendre : sa lecture
//!    d'avant l'envoi est périmée.
//!
//! Un seul vol à la fois. L'état du domaine n'est jamais emprunté pendant
//! qu'on attend le réseau : chaque accès à la base est un emprunt court.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::local::{announce_playback_changed, stored, viewer, with_base};
use super::purge;
use super::resync_folder;
use super::resync_net::{fetch_user_data, push};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::engine::local_playback::{mark_item_synced, pending_reports};
use crate::offline::engine::reconcile::{
    OfflineServerUserData, apply_server_user_data, complete_item_ids, prune_report_queue,
};
use crate::offline::engine::report_queue::with_covered_episodes;
use crate::offline::rules::sync::{OfflineDrainOutcome, OfflineReportFacts, OfflineServerLastPlayed, server_is_newer};
use crate::offline::state::OfflineState;

/// Les rapports synchronisés quittent la file après sept jours.
const PRUNE_AFTER_MS: i64 = 7 * 24 * 3_600_000;
/// Un tour complet par minute au plus (sauf `force`).
const FULL_MIN_INTERVAL_MS: i64 = 60_000;
/// Le pas de l'attente d'une resynchronisation déjà en vol.
const IN_FLIGHT_POLL_MS: u64 = 50;

/// Quels titres : ceux dont un rapport attend, ou tous ceux de l'appareil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineSyncScope {
    Pending,
    All,
}

/// Ce qu'un tour a fait — le `SyncResult` d'aujourd'hui.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineSyncResult {
    /// Rapports que le serveur a pris.
    pub pushed: i64,
    /// Titres dont l'état local a suivi le serveur.
    pub pulled: i64,
}

/// Rend la main du vol à la fin du tour, même abandonné en route.
struct Flight(CoreContext);

impl Drop for Flight {
    fn drop(&mut self) {
        self.0
            .with_state(|state: &mut OfflineState| state.local.syncing = false);
    }
}

/// Un tour de resynchronisation pour le compte de l'appareil. Pendant un
/// profil : rien (ce qui synchronise la session attend celle du compte).
/// `force` : un retour en ligne fait toujours le tour complet.
pub async fn sync(context: &CoreContext, scope: OfflineSyncScope, force: bool) -> Result<OfflineSyncResult, Refusal> {
    let Some(user_id) = viewer(context)? else {
        return Ok(OfflineSyncResult::default());
    };
    // Hors ligne : rien à pousser ni à tirer (le « Jellyfin local » rendrait l'état de l'appareil
    // comme s'il venait du serveur) — le tour attend le retour du réseau.
    if crate::connectivity::offline_now(context) {
        return Ok(OfflineSyncResult::default());
    }
    // Déjà en vol : on attend sa fin, et on rend ce qu'il a fait.
    if context.read_state(|state: &OfflineState| state.local.syncing) {
        while context.read_state(|state: &OfflineState| state.local.syncing) {
            context.timers.wait(IN_FLIGHT_POLL_MS).await;
        }
        return Ok(context.read_state(|state: &OfflineState| state.local.last_sync));
    }
    let now_ms = context.now_ms();
    let scope = context.with_state(|state: &mut OfflineState| {
        let local = &mut state.local;
        local.syncing = true;
        let recent = local
            .last_full_sync_at
            .is_some_and(|at| now_ms - at < FULL_MIN_INTERVAL_MS);
        let effective = if scope == OfflineSyncScope::All && !force && recent {
            OfflineSyncScope::Pending
        } else {
            scope
        };
        if effective == OfflineSyncScope::All {
            local.last_full_sync_at = Some(now_ms);
        }
        effective
    });
    let flight = Flight(context.clone());
    let result = run(context, &user_id, scope, now_ms).await;
    // Un tour qui échoue n'a rien fait de plus que ce qu'il a déjà écrit.
    let done = result.as_ref().copied().unwrap_or_default();
    context.with_state(|state: &mut OfflineState| state.local.last_sync = done);
    drop(flight);
    result
}

/// Les titres à demander : ceux de l'appareil d'abord (tour complet), puis
/// ceux des rapports — chacun une fois, dans cet ordre.
fn wanted_ids(complete: Vec<String>, pending: &[String]) -> Vec<String> {
    let mut ids = complete;
    for id in pending {
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    ids
}

async fn run(
    context: &CoreContext,
    user_id: &str,
    scope: OfflineSyncScope,
    now_ms: i64,
) -> Result<OfflineSyncResult, Refusal> {
    let (pending, ids) = with_base(context, |opened| {
        let db = opened.engine.db();
        // Base indisponible : la file s'élaguera au prochain tour.
        let _ = prune_report_queue(db, user_id, now_ms - PRUNE_AFTER_MS);
        let pending = stored(pending_reports(db, user_id))?;
        let pending_ids: Vec<String> = pending.iter().map(|report| report.item_id.clone()).collect();
        let complete = match scope {
            OfflineSyncScope::All => stored(complete_item_ids(db, user_id))?,
            OfflineSyncScope::Pending => Vec::new(),
        };
        Ok((pending, wanted_ids(complete, &pending_ids)))
    })?;
    if ids.is_empty() {
        return Ok(OfflineSyncResult::default());
    }
    let jellyfin = context.jellyfin()?;
    // Lecture groupée en échec : on pousse sans tirer, le tour suivant tirera.
    let fetched = fetch_user_data(&jellyfin, user_id, &ids).await;
    let server = fetched.as_ref().map(|fetched| &fetched.entries);

    let mut pushed = 0;
    let mut remaining: HashSet<String> = HashSet::new();
    // Les titres dont le serveur vient de prendre l'état : sa lecture d'AVANT l'envoi est périmée
    // pour eux (elle dé-marquait un titre fini hors ligne que le serveur n'avait jamais vu).
    let mut settled: HashSet<String> = HashSet::new();
    // Les épisodes d'un dossier que le serveur a vus APRÈS le geste : leur état s'applique.
    let mut newer_children: Vec<OfflineServerUserData> = Vec::new();
    for (index, report) in pending.iter().enumerate() {
        let facts = OfflineReportFacts::from(report);
        let folder = fetched
            .as_ref()
            .is_some_and(|fetched| fetched.folders.contains(&report.item_id));
        let seen = server
            .and_then(|server| server.iter().find(|entry| entry.item_id == report.item_id))
            .map(OfflineServerLastPlayed::from);
        let outcome = if folder {
            // « Saison vue » hors ligne : le geste d'en ligne, sauf les épisodes vus ailleurs après.
            let replay = resync_folder::replay(&jellyfin, user_id, &facts).await;
            settled.extend(replay.pushed);
            newer_children.extend(replay.newer);
            replay.outcome
        } else if server.is_some() && server_is_newer(&facts, seen.as_ref()) {
            // Dernier écrivain gagne : le serveur a vu ce titre après ce rapport.
            OfflineDrainOutcome::Skipped
        } else {
            push(&jellyfin, user_id, &facts).await
        };
        if outcome == OfflineDrainOutcome::Stop {
            remaining.extend(pending[index..].iter().map(|rest| rest.item_id.clone()));
            break;
        }
        // Marqué seulement quand le serveur l'a pris — ou n'en veut plus.
        with_base(context, |opened| {
            stored(mark_item_synced(
                opened.engine.db(),
                user_id,
                &report.item_id,
                report.id,
            ))
        })?;
        if outcome == OfflineDrainOutcome::Synced {
            settled.insert(report.item_id.clone());
            pushed += 1;
        }
    }

    let mut pulled = 0;
    let mut server: Vec<OfflineServerUserData> = fetched
        .map(|fetched| fetched.entries)
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| !settled.contains(&entry.item_id))
        .collect();
    for child in newer_children {
        server.retain(|entry| entry.item_id != child.item_id);
        server.push(child);
    }
    if !server.is_empty() {
        let changed = with_base(context, |opened| {
            let db = opened.engine.db();
            // Un dossier resté en file protège aussi ses épisodes gardés.
            let remaining = stored(with_covered_episodes(db, &remaining))?;
            stored(apply_server_user_data(db, user_id, &server, now_ms, &remaining))
        })?;
        pulled = i64::try_from(changed.len()).unwrap_or(i64::MAX);
    }
    if pushed > 0 || pulled > 0 {
        announce_playback_changed(context);
        // Un titre passé « vu » chez le serveur a pu armer une échéance (ou la lever).
        purge::arm(context);
    }
    Ok(OfflineSyncResult { pushed, pulled })
}

/// L'état du SERVEUR pour UN titre, tiré juste avant de lire sa copie gardée : une reprise
/// posée ailleurs depuis (un autre appareil, le web) n'est pas perdue. Le serveur plus récent
/// l'emporte, comme au tour complet ; un rapport local pas encore parti n'est pas écrasé. Rend
/// vrai si l'état local a changé ; une panne ne change rien. Jamais pendant un tour en vol.
pub async fn pull_one(context: &CoreContext, item_id: &str) -> Result<bool, Refusal> {
    let Some(user_id) = viewer(context)? else {
        return Ok(false);
    };
    if context.read_state(|state: &OfflineState| state.local.syncing) || crate::connectivity::offline_now(context) {
        return Ok(false);
    }
    let ids = vec![item_id.to_owned()];
    let jellyfin = context.jellyfin()?;
    let Some(server) = fetch_user_data(&jellyfin, &user_id, &ids)
        .await
        .map(|fetched| fetched.entries)
        .filter(|server| !server.is_empty())
    else {
        return Ok(false);
    };
    let now_ms = context.now_ms();
    let changed = with_base(context, |opened| {
        let db = opened.engine.db();
        let pending: HashSet<String> = stored(pending_reports(db, &user_id))?
            .into_iter()
            .map(|report| report.item_id)
            .collect();
        // Un « Saison vue » en file couvre aussi les épisodes gardés de la saison.
        let pending = stored(with_covered_episodes(db, &pending))?;
        stored(apply_server_user_data(db, &user_id, &server, now_ms, &pending))
    })?;
    if changed.is_empty() {
        return Ok(false);
    }
    announce_playback_changed(context);
    purge::arm(context);
    Ok(true)
}
