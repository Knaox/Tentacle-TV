//! L'ÉTAT de l'assistant et ses transitions — portage de
//! `apps/web/src/components/setupWizard/wizardState.ts` (parité :
//! `core/parity/setup/wizard.cases.json`). Chaque déplacement est jugé contre
//! le parcours EN COURS : on ne va, n'avance et ne revient que vers un écran
//! de ce parcours, jamais vers celui d'un autre, même par un appel direct.
//!
//! Le mot de passe ne vit qu'ICI, en mémoire du cœur : jamais stocké, jamais
//! rendu dans une vue (`view` ne dit que s'il est là).

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::flow::{SetupStep, next_step, path_entry, previous_step, setup_flow_steps};
use super::model::{ContextRead, ExistingLibrary, LibraryPlan, WizardLocale, flow_shape};

fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "SetupCredentials")]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

/// Ce que l'administrateur a coché aux réglages conseillés (rien : « Passer »).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "SetupAdviceChoice")]
pub struct AdviceChoice {
    pub segments: bool,
    pub actions: Vec<String>,
    pub ids: Vec<String>,
}

/// Ce que l'assistant a appris en chemin (`WizardData`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SetupWizardData")]
pub struct WizardData {
    #[ts(type = "unknown")]
    pub context: Option<Value>,
    pub credentials: Option<Credentials>,
    pub locale: WizardLocale,
    pub existing: Vec<ExistingLibrary>,
    pub plans: Vec<LibraryPlan>,
    #[ts(type = "unknown")]
    pub outcomes: Option<Value>,
    pub advice: Option<AdviceChoice>,
    #[ts(type = "unknown")]
    pub advice_outcomes: Option<Value>,
    /// Absent : pas encore faite ; `null` : faite sans succès ; sinon son résultat.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    #[ts(type = "unknown", optional)]
    pub segments: Option<Option<Value>>,
    #[ts(type = "unknown")]
    pub session: Option<Value>,
    pub needs_code: bool,
    pub code_reason: Option<String>,
    pub client_url: String,
}

impl WizardData {
    pub fn initial(locale: WizardLocale) -> Self {
        Self {
            context: None,
            credentials: None,
            locale,
            existing: Vec::new(),
            plans: Vec::new(),
            outcomes: None,
            advice: None,
            advice_outcomes: None,
            segments: None,
            session: None,
            needs_code: true,
            code_reason: None,
            client_url: String::new(),
        }
    }

    pub fn context_read(&self) -> Option<ContextRead> {
        self.context.as_ref().and_then(ContextRead::parse)
    }

    pub fn steps(&self) -> Vec<SetupStep> {
        setup_flow_steps(&flow_shape(self.needs_code, self.context_read().as_ref()))
    }

    /// Ce qui ne vaut que pour UN Jellyfin : oublié quand on en choisit un autre.
    fn forget_server(&mut self) {
        self.credentials = None;
        self.existing.clear();
        self.plans.clear();
        self.outcomes = None;
        self.advice = None;
        self.advice_outcomes = None;
        self.segments = None;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "SetupWizardState")]
pub struct WizardState {
    pub step: SetupStep,
    pub data: WizardData,
}

/// Une retouche des données : un champ absent ne change pas.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SetupWizardPatch")]
pub struct WizardPatch {
    #[serde(default, deserialize_with = "present")]
    #[ts(type = "unknown", optional)]
    pub context: Option<Option<Value>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<Credentials>", optional = nullable)]
    pub credentials: Option<Option<Credentials>>,
    #[ts(optional)]
    pub locale: Option<WizardLocale>,
    #[ts(optional)]
    pub existing: Option<Vec<ExistingLibrary>>,
    #[ts(optional)]
    pub plans: Option<Vec<LibraryPlan>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(type = "unknown", optional)]
    pub outcomes: Option<Option<Value>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<AdviceChoice>", optional = nullable)]
    pub advice: Option<Option<AdviceChoice>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(type = "unknown", optional)]
    pub advice_outcomes: Option<Option<Value>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(type = "unknown", optional)]
    pub segments: Option<Option<Value>>,
    #[serde(default, deserialize_with = "present")]
    #[ts(type = "unknown", optional)]
    pub session: Option<Option<Value>>,
    #[ts(optional)]
    pub needs_code: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    #[ts(as = "Option<String>", optional = nullable)]
    pub code_reason: Option<Option<String>>,
    #[ts(optional)]
    pub client_url: Option<String>,
}

fn apply_patch(data: &mut WizardData, patch: WizardPatch) {
    macro_rules! set {
        ($($field:ident),*) => { $(if let Some(value) = patch.$field { data.$field = value; })* };
    }
    set!(
        context,
        credentials,
        locale,
        existing,
        plans,
        outcomes,
        advice,
        advice_outcomes,
        session,
        needs_code,
        code_reason,
        client_url
    );
    if let Some(segments) = patch.segments {
        data.segments = Some(segments);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export, rename = "SetupWizardAction")]
pub enum WizardAction {
    Patch {
        data: Box<WizardPatch>,
    },
    Go {
        step: SetupStep,
    },
    Next,
    Back,
    /// Une session ouverte : le contexte, et l'écran où reprendre.
    Enter {
        #[ts(type = "unknown")]
        context: Value,
        step: SetupStep,
    },
    /// Le Jellyfin choisi : le contexte rendu par le serveur.
    Choose {
        #[ts(type = "unknown")]
        context: Value,
    },
}

/// Aller à `step` s'il appartient au parcours de `data` ; sinon, rester (données gardées).
fn move_to(state: &WizardState, data: WizardData, step: Option<SetupStep>) -> WizardState {
    match step.filter(|step| data.steps().contains(step)) {
        Some(step) => WizardState { step, data },
        None => WizardState { step: state.step, data },
    }
}

fn client_url_of(context: &Value) -> String {
    context
        .get("jellyfin")
        .and_then(|jellyfin| jellyfin.get("clientUrl"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn selection_url(context: Option<&Value>) -> Option<String> {
    context
        .and_then(|c| c.pointer("/flow/selection/url"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

pub fn wizard_reduce(state: &WizardState, action: WizardAction) -> WizardState {
    match action {
        WizardAction::Patch { data: patch } => {
            let mut data = state.data.clone();
            apply_patch(&mut data, *patch);
            WizardState { step: state.step, data }
        }
        WizardAction::Go { step } => move_to(state, state.data.clone(), Some(step)),
        WizardAction::Next => move_to(state, state.data.clone(), next_step(&state.data.steps(), state.step)),
        WizardAction::Back => move_to(
            state,
            state.data.clone(),
            previous_step(&state.data.steps(), state.step),
        ),
        WizardAction::Enter { context, step } => {
            let mut data = state.data.clone();
            data.client_url = client_url_of(&context);
            data.context = Some(context);
            // Un écran de reprise hors parcours : le choix du Jellyfin, qui le dira.
            let target = if data.steps().contains(&step) {
                step
            } else {
                SetupStep::Jellyfin
            };
            move_to(state, data, Some(target))
        }
        WizardAction::Choose { context } => {
            let mut data = state.data.clone();
            // Un AUTRE Jellyfin : ce qui avait été préparé pour l'ancien ne vaut plus.
            if selection_url(data.context.as_ref()) != selection_url(Some(&context)) {
                data.forget_server();
            }
            data.client_url = client_url_of(&context);
            let path = ContextRead::parse(&context).and_then(|c| c.path());
            data.context = Some(context);
            move_to(state, data, path.map(path_entry))
        }
    }
}
