//! Le DÉROULÉ d'un import par le cœur — `importFlow.ts` (la part du serveur), `importEntry.ts`
//! (`importFraction`), `shared/octave/importReport.ts` : ce qu'un travail d'import (`MusicImportJob`) dit à
//! l'écran — l'étape, l'avancée, et à la fin le BILAN (ce qui est entré, ce qui manque et pourquoi).
//!
//! Pas encore porté : la lecture par l'extension (`importRead`) et les absents qu'elle prend (`importTracks`) ;
//! une source que seule une extension lit dit `needsExtension`, et les absents sont listés, jamais ajoutés.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::entry::core_reads_import;
use super::links::recognize_import_url;
use super::outside::{Confided, Outcome};

/// La liste se replie au-delà de ce nombre d'absents (`IMPORT_REPORT_FOLD_AT`).
pub const REPORT_FOLD_AT: usize = 5;
/// Absents MONTRÉS au plus (`IMPORT_REPORT_LIST_MAX`) ; la suite se compte.
pub const REPORT_LIST_MAX: usize = 300;
/// Les motifs, dans l'ordre de la liste fermée (`IMPORT_SKIP_REASONS`).
pub const SKIP_REASONS: [&str; 9] = [
    "notFound",
    "region",
    "sourceRefused",
    "duplicate",
    "notAllowed",
    "quota",
    "unavailable",
    "noExtension",
    "extensionLimit",
];

/// Un titre de la source qui n'est pas dans la playlist, et pourquoi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ImportMissing {
    pub index: i64,
    pub title: String,
    pub artists: Vec<String>,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ImportReasonCount {
    pub reason: String,
    pub count: usize,
}

/// Une part de ce qui est entré (`ImportReportPart` : `library`, `imported`, `cloud`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ImportPartCount {
    pub part: String,
    pub count: i64,
}

/// Où en est l'extension avec les absents (`ImportFlowState.outside`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ImportOutside {
    pub total: i64,
    pub processed: i64,
    pub added: i64,
}

/// Le bilan d'un import réussi (`ImportSummary` + `importReport`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ImportReport {
    pub playlist_id: String,
    pub name: String,
    pub source: String,
    /// Titres dans la playlist (« X sur N »).
    pub kept: i64,
    pub total: i64,
    pub truncated: bool,
    /// Les parts non vides, dans cet ordre : bibliothèque, vos imports, en cloud.
    pub parts: Vec<ImportPartCount>,
    /// L'extension n'a pas pu prendre les absents (refus, panne) : ils sont dans la liste.
    pub outside_refused: bool,
    pub reasons: Vec<ImportReasonCount>,
    pub folded: bool,
    pub listed: Vec<ImportMissing>,
    pub unlisted: usize,
}

/// Ce que l'écran montre d'un import (`ImportFlowState`, la part du cœur).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ImportView {
    /// `reading` · `matching` · `creating` · `outside` · `done` · `failed`.
    pub phase: String,
    pub source: Option<String>,
    pub name: Option<String>,
    pub total: i64,
    pub matched: i64,
    pub found: i64,
    /// L'avancée, de 0 à 1 (`importFraction`).
    pub fraction: f64,
    /// Liste FERMÉE (`ImportFlowFailure`) : le client a ses mots pour chacune.
    pub failure: Option<String>,
    pub report: Option<ImportReport>,
    /// L'extension prend les absents (`outside`) : où elle en est.
    #[serde(default)]
    pub outside: Option<ImportOutside>,
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn int(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_f64).unwrap_or(0.0) as i64
}

/// L'avancée, sans extension (`importFraction(state, false)`) : lecture 6 %, rapprochement jusqu'à 90 %.
pub fn fraction_of(phase: &str, matched: i64, total: i64) -> f64 {
    match phase {
        "reading" => 0.06,
        "matching" => {
            0.1 + if total > 0 {
                (matched as f64 / total as f64) * 0.8
            } else {
                0.0
            }
        }
        "creating" => 0.95,
        _ => 1.0,
    }
}

/// La raison d'un refus de toute l'opération, en motif (`OPERATION_REASON`).
fn operation_reason(reason: Option<&str>) -> &'static str {
    match reason {
        Some("quota") => "quota",
        Some("forbidden") => "notAllowed",
        Some("notFound") => "notFound",
        _ => "unavailable",
    }
}

/// Le motif d'un absent qui n'est PAS entré dans la playlist (`skipReasonOf`).
fn reason_of(track: &Value, outside: &Outcome) -> String {
    let at_source = match track.get("sourceBlocked").and_then(Value::as_str) {
        Some("region") => Some("region"),
        Some("refused") => Some("sourceRefused"),
        _ => None,
    };
    match outside {
        Outcome::None => at_source.unwrap_or("noExtension").to_owned(),
        Outcome::Refused(reason) => operation_reason(reason.as_deref()).to_owned(),
        Outcome::Done(skipped) => {
            let said = skipped.get(&int(track, "index")).map_or("notFound", String::as_str);
            // Introuvable ailleurs, et la source le dit réservé ou refusé : c'est l'explication utile.
            match at_source {
                Some(source) if said == "notFound" => source.to_owned(),
                _ => said.to_owned(),
            }
        }
    }
}

/// Le bilan d'un résultat du cœur (`MusicImportResult`) et de ce que l'extension a pris des absents (`None` : aucune
/// extension) — les absents qui ne sont PAS dans la playlist listés avec leur motif (`missingOf`, `importReport`).
pub fn report_of(result: &Value, outside: Option<&Confided>) -> Option<ImportReport> {
    let none = Confided::none();
    let outside = outside.unwrap_or(&none);
    let playlist_id = text(result, "playlistId")?;
    let mut missing: Vec<ImportMissing> = result
        .get("absent")
        .and_then(Value::as_array)
        .map(|absent| {
            absent
                .iter()
                .filter(|track| match &outside.outcome {
                    Outcome::Done(skipped) => skipped.contains_key(&int(track, "index")),
                    _ => true,
                })
                .map(|track| ImportMissing {
                    index: int(track, "index"),
                    title: text(track, "title").unwrap_or_default(),
                    artists: track
                        .get("artists")
                        .and_then(Value::as_array)
                        .map(|names| names.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                        .unwrap_or_default(),
                    reason: reason_of(track, &outside.outcome),
                })
                .collect()
        })
        .unwrap_or_default();
    missing.sort_by_key(|track| track.index);
    let in_library = int(result, "added");
    let own = outside.own.max(0).min(outside.added);
    let parts = [
        ("library", in_library),
        ("imported", own),
        ("cloud", outside.added - own),
    ]
    .into_iter()
    .filter(|(_, count)| *count > 0)
    .map(|(part, count)| ImportPartCount {
        part: part.to_owned(),
        count,
    })
    .collect();
    let added = in_library + outside.added;
    let reasons = SKIP_REASONS
        .iter()
        .map(|reason| ImportReasonCount {
            reason: (*reason).to_owned(),
            count: missing.iter().filter(|track| track.reason == *reason).count(),
        })
        .filter(|count| count.count > 0)
        .collect();
    Some(ImportReport {
        playlist_id,
        name: text(result, "name").unwrap_or_default(),
        source: text(result, "source").unwrap_or_default(),
        kept: added,
        total: int(result, "total").max(added + missing.len() as i64),
        truncated: result.get("truncated").and_then(Value::as_bool).unwrap_or(false),
        parts,
        outside_refused: matches!(outside.outcome, Outcome::Refused(_)),
        reasons,
        folded: missing.len() > REPORT_FOLD_AT,
        unlisted: missing.len().saturating_sub(REPORT_LIST_MAX),
        listed: missing.into_iter().take(REPORT_LIST_MAX).collect(),
    })
}

/// La vue d'un travail du cœur (`MusicImportJob`) : pendant, l'étape et l'avancée ; à la fin, le bilan, ou le
/// refus (`failure`, `failed` par défaut).
pub fn view_of(job: &Value) -> ImportView {
    let stage = job.get("stage").and_then(Value::as_str).unwrap_or("reading");
    let (total, matched) = (int(job, "total"), int(job, "matched"));
    let mut view = ImportView {
        source: text(job, "source"),
        name: text(job, "name"),
        total,
        matched,
        found: int(job, "found"),
        ..ImportView::default()
    };
    let report = (stage == "done")
        .then(|| job.get("result").and_then(|result| report_of(result, None)))
        .flatten();
    match (stage, report) {
        ("done", Some(report)) => {
            view.phase = "done".to_owned();
            view.report = Some(report);
        }
        ("done" | "failed", _) => {
            view.phase = "failed".to_owned();
            view.failure = Some(text(job, "failure").unwrap_or_else(|| "failed".to_owned()));
        }
        (stage, _) => view.phase = stage.to_owned(),
    }
    view.fraction = fraction_of(&view.phase, matched, total);
    view
}

/// Avant d'envoyer un lien : le cœur le lit-il ? Sinon le refus à dire (`unsupported`, `needsExtension`).
pub fn refusal_before_start(url: &str, tentacle_share: bool) -> Option<&'static str> {
    let Some(found) = recognize_import_url(url) else {
        return Some("unsupported");
    };
    if found.source == "tentacle" && !tentacle_share {
        return Some("unsupported");
    }
    (!core_reads_import(&found.source, tentacle_share)).then_some("needsExtension")
}

/// Un refus du cœur au départ (`{ error }` d'un 4xx) : `busy`, `unsupported`, sinon `network`.
pub fn start_refusal(code: Option<&str>) -> &'static str {
    match code {
        Some("busy") => "busy",
        Some("unsupported_url") => "unsupported",
        // Le serveur a répondu, et refusé : la playlist n'est pas créée (jamais « il ne répond pas »).
        Some("forbidden" | "not_found") => "failed",
        _ => "network",
    }
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;
