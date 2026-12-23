//! La cause et le contexte, mis en MESSAGE (`problems/describeProblem.ts`, `problemPresentation.ts`,
//! shared) : titre, raison, aide, et les gestes qui peuvent aboutir ici — trois au plus, le principal
//! d'abord ; sa gravité, sa forme (bandeau, carte du lecteur, écran plein) et le code du support.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::catalog::{action_label, cause_entry, context_title, is_playback_context};
use super::types::{
    ProblemAction, ProblemActionKey, ProblemAvailability, ProblemCause, ProblemContext, ProblemDetail, ProblemModel,
    ProblemPresentation, ProblemSeverity, ProblemValues, wire_name,
};

/// Trois gestes au plus : au-delà, plus personne ne lit.
pub const MAX_PROBLEM_ACTIONS: usize = 3;

const NS: &str = "errors:";

/// Les contextes où l'adresse du serveur se corrige sur place.
fn address_context(context: ProblemContext) -> bool {
    matches!(
        context,
        ProblemContext::Connect | ProblemContext::Pairing | ProblemContext::SignIn
    )
}

fn available(key: ProblemActionKey, context: ProblemContext, can: &ProblemAvailability) -> bool {
    use ProblemActionKey as A;
    let yes = |flag: Option<bool>| flag == Some(true);
    match key {
        A::Retry => can.can_retry != Some(false),
        A::LowerQuality => yes(can.can_lower_quality),
        A::OtherVersion => yes(can.has_other_version),
        A::WithoutSubtitles => yes(can.subtitles_active),
        A::PlayOnline => yes(can.can_play_online),
        A::OfflineLibrary => yes(can.has_offline_library),
        A::EditAddress => address_context(context),
        A::Back => can.can_go_back != Some(false),
        A::OpenSettings => yes(can.can_open_settings),
        A::Rejoin => yes(can.can_rejoin),
        A::SwitchProfile => yes(can.can_switch_profile),
        A::GoOnline | A::SignIn | A::ManageOffline | A::PlayHere | A::Dismiss => true,
    }
}

fn action_label_key(key: ProblemActionKey, context: ProblemContext) -> String {
    if key == ProblemActionKey::Back && is_playback_context(context) {
        return format!("{NS}actionBackToDetails");
    }
    format!("{NS}{}", action_label(key))
}

/// `DescribeProblemInput`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields)]
pub struct DescribeProblemInput {
    pub cause: ProblemCause,
    pub context: ProblemContext,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub availability: Option<ProblemAvailability>,
    /// Les lignes techniques (`problem_details`), repliées sous « Détails ».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<ProblemDetail>>,
    /// Valeurs des phrases : `measured` / `needed` (Mb/s) pour un débit mesuré.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<ProblemValues>,
    /// Imposer une forme (un bandeau là où le contexte voudrait un écran, par exemple).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presentation: Option<ProblemPresentation>,
}

/// `describeProblem`.
pub fn describe_problem(input: &DescribeProblemInput) -> ProblemModel {
    let entry = cause_entry(input.cause);
    let can = input.availability.clone().unwrap_or_default();
    let values = input.values.clone().unwrap_or_default();
    let actions = entry
        .actions
        .iter()
        .copied()
        .filter(|key| available(*key, input.context, &can))
        .take(MAX_PROBLEM_ACTIONS)
        .map(|key| ProblemAction {
            key,
            label_key: action_label_key(key, input.context),
        })
        .collect();
    let measured = input.cause == ProblemCause::BandwidthTooLow
        && values.contains_key("measured")
        && values.contains_key("needed");
    let playback = is_playback_context(input.context);
    let hint = entry.playback_hint.filter(|_| playback).or(entry.hint);
    let reason = entry.playback_reason.filter(|_| playback).unwrap_or(entry.reason);
    ProblemModel {
        cause: input.cause,
        context: input.context,
        icon: entry.icon,
        title_key: format!("{NS}{}", context_title(input.context)),
        reason_key: format!("{NS}{}", if measured { "reasonBandwidthMeasured" } else { reason }),
        hint_key: hint.map(|hint| format!("{NS}{hint}")),
        values,
        actions,
        details: input.details.clone().unwrap_or_default(),
        transient: entry.transient,
        code: problem_code(input.context, input.cause),
        severity: problem_severity(input.cause),
        presentation: input
            .presentation
            .unwrap_or_else(|| problem_presentation(input.cause, input.context)),
    }
}

/// La forme de chaque contexte (`CONTEXT_PRESENTATION`).
fn context_presentation(context: ProblemContext) -> ProblemPresentation {
    use ProblemContext as X;
    match context {
        X::PlaybackStart | X::PlaybackStopped | X::OfflinePlayback | X::Cast => ProblemPresentation::Card,
        X::Page | X::Connect | X::SignIn | X::Pairing | X::Extension | X::Profile | X::Screen => {
            ProblemPresentation::Screen
        }
        X::Action | X::WatchTogether | X::OfflineTransfer | X::Notifications | X::PictureInPicture => {
            ProblemPresentation::Banner
        }
    }
}

/// `problemSeverity` : la sienne, sinon ambre si elle se répare seule, rouge sinon.
pub fn problem_severity(cause: ProblemCause) -> ProblemSeverity {
    let entry = cause_entry(cause);
    entry.severity.unwrap_or(if entry.transient {
        ProblemSeverity::Warning
    } else {
        ProblemSeverity::Error
    })
}

/// `problemPresentation` : celle que la cause impose, sinon celle du contexte.
pub fn problem_presentation(cause: ProblemCause, context: ProblemContext) -> ProblemPresentation {
    cause_entry(cause)
        .presentation
        .unwrap_or_else(|| context_presentation(context))
}

/// `problemCode` : « playbackStart/transcodeFailed » — jamais traduit, jamais renommé.
pub fn problem_code(context: ProblemContext, cause: ProblemCause) -> String {
    format!("{}/{}", wire_name(&context), wire_name(&cause))
}

fn parse_name<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_value(Value::String(name.to_owned())).ok()
}

/// `parseProblemCode` : un code relu (rapport, ancienne version, autre plateforme) — ce qu'on en
/// reconnaît ; un code inconnu devient « erreur inattendue » dans une page.
pub fn parse_problem_code(code: &str) -> (ProblemContext, ProblemCause) {
    let (raw_context, raw_cause) = match code.split_once('/') {
        // `split("/", 2)` : ce qui suit un second « / » est perdu.
        Some((context, rest)) => (context, rest.split('/').next().unwrap_or_default()),
        None => ("page", code),
    };
    (
        parse_name(raw_context).unwrap_or(ProblemContext::Page),
        parse_name(raw_cause).unwrap_or(ProblemCause::Unknown),
    )
}
