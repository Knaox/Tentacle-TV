//! UN essai de transfert, tel que l'orchestrateur le lance : le média (ou son
//! seul remux, s'il est déjà reçu), la progression, la préparation du serveur
//! dite à la page, et ce qui suit la fin.
//!
//! Portage de `core/engineWork.ts` et de `runWorker` (`core/worker.ts`,
//! offline-core), mis en évènements : `begin_attempt` remet le média au
//! pilote, les `on_driver_*` reçoivent ses rapports, `finish` écrit la fin.
//! Les à-côtés (photo de fiche, sous-titres) ne sont pas encore portés : le
//! média part D'ABORD, comme dans le TypeScript, et ils viendront derrière.

use super::end::{EndContext, apply_end, begin_finalize, media_awaiting_finalize};
use super::engine::OfflineEngine;
use super::engine_types::{EngineOutput, Provider};
use super::error::EngineResult;
use super::music::keys::is_items_download_path;
use super::paths::safe_join;
use super::provider::server_job;
use super::queue::{get_file, set_bytes_done, set_phase};
use super::retry::requeue_due_retries;
use super::rows::{OfflineFile, OfflineVariant};
use super::transfer::{
    DriverFailure, DriverOutcome, DriverRequest, FailureCode, TransferEnd, TransferFlags, TransferJob, TransferRun,
    TransferStart, start_transfer,
};
use crate::offline::direct::light::LightSession;
use crate::offline::direct::provider::original_job;
use crate::offline::direct::segments::LightPlan;
use crate::offline::rules::retry::{OfflineAttemptEnd, leaves_prepare, server_wait_ms, settle_keeps_prepare};

/// Où en est un essai en vol.
pub(super) enum Stage {
    /// Un fichier remis au pilote, d'un seul tenant.
    Single(Box<TransferRun>),
    /// Allégé en direct : la liste des segments est demandée.
    LightPlanning { session: LightSession, final_path: String },
    /// Allégé en direct : une pièce est chez le pilote. `base` : les octets
    /// des pièces déjà entières ; `check_seam` : c'est la première pièce d'une
    /// REPRISE, son raccord se vérifie à l'arrivée.
    LightPiece {
        plan: Box<LightPlan>,
        final_path: String,
        base: i64,
        check_seam: bool,
        run: Box<TransferRun>,
    },
    /// Le remux natif est en cours.
    Finalizing { target: String, final_size: i64 },
}

/// Un essai en vol.
pub(super) struct Active {
    pub flags: TransferFlags,
    /// Un titre de musique (`source_path`) : il a ses propres places.
    pub music: bool,
    /// Des octets reçus pendant CET essai : la coupure qui suivra repartira
    /// de la première marche des relances.
    pub moved: bool,
    pub last_status: Option<i64>,
    /// Mutable : le pilote peut annoncer le total en cours de route.
    pub expected: Option<i64>,
    pub stage: Stage,
}

/// Comment le pilote natif s'est arrêté, tel que l'hôte le rapporte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostOutcome {
    /// La réponse est allée au bout ; `retry_after` : l'en-tête `Retry-After`.
    Done {
        status: i64,
        retry_after: Option<String>,
    },
    Paused {
        bytes_known: i64,
    },
    Canceled,
    Failed {
        cause: DriverFailure,
        bytes_known: i64,
    },
    /// Le pilote a levé : coupé net par un geste, ou défaut.
    Threw,
}

impl HostOutcome {
    pub(super) fn read(self, now_ms: i64) -> DriverOutcome {
        match self {
            Self::Done { status, retry_after } => DriverOutcome::Done {
                status,
                retry_after_ms: server_wait_ms(status as f64, retry_after.as_deref(), now_ms as f64)
                    .map(|wait| wait as i64),
            },
            Self::Paused { bytes_known } => DriverOutcome::Paused { bytes_known },
            Self::Canceled => DriverOutcome::Canceled,
            Self::Failed { cause, bytes_known } => DriverOutcome::Failed { cause, bytes_known },
            Self::Threw => DriverOutcome::Threw,
        }
    }
}

/// La fin, telle que les règles de relance la lisent.
fn attempt_end(end: TransferEnd) -> OfflineAttemptEnd {
    let (kind, code, retry_after_ms) = match end {
        TransferEnd::Complete { .. } => ("complete", None, None),
        TransferEnd::Paused { .. } => ("paused", None, None),
        TransferEnd::Canceled => ("canceled", None, None),
        TransferEnd::Failed {
            code, retry_after_ms, ..
        } => ("failed", Some(code.as_str()), retry_after_ms),
    };
    OfflineAttemptEnd {
        kind: kind.to_owned(),
        code: code.map(str::to_owned),
        retry_after_ms: retry_after_ms.map(|wait| wait as f64),
    }
}

impl OfflineEngine {
    /// Lance l'essai d'un fichier sorti de la file. Ne refuse jamais sans
    /// écrire une fin : un fichier ne reste pas `downloading` pour toujours.
    pub(super) fn begin_attempt(
        &mut self,
        provider: &Provider,
        file: OfflineFile,
        music: bool,
        now_ms: i64,
    ) -> EngineResult<()> {
        let active = Active {
            flags: TransferFlags::default(),
            music,
            moved: false,
            last_status: None,
            expected: file.expected_size,
            stage: Stage::Finalizing {
                target: String::new(),
                final_size: 0,
            },
        };
        self.active.insert(file.id, active);
        // Média entièrement reçu, seul le remux avait échoué : on le retente,
        // et rien ne repart sur le réseau.
        let received = if self.limits.finalizes_light {
            media_awaiting_finalize(
                &self.db,
                &self.volume,
                file.id,
                file.phase.as_deref(),
                &file.rel_path,
                now_ms,
            )
            .unwrap_or(None)
        } else {
            None
        };
        if let Some(size) = received {
            return self.finalize(&file, size, now_ms);
        }
        let Ok(final_path) = safe_join(&self.volume, &file.rel_path) else {
            return self.after_media(&file, TransferEnd::failed(FailureCode::Io, 0), now_ms);
        };
        match provider {
            Provider::Tentacle { creds, prepare } => {
                let job = server_job(creds, &file, &final_path, prepare.as_ref());
                self.hand_over(&file, job, now_ms)
            }
            // En direct, un titre de musique de la BIBLIOTHÈQUE se tire de Jellyfin
            // (`/Items/<id>/Download`, en-tête du compte) ; ce que seul le
            // serveur sait servir (`/api/…`) n'existe pas.
            Provider::Jellyfin(creds) if file.source_path.as_deref().is_some_and(is_items_download_path) => {
                let job = original_job(creds, &file.item_id, &final_path, file.expected_size);
                self.hand_over(&file, job, now_ms)
            }
            Provider::Jellyfin(_) if file.source_path.is_some() => {
                self.after_media(&file, TransferEnd::failed(FailureCode::Unavailable, 0), now_ms)
            }
            Provider::Jellyfin(creds) if file.variant == OfflineVariant::Original => {
                let job = original_job(creds, &file.item_id, &final_path, file.expected_size);
                self.hand_over(&file, job, now_ms)
            }
            Provider::Jellyfin(creds) => self.begin_direct_light(creds, &file, final_path, now_ms),
        }
    }

    /// Remet un fichier d'un seul tenant au pilote.
    fn hand_over(&mut self, file: &OfflineFile, job: TransferJob, now_ms: i64) -> EngineResult<()> {
        match start_transfer(self.volume.files.as_ref(), job, now_ms) {
            TransferStart::Ended(end) => self.after_media(file, end, now_ms),
            TransferStart::Started(run, request) => {
                if let Some(active) = self.active.get_mut(&file.id) {
                    active.stage = Stage::Single(run);
                }
                self.ask_pilot(file.id, request);
                Ok(())
            }
        }
    }

    /// Une demande au pilote, avec la règle du moment pour les données mobiles.
    pub(super) fn ask_pilot(&mut self, file_id: i64, request: DriverRequest) {
        let request = DriverRequest {
            cellular: self.limits.cellular,
            ..request
        };
        self.out.push(EngineOutput::Transfer { file_id, request });
    }

    pub(super) fn progress(&mut self, file_id: i64, bytes: i64, now_ms: i64) -> EngineResult<()> {
        let expected_size = self.active.get(&file_id).and_then(|active| active.expected);
        set_bytes_done(&self.db, file_id, bytes, now_ms)?;
        self.out.push(EngineOutput::Progress {
            file_id,
            bytes_done: bytes,
            expected_size,
        });
        Ok(())
    }

    /// Demande le remux natif du fichier Allégé.
    pub(super) fn finalize(&mut self, file: &OfflineFile, final_size: i64, now_ms: i64) -> EngineResult<()> {
        let target = begin_finalize(&self.db, &self.volume, file.id, &file.rel_path, final_size, now_ms)?;
        if let Some(active) = self.active.get_mut(&file.id) {
            active.stage = Stage::Finalizing {
                target: target.clone(),
                final_size,
            };
        }
        self.out.push(EngineOutput::Finalize {
            file_id: file.id,
            path: target,
            variant: file.variant,
            rel_path: file.rel_path.clone(),
        });
        Ok(())
    }

    /// Le média est arrivé (ou non) : un Allégé complet passe par le remux.
    pub(super) fn after_media(&mut self, file: &OfflineFile, end: TransferEnd, now_ms: i64) -> EngineResult<()> {
        if let TransferEnd::Complete { final_size } = end
            && file.variant == OfflineVariant::Light
            && self.limits.finalizes_light
        {
            return self.finalize(file, final_size, now_ms);
        }
        self.settle_and_finish(file.id, end, now_ms)
    }

    /// La phase « Préparation… » reste si le serveur a dit qu'il préparait,
    /// et tombe sinon ; puis la fin est écrite et la file relancée.
    pub(super) fn settle_and_finish(&mut self, file_id: i64, end: TransferEnd, now_ms: i64) -> EngineResult<()> {
        let last_status = self.active.get(&file_id).and_then(|active| active.last_status);
        let ended = attempt_end(end);
        if !settle_keeps_prepare(&ended, last_status.map(|status| status as f64)) {
            let phase = get_file(&self.db, file_id)?.and_then(|file| file.phase);
            if leaves_prepare(phase.as_deref()) {
                set_phase(&self.db, file_id, None, now_ms)?;
            }
        }
        let moved = self.active.remove(&file_id).is_some_and(|active| active.moved);
        self.hold.note_end(file_id as f64, &ended);
        let network_retry_at = self
            .network_retries
            .due_at(
                file_id as f64,
                &ended,
                moved,
                self.system_suspended,
                now_ms as f64,
                self.limits.immediate_network_retries as f64,
            )
            .map(|due| due as i64);
        let context = EndContext {
            now_ms,
            system_suspended: self.system_suspended,
            can_transfer: self.limits.can_transfer,
            retry_delays_ms: &self.limits.retry_delays_ms,
            network_retry_at,
        };
        apply_end(&self.db, file_id, end, &context)?;
        // Une relance déjà échue (sans délai) repart dans CE tour : un
        // minuteur, même à zéro, ne sonnerait pas sur un iPhone qui se rendort.
        requeue_due_retries(&self.db, now_ms)?;
        self.out.push(EngineOutput::Changed);
        self.pump(now_ms)
    }
}
