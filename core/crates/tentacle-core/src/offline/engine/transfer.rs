//! La POLITIQUE du transfert d'UN fichier : reprise, `.part`, intégrité,
//! classement des erreurs, arrêt du transcodage.
//!
//! Portage de `core/transfer.ts` (offline-core). Le MÉCANISME — lire un flux
//! HTTP et l'écrire sur le disque — reste l'affaire du pilote NATIF de la
//! plateforme (service de premier plan d'Android, session d'arrière-plan
//! d'iOS, boucle de blocs du bureau), dont le contrat ne change pas. Le cœur
//! décide (`start_transfer`), suit (`on_bytes`, `on_total`, `on_headers`),
//! puis CONSTATE sur le disque (`conclude`).
//!
//! Tant que le fichier porte `.part`, il n'est pas le fichier final : un
//! transfert interrompu ne laisse jamais un média à moitié jouable. Le jeton
//! part en EN-TÊTE, jamais dans l'adresse, et n'est jamais écrit sur le disque.

use super::files::FileStore;
use super::rows::OfflineVariant;

/// Cadence de persistance de la progression : au plus tôt des deux.
pub(super) const PERSIST_EVERY_BYTES: i64 = 4 * 1024 * 1024;
pub(super) const PERSIST_EVERY_MS: i64 = 700;

/// Bascules posées par le moteur, lues à la fin du transfert.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransferFlags {
    pub cancel: bool,
    pub pause: bool,
}

/// ⚠️ Codes STABLES, lus par l'interface et écrits en base : jamais renommés.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureCode {
    Network,
    DiskFull,
    Integrity,
    Unavailable,
    Io,
    Finalize,
    /// Le remux a rendu une image sans son : rien à retenter.
    Audio,
    Unexpected,
}

impl FailureCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::DiskFull => "disk-full",
            Self::Integrity => "integrity",
            Self::Unavailable => "unavailable",
            Self::Io => "io",
            Self::Finalize => "finalize",
            Self::Audio => "audio",
            Self::Unexpected => "unexpected",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferEnd {
    Complete {
        final_size: i64,
    },
    Paused {
        bytes_done: i64,
    },
    Canceled,
    Failed {
        code: FailureCode,
        bytes_done: i64,
        /// Le serveur a dit quand revenir (503 + `Retry-After`).
        retry_after_ms: Option<i64>,
    },
}

impl TransferEnd {
    pub fn failed(code: FailureCode, bytes_done: i64) -> Self {
        Self::Failed {
            code,
            bytes_done,
            retry_after_ms: None,
        }
    }
}

/// Un appel au mieux, sans réponse attendue (arrêt d'un transcodage,
/// abandon d'une préparation) : `DELETE url`, avec ces en-têtes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostCall {
    pub url: String,
    pub headers: Vec<(String, String)>,
}

/// Session de transcodage (Allégé) : ce qu'il faut pour l'arrêter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeSession {
    pub play_session_id: String,
    pub device_id: String,
}

/// L'arrêt d'un transcodage, chez un fournisseur : son adresse (sans la
/// session) et ses en-têtes. Libère ffmpeg et les fichiers temporaires de
/// Jellyfin — sans lui, un transcodage abandonné continue de tourner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopTranscode {
    pub base_url: String,
    pub headers: Vec<(String, String)>,
}

impl StopTranscode {
    pub fn call(&self, session: &TranscodeSession) -> HostCall {
        HostCall {
            url: format!(
                "{}?deviceId={}&playSessionId={}",
                self.base_url, session.device_id, session.play_session_id
            ),
            headers: self.headers.clone(),
        }
    }
}

/// Ce que la politique reçoit du fournisseur (serveur Tentacle, ou Jellyfin
/// en direct) pour UN fichier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferJob {
    pub url: String,
    /// En-têtes d'authentification du transfert. Jamais `Range` : c'est le
    /// pilote qui pose la demande de plage.
    pub headers: Vec<(String, String)>,
    /// Chemin STORE du fichier final. Le `.part` en dérive.
    pub final_path: String,
    pub variant: OfflineVariant,
    pub expected_size: Option<i64>,
    /// Session choisie par le CLIENT, pour les pilotes qui ne livrent pas les
    /// en-têtes de réponse avant la fin ; ceux de la réponse la remplacent.
    pub transcode_session: Option<TranscodeSession>,
    /// Où arrêter un transcodage de ce fournisseur (`…/Videos/ActiveEncodings`).
    pub stop: StopTranscode,
    /// Le fichier se reprend-il par plage d'octets ? Absent : l'Original seul.
    pub resumable: Option<bool>,
    /// À appeler quand le fichier est arrivé ou que le transfert est annulé :
    /// le serveur efface sa préparation. Jamais à une pause ni à une coupure.
    pub release: Option<HostCall>,
    /// Un 403 dit-il « ce compte n'y a pas droit » (`unavailable`) ? Vrai face
    /// à Jellyfin en direct ; faux face au serveur Tentacle, où il dit un
    /// jeton périmé (`network` : la relance répare).
    pub forbidden_is_unavailable: bool,
}

/// Ce que la politique demande au pilote natif.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
    /// Chemin STORE du `.part`.
    pub part_path: String,
    /// `> 0` : reprendre à cet octet (le pilote pose la plage).
    pub resume_from: i64,
    /// Oublier tout état de reprise attaché à ce `.part` (jeton de reprise d'iOS).
    pub forget_resume_state: bool,
    /// Peut-il passer par les données mobiles ? Posé par l'orchestrateur, d'après ses réglages.
    pub cellular: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverFailure {
    Network,
    DiskFull,
    Io,
    /// Un 200 alors qu'une reprise était demandée, et le pilote n'a pas pu tronquer.
    RangeIgnored,
}

/// Comment le pilote s'est arrêté.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverOutcome {
    /// La réponse est allée au bout ; `retry_after_ms` : ce que le serveur a
    /// demandé d'attendre (503 + `Retry-After`), déjà lu.
    Done {
        status: i64,
        retry_after_ms: Option<i64>,
    },
    Paused {
        bytes_known: i64,
    },
    Canceled,
    Failed {
        cause: DriverFailure,
        bytes_known: i64,
    },
    /// Le pilote a LEVÉ : coupé net par une pause ou une annulation, ou défaut.
    Threw,
}

/// La fin d'un transfert, et ce qu'il reste à dire au fournisseur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conclusion {
    pub end: TransferEnd,
    /// Dans l'ordre : arrêt du transcodage, puis abandon de la préparation.
    pub calls: Vec<HostCall>,
    /// Une exception qu'aucun chemin prévu n'explique : à tracer.
    pub unexpected: bool,
}

/// Un transfert remis au pilote : ce qu'il faut retenir jusqu'à sa fin.
#[derive(Clone, Debug)]
pub struct TransferRun {
    pub(super) job: TransferJob,
    pub(super) part: String,
    pub(super) resume_from: i64,
    pub(super) session: Option<TranscodeSession>,
    pub(super) total: i64,
    pub(super) last_total: i64,
    pub(super) last_persist_bytes: i64,
    pub(super) last_persist_at: i64,
}

pub enum TransferStart {
    /// Rien à remettre au pilote : la fin est déjà connue.
    Ended(TransferEnd),
    Started(Box<TransferRun>, DriverRequest),
}

/// Jette un `.part` ; déjà absent ou verrouillé : rien de mieux à faire ici.
pub(super) fn discard(files: &dyn FileStore, part: &str) {
    let _ = files.remove(part);
}

/// Décide comment le transfert part : de zéro, d'une reprise, ou pas du tout.
pub fn start_transfer(files: &dyn FileStore, job: TransferJob, now_ms: i64) -> TransferStart {
    let part = format!("{}.part", job.final_path);
    // Le dossier du titre n'existe pas au premier transfert, et RIEN d'autre
    // ne le crée : sans cette ligne, tout transfert finit en `io` à zéro octet.
    if files.mkdirp(&files.dirname(&job.final_path)).is_err() {
        return TransferStart::Ended(TransferEnd::failed(FailureCode::Io, 0));
    }
    // Reprise : l'Original, et la préparation tenue par le serveur. Un
    // transcodage tiré en direct n'est pas rejouable.
    let mut resume_from = 0;
    let resumable = job.resumable.unwrap_or(job.variant == OfflineVariant::Original);
    if resumable {
        resume_from = files.size(&part).unwrap_or(0);
        // Le `.part` est DÉJÀ complet : le transfert s'est achevé pendant que
        // l'application dormait (iPhone verrouillé). L'Original seul : la
        // taille d'un Allégé n'est qu'une ESTIMATION.
        let complete = job.variant == OfflineVariant::Original
            && job.expected_size.is_some_and(|size| size > 0 && size == resume_from);
        if complete {
            return TransferStart::Ended(match files.rename(&part, &job.final_path) {
                Ok(()) => TransferEnd::Complete {
                    final_size: resume_from,
                },
                Err(_) => TransferEnd::failed(FailureCode::Io, resume_from),
            });
        }
    } else {
        discard(files, &part);
    }
    let request = DriverRequest {
        url: job.url.clone(),
        headers: job.headers.clone(),
        part_path: part.clone(),
        resume_from,
        forget_resume_state: !resumable,
        cellular: true,
    };
    let run = TransferRun {
        session: job.transcode_session.clone(),
        job,
        part,
        resume_from,
        total: resume_from,
        last_total: 0,
        last_persist_bytes: resume_from,
        last_persist_at: now_ms,
    };
    TransferStart::Started(Box::new(run), request)
}
