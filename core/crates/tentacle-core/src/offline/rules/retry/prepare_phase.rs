//! La PRÉPARATION d'un titre par le serveur, dite à la page : `files.phase = 'prepare'`.
//!
//! Portage à l'identique des DÉCISIONS de `core/preparePhase.ts` ; l'écriture
//! de la phase en base reste à l'appelant.
//!
//! Un titre d'Octave se tire d'une route qui peut d'abord le PRÉPARER (la
//! route `offline` d'une extension : `503` + `Retry-After` ; l'Allégé audio du
//! cœur). Pendant ce temps, aucun octet : la page montrait un transfert
//! « commencé » qui ne bougeait pas (28/10). La phase dit l'attente.
//!
//! - Posée quand la demande part ; effacée à la première réponse 2xx ; GARDÉE
//!   sur un 503 (le serveur prépare, la relance viendra) ; effacée à toute
//!   autre fin.
//! - Un titre de musique seulement (`source_path`) : un film n'en a jamais.

use super::network_retry::OfflineAttemptEnd;

/// ⚠️ Une valeur de la colonne `files.phase` : elle ne se renomme pas.
pub const PREPARE_PHASE: &str = "prepare";

/// Le mot d'un serveur qui prépare encore : la route `offline` des extensions.
const PREPARING_STATUS: f64 = 503.0;

/// Ce fichier peut-il passer par une préparation du serveur ? Une route du
/// serveur (`/api/…`) seulement : un titre tiré de Jellyfin en direct
/// (`/Items/<id>/Download`) ne se prépare jamais.
pub fn prepared_by_server(source_path: Option<&str>) -> bool {
    source_path.is_some_and(|path| path.starts_with("/api/"))
}

/// La demande part : faut-il POSER la phase ? (`enterPrepare`)
pub fn enters_prepare(source_path: Option<&str>, phase: Option<&str>) -> bool {
    prepared_by_server(source_path) && phase != Some(PREPARE_PHASE)
}

/// La phase tombe-t-elle ? Vrai si elle était posée : la page doit relire (`leavePrepare`).
pub fn leaves_prepare(phase: Option<&str>) -> bool {
    phase == Some(PREPARE_PHASE)
}

/// Une réponse est arrivée : un 2xx (ou 3xx) ouvre le transfert — la phase
/// tombe si elle était posée (`onPrepareResponse`).
pub fn prepare_response_leaves(phase: Option<&str>, status: f64) -> bool {
    status < 400.0 && leaves_prepare(phase)
}

/// La fin d'un essai : la phase RESTE si le serveur a dit qu'il préparait
/// (coupure réseau sur un 503), et tombe sinon (`settlePrepare`).
pub fn settle_keeps_prepare(end: &OfflineAttemptEnd, last_status: Option<f64>) -> bool {
    end.is_network_failure() && last_status == Some(PREPARING_STATUS)
}
