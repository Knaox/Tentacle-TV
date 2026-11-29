//! La VUE de l'assistant : ce que l'interface dessine, prêt à afficher —
//! l'écran, son numéro, la progression, les cinq grandes étapes, le retour
//! permis, l'aide de l'écran, le Jellyfin choisi. L'interface n'en calcule
//! rien (N1) ; le mot de passe n'en sort jamais.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::flow::{SetupPath, SetupSelection, SetupStep, previous_step};
use super::help::{setup_doc_url, setup_help, setup_help_topic, step_key};
use super::model::{WIZARD_PHASES, creates_libraries, phase_state, shows_chosen_server};
use super::wizard::{WizardData, WizardState};

/// « Besoin d'aide ? » : les clés i18n des questions et la page du site.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupHelpView {
    /// `help_<étape>_<id>` : ajouter `_q` (question) et `_a` (réponse).
    pub keys: Vec<String>,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub topic: Option<crate::wire::FixedStr>,
    pub url: Option<String>,
}

pub fn help_view(step: SetupStep, no_libraries: bool, packaging: Option<&str>, language: &str) -> SetupHelpView {
    let topic = setup_help_topic(step, no_libraries, packaging);
    SetupHelpView {
        keys: setup_help(step)
            .iter()
            .map(|id| format!("help_{}_{id}", step_key(step)))
            .collect(),
        topic,
        url: topic.and_then(|topic| setup_doc_url(topic, language)),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WizardPhaseView {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub phase: crate::wire::FixedStr,
    /// `done`, `current`, `upcoming`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub state: crate::wire::FixedStr,
}

/// Les données de l'assistant, sans le mot de passe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WizardView {
    pub step: SetupStep,
    pub steps: Vec<SetupStep>,
    /// Le numéro de l'écran (à partir de 1) et le nombre d'écrans du parcours.
    pub index: usize,
    pub length: usize,
    /// L'écran où « Retour » mène ; `null` : pas de retour.
    pub back: Option<SetupStep>,
    pub phases: Vec<WizardPhaseView>,
    pub help: SetupHelpView,
    pub path: Option<SetupPath>,
    pub selection: Option<SetupSelection>,
    pub shows_chosen_server: bool,
    pub creates_libraries: bool,
    pub no_libraries: bool,
    /// Le compte du Jellyfin est en mémoire (sinon l'écran du parcours le redemande).
    pub has_credentials: bool,
    pub username: Option<String>,
    #[ts(type = "unknown")]
    pub context: Option<Value>,
    pub data: WizardDataView,
}

/// `WizardData` moins le mot de passe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WizardDataView {
    pub locale: super::model::WizardLocale,
    pub existing: Vec<super::model::ExistingLibrary>,
    pub plans: Vec<super::model::LibraryPlan>,
    #[ts(type = "unknown")]
    pub outcomes: Option<Value>,
    pub advice: Option<super::wizard::AdviceChoice>,
    #[ts(type = "unknown")]
    pub advice_outcomes: Option<Value>,
    /// `pending` (pas encore faite), `failed` (faite sans succès), `done`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub segments_state: crate::wire::FixedStr,
    #[ts(type = "unknown")]
    pub segments: Option<Value>,
    #[ts(type = "unknown")]
    pub session: Option<Value>,
    pub needs_code: bool,
    pub code_reason: Option<String>,
    pub client_url: String,
}

fn data_view(data: &WizardData) -> WizardDataView {
    let (segments_state, segments) = match &data.segments {
        None => ("pending", None),
        Some(None) => ("failed", None),
        Some(Some(value)) => ("done", Some(value.clone())),
    };
    WizardDataView {
        locale: data.locale.clone(),
        existing: data.existing.clone(),
        plans: data.plans.clone(),
        outcomes: data.outcomes.clone(),
        advice: data.advice.clone(),
        advice_outcomes: data.advice_outcomes.clone(),
        segments_state,
        segments,
        session: data.session.clone(),
        needs_code: data.needs_code,
        code_reason: data.code_reason.clone(),
        client_url: data.client_url.clone(),
    }
}

pub fn wizard_view(state: &WizardState, language: &str) -> WizardView {
    let read = state.data.context_read();
    let steps = state.data.steps();
    let path = read.as_ref().and_then(|c| c.path());
    let no_libraries = read.as_ref().and_then(|c| c.flow.no_libraries).unwrap_or(false);
    let packaging = state
        .data
        .context
        .as_ref()
        .and_then(|c| c.get("packaging"))
        .and_then(Value::as_str);
    let length = super::flow::setup_flow_length(&super::model::flow_shape(state.data.needs_code, read.as_ref()));
    WizardView {
        step: state.step,
        index: steps.iter().position(|s| *s == state.step).unwrap_or(0) + 1,
        length,
        back: previous_step(&steps, state.step),
        phases: WIZARD_PHASES
            .iter()
            .map(|phase| WizardPhaseView {
                phase,
                state: phase_state(phase, state.step),
            })
            .collect(),
        help: help_view(state.step, no_libraries, packaging, language),
        path,
        selection: read.as_ref().and_then(|c| c.flow.selection.clone()),
        shows_chosen_server: shows_chosen_server(state.step, path, no_libraries),
        creates_libraries: creates_libraries(read.as_ref()),
        no_libraries,
        has_credentials: state.data.credentials.is_some(),
        username: state.data.credentials.as_ref().map(|c| c.username.clone()),
        context: state.data.context.clone(),
        data: data_view(&state.data),
        steps,
    }
}
