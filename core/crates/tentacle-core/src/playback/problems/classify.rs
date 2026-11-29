//! D'un échec brut — une réponse HTTP, une exception réseau, l'erreur d'un moteur de lecture — à UNE
//! cause en mots de spectateur (`problems/classifyProblem.ts`, shared). Pur : chaque plateforme
//! rassemble ce qu'elle sait (`RawProblem`), les adaptateurs des moteurs traduisent leurs codes en
//! `kind`, et la règle tranche ici, dans un ordre fixe.
//! Les expressions régulières d'origine sont écrites à la main (`recovery::contains_ignore_case`,
//! fidèle au drapeau `i` sans `u`) : leurs alternatives ne sont que des mots.

use super::raw::{RawProblem, Reachability, is};
use super::types::ProblemCause;
use crate::playback::device::PlaybackRefusal;
use crate::playback::recovery::{
    PlaybackFailureKind as Kind, PlaybackFailureMarker as Marker, PlaybackFailureTarget as Target, contains_ignore_case,
};

const NETWORK_TEXT: &[&str] = &[
    "network request failed",
    "failed to fetch",
    "networkerror",
    "load failed",
    "network connection was lost",
    "econnrefused",
    "econnreset",
    "enotfound",
    "ehostunreach",
    "enetunreach",
    "getaddrinfo",
    "could not connect",
    "connection refused",
    "no route to host",
    "socket hang up",
    "internet connection appears to be offline",
    "unable to resolve host",
    "failed to connect",
];
/// `/timed? ?out|timeout|délai/i` : « é » ne rejoint que « é » et « É » (le drapeau `i` sans `u`).
const TIMEOUT_TEXT: &[&str] = &["timeout", "timedout", "time out", "timed out", "délai", "dÉlai"];
const TLS_TEXT: &[&str] = &[
    "certificate",
    "ssl",
    "tls",
    "handshake",
    "cert_",
    "certpath",
    "trust anchor",
];
const CLEARTEXT_TEXT: &[&str] = &["cleartext", "app transport security"];
const NOT_FOUND_TEXT: &[&str] = &[
    "no such file",
    "enoent",
    "file not found",
    "filenotfound",
    "does not exist",
];

fn mentions(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| contains_ignore_case(text, word))
}

/// `kindFromText` : le `kind` d'un message ou d'un nom d'erreur, à défaut de code.
pub fn kind_from_text(text: Option<&str>, name: Option<&str>) -> Option<Kind> {
    if matches!(name, Some("AbortError" | "TimeoutError")) {
        return Some(Kind::Timeout);
    }
    let text = text.filter(|text| !text.is_empty())?;
    if mentions(text, CLEARTEXT_TEXT) {
        Some(Kind::Cleartext)
    } else if mentions(text, TLS_TEXT) {
        Some(Kind::Tls)
    } else if mentions(text, NOT_FOUND_TEXT) {
        Some(Kind::NotFound)
    } else if mentions(text, TIMEOUT_TEXT) {
        Some(Kind::Timeout)
    } else if mentions(text, NETWORK_TEXT) {
        Some(Kind::Network)
    } else {
        None
    }
}

/// Un délai dépassé est un SYMPTÔME : un refus HTTP ou un serveur muet, sondés, le disent mieux — il
/// ne vaut qu'en dernier (cf. `classify_problem`).
fn from_marker(marker: Option<Marker>) -> Option<ProblemCause> {
    match marker? {
        Marker::StartTimeout | Marker::SeekTimeout => None,
        Marker::EngineFailed => Some(ProblemCause::EngineFailed),
        Marker::SubtitleBurn => Some(ProblemCause::SubtitleBurnFailed),
        Marker::Bandwidth => Some(ProblemCause::BandwidthTooLow),
        Marker::NoMediaSource => Some(ProblemCause::FileMissing),
    }
}

fn from_jellyfin_code(raw: &RawProblem) -> Option<ProblemCause> {
    match raw.jellyfin_error_code.as_deref()? {
        "NotAllowed" => Some(ProblemCause::NotAllowed),
        "NoCompatibleStream" if raw.transcode_allowed == Some(false) => Some(ProblemCause::TranscodeNotAllowed),
        "NoCompatibleStream" => Some(ProblemCause::NoCompatibleStream),
        "RateLimitExceeded" => Some(ProblemCause::TooManyStreams),
        _ => None,
    }
}

/// Un échec du serveur qui convertit : les sous-titres incrustés d'abord, s'il y en avait.
fn conversion_failed(raw: &RawProblem) -> ProblemCause {
    if is(raw.burning_subtitles) {
        ProblemCause::SubtitleBurnFailed
    } else {
        ProblemCause::TranscodeFailed
    }
}

fn from_status(raw: &RawProblem, status: f64) -> Option<ProblemCause> {
    use ProblemCause as C;
    let target = raw.target.unwrap_or(Target::Tentacle);
    let converted = || {
        if is(raw.transcoding) {
            conversion_failed(raw)
        } else {
            C::FileMissing
        }
    };
    Some(match status {
        401.0 => C::SessionExpired,
        403.0 => C::NotAllowed,
        404.0 => match target {
            Target::Health => C::NotTentacle,
            Target::Extension => C::ExtensionMissing,
            Target::Stream => converted(),
            Target::Jellyfin => C::ItemNotFound,
            Target::Tentacle | Target::Relayed => C::ServerTooOld,
        },
        408.0 => C::ServerTimeout,
        429.0 if matches!(target, Target::Stream | Target::Jellyfin) => C::TooManyStreams,
        429.0 => C::ServerError,
        // Le relais du serveur ne joint plus Jellyfin ; devant le serveur lui-même, c'est son
        // mandataire inverse qui ne le joint plus.
        502.0 | 503.0 | 504.0 if matches!(target, Target::Tentacle | Target::Health) => C::ServerUnreachable,
        502.0 | 503.0 | 504.0 => C::JellyfinUnreachable,
        _ if status >= 500.0 => match target {
            Target::Stream if is(raw.transcoding) => conversion_failed(raw),
            Target::Stream | Target::Jellyfin => C::JellyfinError,
            _ => C::ServerError,
        },
        _ => return None,
    })
}

/// La sonde des serveurs a parlé : elle dit mieux que le moteur QUI ne répond pas.
fn from_reachability(raw: &RawProblem) -> Option<ProblemCause> {
    match raw.reachability? {
        Reachability::Backend => Some(ProblemCause::ServerUnreachable),
        Reachability::Jellyfin => Some(ProblemCause::JellyfinUnreachable),
        Reachability::Timeout => Some(lost_or_timeout(raw)),
        Reachability::Ok | Reachability::Network => None,
    }
}

fn lost_or_timeout(raw: &RawProblem) -> ProblemCause {
    if is(raw.started) {
        ProblemCause::ConnectionLost
    } else {
        ProblemCause::ServerTimeout
    }
}

/// Le décodage échoue sur un flux DIRECT alors que le compte ne peut pas faire convertir.
fn may_not_convert(raw: &RawProblem) -> bool {
    raw.transcode_allowed == Some(false) && !is(raw.transcoding)
}

/// Le flux répond, sa lecture a échoué : le format, ou la conversion.
fn from_answered_stream(raw: &RawProblem, kind: Option<Kind>) -> ProblemCause {
    if kind == Some(Kind::Decode) && may_not_convert(raw) {
        ProblemCause::TranscodeNotAllowed
    } else if is(raw.transcoding) {
        conversion_failed(raw)
    } else {
        ProblemCause::DecodeFailed
    }
}

fn from_kind(raw: &RawProblem, kind: Kind) -> Option<ProblemCause> {
    use ProblemCause as C;
    let jellyfin = raw.target == Some(Target::Jellyfin);
    Some(match kind {
        Kind::Tls => C::Certificate,
        Kind::Cleartext => C::InsecureBlocked,
        Kind::Timeout => lost_or_timeout(raw),
        Kind::Network if is(raw.started) => C::ConnectionLost,
        // Les serveurs répondent, le flux non : la connexion de l'appareil vers lui (ou Jellyfin
        // joint en direct).
        Kind::Network if raw.reachability == Some(Reachability::Ok) && !jellyfin => C::ConnectionLost,
        // Jellyfin joint en direct (fiche, lecture directe) ; sinon, le serveur Tentacle — ou son
        // relais, par où passe le flux.
        Kind::Network if jellyfin => C::JellyfinUnreachable,
        Kind::Network => C::ServerUnreachable,
        Kind::Decode if may_not_convert(raw) => C::TranscodeNotAllowed,
        Kind::Decode => C::DecodeFailed,
        Kind::NotFound => match raw.target {
            Some(Target::Stream) => C::FileMissing,
            Some(Target::Extension) => C::ExtensionMissing,
            _ => C::ItemNotFound,
        },
        Kind::Engine => C::EngineFailed,
        Kind::Aborted => return None,
    })
}

/// `classifyProblem` : la cause d'un échec. L'ordre compte — le fichier local d'abord (rien du
/// réseau ne le concerne), puis ce que l'app a constaté elle-même, l'appareil hors ligne, le verdict
/// de Jellyfin, le statut HTTP, la sonde des serveurs, celle du flux, et enfin la nature de l'échec,
/// déduite au besoin du message.
pub fn classify_problem(input: &RawProblem) -> ProblemCause {
    let mut raw = input.clone();
    if raw.target == Some(Target::Relayed) {
        raw.target = Some(if raw.status.unwrap_or(0.0) > 0.0 {
            Target::Jellyfin
        } else {
            Target::Tentacle
        });
    }
    let kind = raw
        .kind
        .or_else(|| kind_from_text(raw.message.as_deref(), raw.name.as_deref()));
    if is(raw.local) {
        return match kind {
            Some(Kind::NotFound) => ProblemCause::OfflineFileMissing,
            // Le fichier est là, entier : c'est l'appareil qui ne le décode pas.
            Some(Kind::Decode) => ProblemCause::DecodeFailed,
            _ => ProblemCause::OfflineFileDamaged,
        };
    }
    match raw.refusal {
        Some(PlaybackRefusal::PlaybackNotAllowed) => return ProblemCause::PlaybackNotAllowed,
        Some(PlaybackRefusal::ConversionNotAllowed) => return ProblemCause::TranscodeNotAllowed,
        None => {}
    }
    if let Some(cause) = from_marker(raw.marker) {
        return cause;
    }
    if is(raw.device_offline) || raw.reachability == Some(Reachability::Network) {
        return ProblemCause::DeviceOffline;
    }
    if let Some(cause) = from_jellyfin_code(&raw) {
        return cause;
    }
    // Le fichier n'est plus sur le disque : la cause RACINE d'une conversion qui échoue ou d'un flux
    // qui ne vient pas.
    if is(raw.source_missing) {
        return ProblemCause::FileMissing;
    }
    if let Some(cause) = raw
        .status
        .filter(|status| *status > 0.0)
        .and_then(|status| from_status(&raw, status))
    {
        return cause;
    }
    if let Some(cause) = from_reachability(&raw) {
        return cause;
    }
    match raw.marker {
        // Un flux DIRECT qui répond mais n'arrive pas à temps : la connexion ne suit pas le débit
        // du fichier. Converti, c'est le serveur qui peine.
        Some(Marker::StartTimeout) if is(raw.stream_answered) && !is(raw.transcoding) => {
            return ProblemCause::BandwidthTooLow;
        }
        Some(Marker::StartTimeout) => return ProblemCause::StartTimeout,
        // Même symptôme après un saut : les sondes ont parlé avant, sinon le serveur n'a pas ramené
        // la vidéo au nouveau passage.
        Some(Marker::SeekTimeout) => return ProblemCause::SeekTimeout,
        _ => {}
    }
    if is(raw.stream_answered) && !matches!(kind, Some(Kind::Tls | Kind::Cleartext)) {
        return from_answered_stream(&raw, kind);
    }
    kind.and_then(|kind| from_kind(&raw, kind))
        .unwrap_or(ProblemCause::Unknown)
}
