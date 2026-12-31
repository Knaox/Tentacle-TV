//! LES ÉCHECS PAR CAUSE (shared `problems/`) : d'un échec brut à UNE cause en mots de spectateur,
//! puis au message que chaque plateforme rend — titre, raison, aide, gestes possibles, détails.
//!
//! Chaque fichier est le portage à l'identique d'une règle TypeScript, prouvé par les cas communs de
//! `core/parity/playback/problems.*.cases.json` :
//! - `types`, `raw` : les mots du modèle et l'échec brut (`problemTypes.ts`, `RawProblem`,
//!   `ProblemFacts`, `StreamProbe`) ;
//! - `catalog` (`catalog_base`, `catalog_more`) : la table des causes (`problemCatalog*.ts`) ;
//! - `classify` : la cause (`classifyProblem.ts`) ;
//! - `describe` : le message, sa gravité, sa forme, le code du support (`describeProblem.ts`,
//!   `problemPresentation.ts`) ;
//! - `details`, `redact` : les détails techniques, jetons masqués (`problemDetails.ts`) ;
//! - `journal` : les derniers échecs montrés, gardés sur l'appareil avec leur contexte ;
//! - `probes`, `diagnose` : la part pure des sondes et du diagnostic d'une lecture (`diagnose.ts`,
//!   `diagnosePlaybackFailure`) — la requête elle-même est à la plateforme.
//!
//! Le signalement mis en faits (`collect_playback_failure`) reste dans `recovery`.
//! Ces types ne traversent pas encore la porte (le bureau les lit en Rust) : pas de type généré.

mod catalog;
mod catalog_base;
mod catalog_more;
mod classify;
mod describe;
mod details;
mod diagnose;
mod extension;
mod journal;
#[cfg(test)]
mod journal_tests;
#[cfg(test)]
mod parity_tests;
mod probes;
mod raw;
mod redact;
mod refusal;
#[cfg(test)]
mod tests;
mod types;

pub use catalog::{CauseEntry, action_label, cause_entry, context_title, is_playback_context};
pub use classify::{classify_problem, kind_from_text};
pub use describe::{
    DescribeProblemInput, MAX_PROBLEM_ACTIONS, describe_problem, parse_problem_code, problem_code,
    problem_presentation, problem_severity,
};
pub use details::{
    ProblemLine, ProblemLineValue, ProblemTranslate, detail_line, detail_text, problem_copy_lines, problem_copy_text,
    problem_details,
};
pub use diagnose::{
    DiagnosedFailure, PlaybackDiagnosisEnv, PlaybackDiagnosisPlan, PlaybackFailureScene, finish_playback_diagnosis,
    plan_playback_diagnosis,
};
pub use extension::{ExtensionTrouble, extension_problem};
pub use journal::{
    PROBLEM_JOURNAL_KEY, PlaybackEvidence, ProblemAppliance, ProblemEntry, ProblemNote, entries as journal_entries,
    note as note_problem,
};
pub use probes::{
    STREAM_PROBE_DEPTH, STREAM_PROBE_TIMEOUT_MS, first_playlist_entry, is_playlist, resolve_playlist_entry,
    should_probe_source, should_probe_stream, with_probes,
};
pub use raw::{ProblemFacts, RawProblem, Reachability, StreamForm, StreamProbe};
pub use redact::redact_secrets;
pub use refusal::{cause_in, page_problem_of_refusal, raw_of_refusal};
pub use types::{
    ProblemAction, ProblemActionKey, ProblemAvailability, ProblemCause, ProblemContext, ProblemDetail, ProblemIcon,
    ProblemModel, ProblemPresentation, ProblemSeverity, ProblemValue, ProblemValues, wire_name,
};
