//! La FIN d'un fichier : arrivé au bout, remplacé, ou en erreur — les codes de `client.h` traduits
//! dans la liste FERMÉE du contrat.

use crate::contract::{PlayerErrorCode, PlayerNotice, PlayerPhase, StreamKind};

use super::inner::Inner;
use super::mpv::EndReason;

/// Le flux s'arrête loin de la fin du film ? mpv dit « fin de fichier » d'une connexion perdue pour de bon : ce qui
/// était en réserve est lu, et rien ne vient plus. La marge laisse finir un fichier dont la durée est mal écrite.
fn cut_short(position: Option<f64>, duration: Option<f64>) -> bool {
    match (position, duration) {
        (Some(at), Some(end)) => end - at > 60.0 && at < end * 0.9,
        _ => false,
    }
}

impl Inner {
    /// Au bout : la fin du film — ou une coupure, que la panne tait puis rouvre au même endroit (`stage/outage.rs`).
    /// Sans cela, une coupure plus longue que la réserve quittait le film.
    pub(crate) fn ended(&mut self) {
        if matches!(self.shadow.phase, PlayerPhase::Ended | PlayerPhase::Failed) {
            return;
        }
        let request = self
            .request
            .as_ref()
            .filter(|request| request.kind != StreamKind::Local);
        let duration = request.and_then(|request| self.shadow.duration_seconds.or(request.known_duration_seconds));
        if cut_short(self.shadow.position_seconds, duration) {
            return self.fail(PlayerErrorCode::Network, None);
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

#[cfg(test)]
mod tests {
    use super::cut_short;

    #[test]
    fn a_stream_that_stops_far_from_the_end_was_cut() {
        assert!(cut_short(Some(36.0), Some(240.0)));
        assert!(cut_short(Some(3_000.0), Some(7_200.0)));
        // La vraie fin, une durée un peu fausse, un générique coupé : le film est fini.
        assert!(!cut_short(Some(7_199.0), Some(7_200.0)));
        assert!(!cut_short(Some(6_900.0), Some(7_200.0)));
        // Court, ou inconnu : on ne devine pas.
        assert!(!cut_short(Some(20.0), Some(60.0)));
        assert!(!cut_short(None, Some(240.0)) && !cut_short(Some(36.0), None));
    }
}
