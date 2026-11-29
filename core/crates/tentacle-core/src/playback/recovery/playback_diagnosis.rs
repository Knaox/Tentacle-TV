//! L'échec d'une lecture, de son signalement à ses faits — la même chaîne
//! pour le mobile (mpv, lecteur système), le web (hls.js, `<video>`) et le
//! bureau (mpv) : chaque lecteur ne fait que traduire son moteur et dire ce
//! qu'il a constaté.
//!
//! Portage à l'identique de la part PURE de `problems/playbackDiagnosis.ts`
//! (shared) : `collectPlaybackFailure` (avec `rawFromError`, dont il dépend),
//! `transcodeAllowedOf`, `nextVersionId`, `lowerQualityTier`, `isPlayerFault`.
//! Le diagnostic lui-même (`diagnosePlaybackFailure` : sondes du réseau,
//! classement, détails) reste au TypeScript avec le reste de `problems/` ; les
//! types d'ici n'en portent que ce que ces règles lisent et écrivent.
//! ⚠️ Les noms de champs et les valeurs d'union traversent la porte.

use serde_json::Value;

use super::diagnosis_types::{
    DiagnosisQualityPreset, PlaybackCollectedFailure, PlaybackFailure, PlaybackFailureKind, PlaybackFailureTarget,
    PlaybackProblemFacts, PlaybackRawProblem, PlaybackVersionSource,
};

/// `rawFromError` : une erreur de requête lue sans connaître sa classe — son
/// statut s'il y en a un, son message, son nom.
pub fn raw_from_error(error: &Value, target: PlaybackFailureTarget) -> PlaybackRawProblem {
    let text = |name: &str| error.get(name).and_then(Value::as_str).map(str::to_owned);
    PlaybackRawProblem {
        status: error
            .get("status")
            .and_then(Value::as_f64)
            .filter(|status| *status > 0.0),
        message: error.as_str().map(str::to_owned).or_else(|| text("message")),
        name: text("name"),
        target: Some(target),
        ..PlaybackRawProblem::default()
    }
}

/// L'échec brut d'un signalement, et ses faits. Le contexte de lecture
/// s'ajoute ensuite.
pub fn collect_playback_failure(report: &PlaybackFailure) -> PlaybackCollectedFailure {
    let stream = Some(PlaybackFailureTarget::Stream);
    match report {
        PlaybackFailure::Engine { failure } => PlaybackCollectedFailure {
            raw: PlaybackRawProblem {
                status: failure.status,
                kind: failure.kind,
                message: failure.message.clone(),
                target: stream,
                ..PlaybackRawProblem::default()
            },
            facts: PlaybackProblemFacts {
                status: failure.status,
                engine: Some(failure.engine.clone()),
                code: failure.code.clone(),
                message: failure.message.clone(),
                ..PlaybackProblemFacts::default()
            },
        },
        PlaybackFailure::Request { error, target, request } => {
            let raw = raw_from_error(error, *target);
            let facts = PlaybackProblemFacts {
                status: raw.status,
                request: request.clone(),
                message: raw.message.clone(),
                ..PlaybackProblemFacts::default()
            };
            PlaybackCollectedFailure { raw, facts }
        }
        PlaybackFailure::Marker {
            marker,
            jellyfin_error_code,
        } => {
            // Un code dit par Jellyfin l'emporte sur le constat de l'app ; un
            // code vide n'en est pas un.
            let told = jellyfin_error_code.as_deref().is_some_and(|code| !code.is_empty());
            PlaybackCollectedFailure {
                raw: PlaybackRawProblem {
                    marker: (!told).then_some(*marker),
                    jellyfin_error_code: jellyfin_error_code.clone(),
                    ..PlaybackRawProblem::default()
                },
                facts: PlaybackProblemFacts {
                    jellyfin_error_code: jellyfin_error_code.clone(),
                    ..PlaybackProblemFacts::default()
                },
            }
        }
        PlaybackFailure::MissingFile => PlaybackCollectedFailure {
            raw: PlaybackRawProblem {
                kind: Some(PlaybackFailureKind::NotFound),
                target: stream,
                ..PlaybackRawProblem::default()
            },
            facts: PlaybackProblemFacts::default(),
        },
        PlaybackFailure::Refusal { refusal } => PlaybackCollectedFailure {
            raw: PlaybackRawProblem {
                refusal: Some(*refusal),
                status: Some(403.0),
                target: stream,
                ..PlaybackRawProblem::default()
            },
            facts: PlaybackProblemFacts {
                status: Some(403.0),
                ..PlaybackProblemFacts::default()
            },
        },
    }
}

/// Le compte peut-il faire convertir ? `None` si le profil gardé (le texte
/// stocké du compte) ne le dit pas.
pub fn transcode_allowed_of(stored_user: Option<&str>) -> Option<bool> {
    let stored_user = stored_user.filter(|text| !text.is_empty())?;
    let user: Value = serde_json::from_str(stored_user).ok()?;
    user.get("Policy")?.get("EnableVideoPlaybackTranscoding")?.as_bool()
}

/// La version suivante du titre, pour « Autre version » — `None` s'il n'y en
/// a qu'une.
pub fn next_version_id(sources: Option<&[PlaybackVersionSource]>, current_id: Option<&str>) -> Option<String> {
    let ids: Vec<&str> = sources
        .unwrap_or(&[])
        .iter()
        .filter_map(|source| source.id.as_deref())
        .filter(|id| !id.is_empty())
        .collect();
    if ids.len() < 2 {
        return None;
    }
    // Version courante inconnue (ou absente de la liste) : la première.
    let next = current_id
        .filter(|id| !id.is_empty())
        .and_then(|current| ids.iter().position(|id| *id == current))
        .map_or(0, |index| (index + 1) % ids.len());
    ids.get(next).map(|id| (*id).to_owned())
}

/// « Qualité réduite » : le palier suivant qui impose un débit — depuis la
/// lecture directe, c'est la conversion ; `None` s'il n'y en a plus. Un palier
/// courant inconnu : le premier qui impose un débit.
pub fn lower_quality_tier<'a>(presets: &'a [DiagnosisQualityPreset], current_key: &str) -> Option<&'a str> {
    let after = presets
        .iter()
        .position(|preset| preset.key == current_key)
        .map_or(0, |index| index + 1);
    presets
        .iter()
        .skip(after)
        .find(|preset| preset.bitrate.is_some())
        .map(|preset| preset.key.as_str())
}

/// Les causes qui accusent le LECTEUR (son décodeur, son moteur) plutôt que
/// le réseau, le serveur ou le titre : là seulement, un lecteur de secours a
/// une chance de réussir — sur le bureau, la bascule de mpv vers le lecteur
/// web. Ailleurs, basculer cacherait la vraie cause derrière un second échec.
/// `cause` : une `ProblemCause` (shared `problems/problemTypes.ts`).
pub const PLAYER_FAULTS: [&str; 4] = ["decodeFailed", "engineFailed", "unknown", "startTimeout"];

pub fn is_player_fault(cause: &str) -> bool {
    PLAYER_FAULTS.contains(&cause)
}
