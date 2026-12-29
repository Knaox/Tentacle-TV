//! Les RAPPORTS du pilote natif sur un essai en vol : octets écrits, total
//! annoncé, en-têtes de la réponse, fin du transfert — et le verdict de la
//! finalisation. Suite de `attempt.rs`.

use super::attempt::{HostOutcome, Stage};
use super::end::FinalizeVerdict;
use super::engine::OfflineEngine;
use super::engine_types::EngineOutput;
use super::error::EngineResult;
use super::light_index;
use super::queue::{get_file, set_expected_size, set_phase};
use crate::offline::rules::retry::prepare_response_leaves;

impl OfflineEngine {
    /// Le pilote a écrit : `bytes` est le total cumulé du fichier qu'il tire.
    pub fn on_driver_bytes(&mut self, file_id: i64, bytes: i64, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        let persisted = self
            .active
            .get_mut(&file_id)
            .and_then(|active| match &mut active.stage {
                Stage::Single(run) => run.on_bytes(bytes, now_ms),
                Stage::LightPiece { run, base, .. } => run.on_bytes(bytes, now_ms).map(|piece| *base + piece),
                Stage::LightPlanning { .. } | Stage::Finalizing { .. } => None,
            });
        if let Some(total) = persisted {
            if let Some(active) = self.active.get_mut(&file_id) {
                active.moved = true;
            }
            self.progress(file_id, total, now_ms)?;
        }
        Ok(self.drain())
    }

    /// Le pilote annonce le total attendu. Ne sert qu'à l'affichage.
    pub fn on_driver_total(&mut self, file_id: i64, total_bytes: i64, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        let announced = self
            .active
            .get_mut(&file_id)
            .and_then(|active| match &mut active.stage {
                Stage::Single(run) => run.on_total(total_bytes),
                _ => None,
            });
        if let Some(total) = announced {
            if let Some(active) = self.active.get_mut(&file_id) {
                active.expected = Some(total);
            }
            set_expected_size(&self.db, file_id, total, now_ms)?;
        }
        Ok(self.drain())
    }

    /// Les en-têtes de la réponse (un pilote natif peut ne jamais les dire).
    pub fn on_driver_headers(
        &mut self,
        file_id: i64,
        status: i64,
        play_session: Option<&str>,
        device_id: Option<&str>,
        now_ms: i64,
    ) -> EngineResult<Vec<EngineOutput>> {
        let Some(active) = self.active.get_mut(&file_id) else {
            return Ok(Vec::new());
        };
        active.last_status = Some(status);
        if let Stage::Single(run) = &mut active.stage {
            run.on_headers(play_session, device_id);
        }
        // Le transfert commence : la page quitte « Préparation… ».
        let phase = get_file(&self.db, file_id)?.and_then(|file| file.phase);
        if prepare_response_leaves(phase.as_deref(), status as f64) {
            set_phase(&self.db, file_id, None, now_ms)?;
            self.out.push(EngineOutput::Changed);
        }
        Ok(self.drain())
    }

    /// Le pilote s'est arrêté.
    pub fn on_driver_outcome(
        &mut self,
        file_id: i64,
        outcome: HostOutcome,
        now_ms: i64,
    ) -> EngineResult<Vec<EngineOutput>> {
        let (Some(file), Some(active)) = (get_file(&self.db, file_id)?, self.active.get_mut(&file_id)) else {
            return Ok(Vec::new());
        };
        let flags = active.flags;
        let outcome = outcome.read(now_ms);
        // L'étape est reprise ; elle sera reposée si l'essai continue.
        let finished = Stage::Finalizing {
            target: String::new(),
            final_size: 0,
        };
        match std::mem::replace(&mut active.stage, finished) {
            Stage::Single(run) => {
                let conclusion = run.conclude(self.volume.files.as_ref(), outcome, flags);
                self.out.extend(conclusion.calls.into_iter().map(EngineOutput::Call));
                if conclusion.unexpected {
                    self.out.push(EngineOutput::Unexpected("transfer.download"));
                }
                self.after_media(&file, conclusion.end, now_ms)?;
            }
            Stage::LightPiece {
                plan,
                final_path,
                check_seam,
                run,
                ..
            } => {
                let piece = super::attempt_light::PieceEnd {
                    plan: *plan,
                    final_path,
                    check_seam,
                    run: *run,
                    outcome,
                    flags,
                };
                self.on_piece_outcome(&file, piece, now_ms)?;
            }
            stage @ (Stage::LightPlanning { .. } | Stage::Finalizing { .. }) => active.stage = stage,
        }
        Ok(self.drain())
    }

    /// La plateforme a refait l'index du fichier Allégé, à côté de lui (`remuxed`), ou elle n'a pas pu.
    pub fn on_finalized(
        &mut self,
        file_id: i64,
        verdict: FinalizeVerdict,
        now_ms: i64,
    ) -> EngineResult<Vec<EngineOutput>> {
        let stage = self.active.get(&file_id).map(|active| &active.stage);
        let Some(Stage::Finalizing { target, final_size }) = stage else {
            return Ok(Vec::new());
        };
        let (target, final_size) = (target.clone(), *final_size);
        let files = self.volume.files.as_ref();
        let verdict = match verdict {
            FinalizeVerdict::Ok => light_index::adopt_remuxed(files, &target),
            refused => {
                let _ = files.remove(&light_index::remuxed_path(&target));
                refused
            }
        };
        self.conclude(file_id, &target, final_size, verdict, now_ms)?;
        Ok(self.drain())
    }
}
