//! L'essai d'un ALLÉGÉ pris en direct de Jellyfin : la liste des segments,
//! puis chaque pièce par le pilote natif, puis l'assemblage — reprise au
//! premier segment qui manque (`direct/segments.rs`).
//!
//! Le transcodage de Jellyfin ne s'arrête jamais entre deux pièces. Il
//! s'arrête à la fin, à une pause, à une annulation — pas à une coupure
//! réseau : tant que le MÊME transcodage vit, la relance reprend au segment
//! suivant, à l'heure. Relancé, il ne se raccorde pas (mesuré : `fmp4.rs`) ;
//! le premier segment d'une reprise est donc vérifié, et s'il n'est pas à
//! l'heure tout repart de zéro.

use super::attempt::Stage;
use super::engine::OfflineEngine;
use super::engine_types::{EngineOutput, Provider};
use super::error::EngineResult;
use super::rows::OfflineFile;
use super::transfer::{
    DriverOutcome, FailureCode, TransferEnd, TransferFlags, TransferRun, TransferStart, start_transfer,
};
use crate::offline::direct::light::{LightSession, light_request};
use crate::offline::direct::provider::{DirectCreds, piece_job, playlist_url};
use crate::offline::direct::segments::{
    LightPlan, LightStep, Piece, assemble, bytes_received, discard_work, next_step, piece_path, resume_plan,
    starts_on_time,
};

/// Une pièce dont le pilote vient de finir.
pub(super) struct PieceEnd {
    pub plan: LightPlan,
    pub final_path: String,
    pub check_seam: bool,
    pub run: TransferRun,
    pub outcome: DriverOutcome,
    pub flags: TransferFlags,
}

impl OfflineEngine {
    fn direct_creds(&self) -> Option<DirectCreds> {
        match &self.provider {
            Some(Provider::Jellyfin(creds)) => Some(creds.clone()),
            _ => None,
        }
    }

    /// Une session de transcodage neuve : son identifiant vient de l'ALÉA
    /// donné par l'appelant (`set_session_ids`). Sans lui (le moteur seul,
    /// sur son banc), l'heure, le fichier et un compteur suffisent à ne
    /// jamais croiser une autre.
    fn new_session(&mut self, file_id: i64, now_ms: i64) -> LightSession {
        self.sessions = self.sessions.wrapping_add(1);
        // Il part dans une adresse : rien d'autre que des lettres et des chiffres.
        let drawn = self.session_ids.as_mut().map(|draw| draw());
        let drawn = drawn.filter(|id| id.len() >= 8 && id.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        let play_session_id = drawn.unwrap_or_else(|| {
            let low = u32::try_from(now_ms & 0xFFFF_FFFF).unwrap_or(0);
            let head = self.sessions.wrapping_mul(0x9E37_79B1) ^ low.rotate_left(16);
            let file = u32::try_from(file_id & 0xFFFF_FFFF).unwrap_or(0);
            format!("{head:08x}{file:08x}{now_ms:016x}")
        });
        LightSession {
            device_id: format!("tentacle-dl-{}", &play_session_id[..8]),
            play_session_id,
        }
    }

    /// Lance (ou reprend) l'allégé d'un fichier.
    pub(super) fn begin_direct_light(
        &mut self,
        creds: &DirectCreds,
        file: &OfflineFile,
        final_path: String,
        now_ms: i64,
    ) -> EngineResult<()> {
        let request = light_request(
            &file.item_id,
            file.preset.as_deref(),
            Some(&file.media_source_id),
            file.audio_stream_index,
            file.burn_subtitle_index,
        );
        let Some(request) = request else {
            return self.after_media(file, TransferEnd::failed(FailureCode::Unavailable, 0), now_ms);
        };
        // Un plan laissé par un essai précédent se reprend au segment — sauf
        // le remux, qui repart de zéro.
        if let Some(plan) = resume_plan(self.volume.files.as_ref(), &final_path) {
            return self.next_piece(file, plan, final_path, true, now_ms);
        }
        let session = self.new_session(file.id, now_ms);
        let url = playlist_url(creds, &request, &session);
        if let Some(active) = self.active.get_mut(&file.id) {
            active.stage = Stage::LightPlanning { session, final_path };
        }
        self.out.push(EngineOutput::Playlist {
            file_id: file.id,
            url,
            headers: creds.headers(),
        });
        Ok(())
    }

    /// Remet au pilote la première pièce qui manque — ou assemble. `resumed` :
    /// l'essai reprend des pièces d'avant ; le raccord du premier segment
    /// repris sera vérifié.
    pub(super) fn next_piece(
        &mut self,
        file: &OfflineFile,
        plan: LightPlan,
        final_path: String,
        resumed: bool,
        now_ms: i64,
    ) -> EngineResult<()> {
        let files = self.volume.files.clone();
        let Some(creds) = self.direct_creds() else {
            return self.leave_light(
                file,
                &plan,
                &final_path,
                TransferEnd::failed(FailureCode::Network, 0),
                now_ms,
            );
        };
        let piece = match next_step(files.as_ref(), &final_path, Some(&plan)) {
            LightStep::Fetch(piece) => piece,
            LightStep::Plan | LightStep::Assemble => {
                let end = match assemble(files.as_ref(), &final_path, &plan) {
                    Ok(final_size) => TransferEnd::Complete { final_size },
                    Err(_) => TransferEnd::failed(FailureCode::Io, bytes_received(files.as_ref(), &final_path)),
                };
                return self.leave_light(file, &plan, &final_path, end, now_ms);
            }
        };
        let Some(url) = plan.url(piece) else {
            return self.leave_light(
                file,
                &plan,
                &final_path,
                TransferEnd::failed(FailureCode::Unexpected, 0),
                now_ms,
            );
        };
        let job = piece_job(&creds, &url, &piece_path(files.as_ref(), &final_path, piece));
        match start_transfer(files.as_ref(), job, now_ms) {
            TransferStart::Ended(end) => self.leave_light(file, &plan, &final_path, end, now_ms),
            TransferStart::Started(run, request) => {
                let base = bytes_received(files.as_ref(), &final_path);
                // Rien à raccorder avant le premier segment.
                let check_seam = resumed && matches!(piece, Piece::Segment(index) if index > 0);
                if let Some(active) = self.active.get_mut(&file.id) {
                    active.stage = Stage::LightPiece {
                        plan: Box::new(plan),
                        final_path,
                        base,
                        check_seam,
                        run,
                    };
                }
                self.out.push(EngineOutput::Transfer {
                    file_id: file.id,
                    request,
                });
                Ok(())
            }
        }
    }

    /// Le pilote a fini une pièce : la suivante, ou la fin du fichier.
    pub(super) fn on_piece_outcome(&mut self, file: &OfflineFile, piece: PieceEnd, now_ms: i64) -> EngineResult<()> {
        let PieceEnd {
            plan,
            final_path,
            check_seam,
            run,
            outcome,
            flags,
        } = piece;
        let files = self.volume.files.clone();
        let fetched = run.piece_index();
        let conclusion = run.conclude(files.as_ref(), outcome, flags);
        if conclusion.unexpected {
            self.out.push(EngineOutput::Unexpected("transfer.download"));
        }
        let received = bytes_received(files.as_ref(), &final_path);
        match conclusion.end {
            // Un geste arrivé pendant la pièce l'emporte : on ne lance pas la suivante.
            TransferEnd::Complete { .. } if flags.cancel => {
                self.leave_light(file, &plan, &final_path, TransferEnd::Canceled, now_ms)
            }
            TransferEnd::Complete { .. } if flags.pause => self.leave_light(
                file,
                &plan,
                &final_path,
                TransferEnd::Paused { bytes_done: received },
                now_ms,
            ),
            // Le premier segment d'une reprise ne se raccorde pas : le
            // transcodage a été relancé, et le fichier porterait des images
            // en double. Tout repart de zéro, avec une liste neuve.
            TransferEnd::Complete { .. }
                if check_seam
                    && !fetched.is_some_and(|index| starts_on_time(files.as_ref(), &final_path, &plan, index)) =>
            {
                self.stop_transcode(&plan);
                discard_work(files.as_ref(), &final_path);
                self.progress(file.id, 0, now_ms)?;
                match self.direct_creds() {
                    Some(creds) => self.begin_direct_light(&creds, file, final_path, now_ms),
                    None => self.after_media(file, TransferEnd::failed(FailureCode::Network, 0), now_ms),
                }
            }
            TransferEnd::Complete { .. } => {
                // La pièce est entière : la progression du FICHIER avance d'autant.
                if let Some(active) = self.active.get_mut(&file.id) {
                    active.moved = true;
                }
                self.progress(file.id, received, now_ms)?;
                self.next_piece(file, plan, final_path, false, now_ms)
            }
            // Ce qui compte pour le fichier : ses pièces entières, pas le
            // début de celle qui a été coupée.
            TransferEnd::Paused { .. } => self.leave_light(
                file,
                &plan,
                &final_path,
                TransferEnd::Paused { bytes_done: received },
                now_ms,
            ),
            TransferEnd::Failed {
                code, retry_after_ms, ..
            } => {
                let end = TransferEnd::Failed {
                    code,
                    bytes_done: received,
                    retry_after_ms,
                };
                self.leave_light(file, &plan, &final_path, end, now_ms)
            }
            TransferEnd::Canceled => self.leave_light(file, &plan, &final_path, TransferEnd::Canceled, now_ms),
        }
    }

    fn stop_transcode(&mut self, plan: &LightPlan) {
        if let Some(creds) = self.direct_creds() {
            let session = LightSession {
                play_session_id: plan.play_session_id.clone(),
                device_id: plan.device_id.clone(),
            };
            self.out.push(EngineOutput::Call(creds.stop_call(&session)));
        }
    }

    /// La sortie du fichier. Le transcodage est arrêté — sauf à une COUPURE
    /// réseau (voir l'en-tête). Une annulation emporte les pièces ; une pause
    /// ou une coupure les garde pour la reprise.
    fn leave_light(
        &mut self,
        file: &OfflineFile,
        plan: &LightPlan,
        final_path: &str,
        end: TransferEnd,
        now_ms: i64,
    ) -> EngineResult<()> {
        let network_cut = matches!(
            end,
            TransferEnd::Failed {
                code: FailureCode::Network,
                ..
            }
        );
        if !network_cut {
            self.stop_transcode(plan);
        }
        if end == TransferEnd::Canceled {
            discard_work(self.volume.files.as_ref(), final_path);
        }
        self.after_media(file, end, now_ms)
    }
}
