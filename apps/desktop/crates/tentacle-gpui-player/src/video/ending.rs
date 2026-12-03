//! La FIN d'un fichier : arrivé au bout, remplacé, ou en erreur — les codes de `client.h` traduits
//! dans la liste FERMÉE du contrat.

use crate::contract::{PlayerErrorCode, PlayerNotice, PlayerPhase, StreamKind};

use super::inner::Inner;
use super::mpv::EndReason;

impl Inner {
    pub(crate) fn ended(&mut self) {
        if self.shadow.phase == PlayerPhase::Ended {
            return;
        }
        let load_id = self.shadow.load_id;
        self.update(|s| s.phase = PlayerPhase::Ended);
        self.notice(PlayerNotice::Ended { load_id });
    }

    /// Le fichier demandé est chargé. S'il en REMPLACE un autre dans ce cœur, celui-là est libéré :
    /// ses tas sont rendus au système (`mpv/heaps.rs`) — sans cela chaque changement de qualité
    /// laissait derrière lui la réserve du flux d'avant.
    pub(crate) fn loaded(&mut self) {
        if std::mem::take(&mut self.replacing) {
            super::mpv::heaps::give_back_after_replacement();
        }
    }

    pub(crate) fn on_end(&mut self, reason: EndReason, error: i32) {
        // Le fichier REMPLACÉ par un `load` dit `stop` : ce n'est pas la fin du nouveau.
        if self.replacing && matches!(reason, EndReason::Stop | EndReason::Redirect) {
            return;
        }
        match reason {
            EndReason::Eof => self.ended(),
            EndReason::Error => {
                let local = self.request.as_ref().is_some_and(|r| r.kind == StreamKind::Local);
                self.fail(error_code(error, local), Some(error as i64));
            }
            _ => {}
        }
    }
}

/// Les codes d'erreur de `client.h`, traduits dans la liste FERMÉE du port.
fn error_code(error: i32, local: bool) -> PlayerErrorCode {
    match error {
        -13 if local => PlayerErrorCode::MediaMissing, // MPV_ERROR_LOADING_FAILED
        -13 => PlayerErrorCode::Network,
        -18..=-16 => PlayerErrorCode::Unsupported, // rien à lire, format inconnu, non pris en charge
        -15..=-14 => PlayerErrorCode::EngineFailed, // sortie vidéo ou son impossibles
        _ => PlayerErrorCode::Unknown,
    }
}
