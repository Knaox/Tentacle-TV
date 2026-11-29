//! La LISTE des segments d'un allégé pris en direct : ce que Jellyfin a
//! répondu à sa demande, et ce que l'essai en fait. Suite de `attempt_light.rs`.

use super::attempt::Stage;
use super::engine::OfflineEngine;
use super::engine_types::EngineOutput;
use super::error::EngineResult;
use super::transfer::{FailureCode, TransferEnd};
use crate::offline::direct::hls::{HlsError, parse_media_playlist};
use crate::offline::direct::light::{light_request, resumes_at_segment};
use crate::offline::direct::segments::{LightPlan, save_plan};

/// Ce que la demande de la liste a rendu, tel que l'hôte le rapporte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaylistAnswer {
    /// Le corps de la réponse (statut 2xx).
    Body(String),
    /// Un statut d'erreur.
    Status(i64),
    /// Pas de réponse (réseau).
    Unreachable,
}

impl OfflineEngine {
    /// La liste des segments est arrivée (ou non).
    pub fn on_playlist(
        &mut self,
        file_id: i64,
        url: &str,
        answer: PlaylistAnswer,
        now_ms: i64,
    ) -> EngineResult<Vec<EngineOutput>> {
        let Some(file) = super::queue::get_file(&self.db, file_id)? else {
            return Ok(Vec::new());
        };
        let Some(active) = self.active.get(&file_id) else {
            return Ok(Vec::new());
        };
        let Stage::LightPlanning { session, final_path } = &active.stage else {
            return Ok(Vec::new());
        };
        let (session, final_path, flags) = (session.clone(), final_path.clone(), active.flags);
        // Un geste pendant la demande : il l'emporte sur la réponse.
        if flags.cancel {
            self.after_media(&file, TransferEnd::Canceled, now_ms)?;
            return Ok(self.drain());
        }
        if flags.pause {
            self.after_media(&file, TransferEnd::Paused { bytes_done: 0 }, now_ms)?;
            return Ok(self.drain());
        }
        let failure = |code| TransferEnd::failed(code, 0);
        let end = match answer {
            PlaylistAnswer::Unreachable => Some(failure(FailureCode::Network)),
            // 403 : le compte n'y a pas droit ; 404 : le titre n'est plus là.
            PlaylistAnswer::Status(403 | 404) => Some(failure(FailureCode::Unavailable)),
            PlaylistAnswer::Status(_) => Some(failure(FailureCode::Network)),
            PlaylistAnswer::Body(body) => match parse_media_playlist(&body) {
                // Autre chose qu'une liste (portail captif, mandataire) : une coupure.
                Err(HlsError::NotAPlaylist) => Some(failure(FailureCode::Network)),
                Err(HlsError::MasterPlaylist | HlsError::Incomplete) => Some(failure(FailureCode::Unexpected)),
                Ok(playlist) => {
                    let resumes = light_request(&file.item_id, file.preset.as_deref(), None, None, None)
                        .is_some_and(|request| resumes_at_segment(&request));
                    let plan = LightPlan::new(url, playlist, resumes, &session.play_session_id, &session.device_id);
                    if save_plan(self.volume.files.as_ref(), &final_path, &plan).is_err() {
                        Some(failure(FailureCode::Io))
                    } else {
                        self.next_piece(&file, plan, final_path, false, now_ms)?;
                        None
                    }
                }
            },
        };
        if let Some(end) = end {
            self.after_media(&file, end, now_ms)?;
        }
        Ok(self.drain())
    }
}
