//! Un transfert EN VOL : ce que le pilote en dit, et comment il se conclut.
//!
//! Suite de `transfer.rs` (portage de `run`, `core/transfer.ts`). Le pilote
//! natif rapporte ; la politique étrangle la progression, retient la session
//! de transcodage, puis constate le disque à la fin — un pilote natif a pu
//! écrire le corps d'une erreur, ou n'avoir rien écrit du tout (iOS).

use super::files::FileStore;
use super::rows::OfflineVariant;
use super::transfer::{
    Conclusion, DriverFailure, DriverOutcome, FailureCode, HostCall, PERSIST_EVERY_BYTES, PERSIST_EVERY_MS,
    TranscodeSession, TransferEnd, TransferFlags, TransferRun, discard,
};

impl TransferRun {
    /// Le pilote a écrit : `bytes` est le total cumulé sur le disque. Rend ce
    /// total quand la progression doit être PERSISTÉE (étranglée ici).
    pub fn on_bytes(&mut self, bytes: i64, now_ms: i64) -> Option<i64> {
        self.total = bytes;
        let due = self.total - self.last_persist_bytes >= PERSIST_EVERY_BYTES
            || now_ms - self.last_persist_at >= PERSIST_EVERY_MS;
        if !due {
            return None;
        }
        self.last_persist_bytes = self.total;
        self.last_persist_at = now_ms;
        Some(self.total)
    }

    /// Le pilote annonce le total attendu. Une seule remontée par valeur : le
    /// pilote mobile l'annonce à CHAQUE bloc reçu.
    pub fn on_total(&mut self, total_bytes: i64) -> Option<i64> {
        if total_bytes <= 0 || total_bytes == self.last_total {
            return None;
        }
        self.last_total = total_bytes;
        Some(total_bytes)
    }

    /// Les en-têtes de la réponse : la session de transcodage que le serveur
    /// a choisie remplace celle du client — il faut pouvoir l'arrêter à
    /// toute sortie.
    pub fn on_headers(&mut self, play_session: Option<&str>, device_id: Option<&str>) {
        if let (Some(play), Some(device)) = (play_session, device_id) {
            self.session = Some(TranscodeSession {
                play_session_id: play.to_owned(),
                device_id: device.to_owned(),
            });
        }
    }

    pub fn part_path(&self) -> &str {
        &self.part
    }

    /// Le rang du segment que ce transfert tire, d'après le nom de son
    /// fichier (`000123.m4s`) ; `None` pour toute autre pièce.
    pub fn piece_index(&self) -> Option<usize> {
        let name = self.job.final_path.rsplit('/').next()?;
        name.strip_suffix(".m4s")?.parse().ok()
    }

    fn stop_call(&self) -> Option<HostCall> {
        self.session.as_ref().map(|session| self.job.stop.call(session))
    }

    fn release_call(&self) -> Option<HostCall> {
        self.job.release.clone().filter(|call| !call.url.is_empty())
    }

    fn part_size_or(&self, files: &dyn FileStore, known: i64) -> i64 {
        files.size(&self.part).unwrap_or(known)
    }

    /// La fin du transfert. Ne refuse jamais : toute sortie est un
    /// `TransferEnd`, parce que l'appelant doit pouvoir écrire un statut en
    /// base dans tous les cas.
    pub fn conclude(self, files: &dyn FileStore, outcome: DriverOutcome, flags: TransferFlags) -> Conclusion {
        let stop: Vec<HostCall> = self.stop_call().into_iter().collect();
        let stop_and_release: Vec<HostCall> = self.stop_call().into_iter().chain(self.release_call()).collect();
        let conclusion = |end: TransferEnd, calls: Vec<HostCall>| Conclusion {
            end,
            calls,
            unexpected: false,
        };
        let (status, retry_after_ms) = match outcome {
            // Un pilote coupé net LÈVE : l'exception ne dit rien d'autre que
            // « on vient de m'interrompre ». La prendre pour une panne armait
            // une relance de ce que l'utilisateur venait d'arrêter : on lit
            // donc les bascules d'abord.
            DriverOutcome::Threw if flags.cancel => {
                discard(files, &self.part);
                return conclusion(TransferEnd::Canceled, stop_and_release);
            }
            DriverOutcome::Threw if flags.pause => {
                let bytes_done = self.part_size_or(files, self.total);
                return conclusion(TransferEnd::Paused { bytes_done }, stop);
            }
            DriverOutcome::Threw => {
                // « Imprévu » plutôt que « écriture disque » : confondre les
                // deux rendait indéchiffrable la seule trace qui restait.
                let bytes_done = self.part_size_or(files, self.total);
                return Conclusion {
                    end: TransferEnd::failed(FailureCode::Unexpected, bytes_done),
                    calls: stop,
                    unexpected: true,
                };
            }
            DriverOutcome::Canceled => {
                discard(files, &self.part);
                return conclusion(TransferEnd::Canceled, stop_and_release);
            }
            DriverOutcome::Paused { bytes_known } => {
                // iOS ne pose le `.part` qu'à la fin : le compte du pilote fait foi.
                let bytes_done = self.part_size_or(files, bytes_known);
                return conclusion(TransferEnd::Paused { bytes_done }, stop);
            }
            DriverOutcome::Failed {
                cause: DriverFailure::RangeIgnored,
                ..
            } => {
                // Le pilote n'a pas pu tronquer : on repart de zéro, en pause
                // SYSTÈME, donc reprise automatique.
                discard(files, &self.part);
                return conclusion(TransferEnd::failed(FailureCode::Network, 0), stop);
            }
            DriverOutcome::Failed { cause, bytes_known } => {
                let code = match cause {
                    DriverFailure::DiskFull => FailureCode::DiskFull,
                    DriverFailure::Io => FailureCode::Io,
                    DriverFailure::Network | DriverFailure::RangeIgnored => FailureCode::Network,
                };
                let bytes_done = self.part_size_or(files, bytes_known);
                return conclusion(TransferEnd::failed(code, bytes_done), stop);
            }
            DriverOutcome::Done { status, retry_after_ms } => (status, retry_after_ms),
        };

        if status >= 400 {
            // 401/403 : le jeton a expiré pendant le transfert (longue session
            // écran verrouillé) — une pause système repart d'elle-même. 404 :
            // le média n'existe plus.
            let gone = status == 404 || (status == 403 && self.job.forbidden_is_unavailable);
            let code = if gone {
                FailureCode::Unavailable
            } else {
                FailureCode::Network
            };
            // Un pilote natif peut avoir écrit le corps de l'erreur dans le
            // `.part` : ce qui dépasse la reprise n'est pas du média.
            let bytes_done = if files.size(&self.part).unwrap_or(0) == self.resume_from {
                self.resume_from
            } else {
                discard(files, &self.part);
                0
            };
            let end = TransferEnd::Failed {
                code,
                bytes_done,
                retry_after_ms,
            };
            return conclusion(end, stop);
        }

        let written = files.size(&self.part).unwrap_or(0);
        // Intégrité : l'Original doit faire EXACTEMENT la taille annoncée.
        // Sinon la source a changé en route, et on repart propre plutôt que
        // de présenter comme lisible un média tronqué.
        let wrong_size = self.job.variant == OfflineVariant::Original
            && self.job.expected_size.is_some_and(|size| size > 0 && size != written);
        if wrong_size || written == 0 {
            discard(files, &self.part);
            return conclusion(TransferEnd::failed(FailureCode::Integrity, 0), stop);
        }
        if files.rename(&self.part, &self.job.final_path).is_err() {
            return conclusion(TransferEnd::failed(FailureCode::Io, written), stop);
        }
        conclusion(TransferEnd::Complete { final_size: written }, stop_and_release)
    }
}
