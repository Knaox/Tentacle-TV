//! L'ASSISTANT D'INSTALLATION côté client — le parcours tenu par le serveur
//! (`flow`), lu et affiché ; l'aide de chaque écran (`help`) ; la règle des
//! écrans (`model`) ; l'état de l'assistant et ses transitions (`wizard`),
//! gardé en mémoire du cœur ; la VUE que l'interface dessine (`view`).
//!
//! Portage à l'identique de `packages/shared/src/setupWizard/` et
//! d'`apps/web/src/components/setupWizard/{wizardModel,wizardState,
//! wizardPhases}.ts` (parité sur `core/parity/setup/`).

pub mod api;
pub mod apply;
pub mod door_account;
pub mod door_server;
mod door_session;
mod door_steps;
pub mod flow;
pub mod help;
pub mod model;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_server;
#[cfg(test)]
mod tests_wizard;
pub mod view;
pub mod wizard;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
pub use door_server::{SetupServerAnswer, SetupServerIntent};
pub use door_steps::{SetupStepsAnswer, SetupStepsIntent};
use flow::{
    SetupFlowShape, SetupFlowState, SetupStep, setup_action_allowed, setup_flow_length, setup_flow_steps, setup_stage,
};
use view::{SetupHelpView, WizardView, help_view};
use wizard::{WizardAction, WizardData, WizardState, wizard_reduce};

/// Ce qu'on demande au domaine : ses règles, ou un appel au serveur.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum SetupIntent {
    Rules(Box<SetupRulesIntent>),
    Server(Box<SetupServerIntent>),
    Steps(Box<SetupStepsIntent>),
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum SetupAnswer {
    Rules(Box<SetupRulesAnswer>),
    Server(Box<SetupServerAnswer>),
    Steps(Box<SetupStepsAnswer>),
}

/// Les règles de l'assistant, et son état en mémoire.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum SetupRulesIntent {
    /// Les écrans d'un parcours, et leur nombre.
    #[serde(rename = "flow")]
    Flow {
        #[serde(flatten)]
        shape: SetupFlowShape,
    },
    /// Où reprendre d'après ce que tient le serveur.
    #[serde(rename = "stage")]
    Stage { flow: SetupFlowState },
    /// Un geste appartient-il au parcours en cours ?
    #[serde(rename = "actionAllowed")]
    ActionAllowed { action: String, flow: SetupFlowState },
    /// « Besoin d'aide ? » d'un écran.
    #[serde(rename = "help")]
    Help {
        step: SetupStep,
        #[serde(default, rename = "noLibraries")]
        no_libraries: bool,
        #[serde(default)]
        packaging: Option<String>,
        language: String,
    },
    /// Repartir d'un assistant neuf (langue du navigateur, code demandé ou non).
    #[serde(rename = "wizardStart")]
    WizardStart {
        #[serde(default, rename = "browserLanguage")]
        browser_language: Option<String>,
        #[serde(default = "yes", rename = "needsCode")]
        needs_code: bool,
    },
    /// La vue de l'assistant tel qu'il est.
    #[serde(rename = "wizard")]
    Wizard {
        #[serde(default)]
        language: Option<String>,
    },
    /// Une transition, puis la vue.
    #[serde(rename = "wizardAction")]
    WizardAction {
        action: Box<WizardAction>,
        #[serde(default)]
        language: Option<String>,
    },
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, rename = "SetupFlowSteps")]
pub struct FlowSteps {
    pub steps: Vec<SetupStep>,
    pub length: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum SetupRulesAnswer {
    #[serde(rename = "flow")]
    Flow(FlowSteps),
    #[serde(rename = "stage")]
    Stage(SetupStep),
    #[serde(rename = "actionAllowed")]
    ActionAllowed(bool),
    #[serde(rename = "help")]
    Help(SetupHelpView),
    #[serde(rename = "wizardStart")]
    WizardStart(WizardView),
    #[serde(rename = "wizard")]
    Wizard(WizardView),
    #[serde(rename = "wizardAction")]
    WizardAction(WizardView),
}

/// L'assistant en cours, dans la mémoire du cœur (jamais dans la base) :
/// son état, et la session ouverte auprès du serveur.
#[derive(Default)]
pub(super) struct SetupMemory {
    wizard: Option<WizardState>,
    link: api::SetupLink,
}

pub(super) fn current(context: &CoreContext) -> WizardState {
    context
        .read_state(|memory: &SetupMemory| memory.wizard.clone())
        .unwrap_or_else(|| WizardState {
            step: SetupStep::Welcome,
            data: WizardData::initial(model::default_locale(None)),
        })
}

pub(super) fn keep(context: &CoreContext, state: WizardState) {
    context.with_state(|memory: &mut SetupMemory| memory.wizard = Some(state));
}

pub async fn handle(context: &CoreContext, intent: SetupIntent) -> Result<SetupAnswer, Refusal> {
    Ok(match intent {
        SetupIntent::Rules(intent) => SetupAnswer::Rules(Box::new(rules(context, *intent))),
        SetupIntent::Server(intent) => SetupAnswer::Server(Box::new(door_server::handle(context, *intent).await?)),
        SetupIntent::Steps(intent) => SetupAnswer::Steps(Box::new(door_steps::handle(context, *intent).await?)),
    })
}

fn rules(context: &CoreContext, intent: SetupRulesIntent) -> SetupRulesAnswer {
    match intent {
        SetupRulesIntent::Flow { shape } => SetupRulesAnswer::Flow(FlowSteps {
            steps: setup_flow_steps(&shape),
            length: setup_flow_length(&shape),
        }),
        SetupRulesIntent::Stage { flow } => SetupRulesAnswer::Stage(setup_stage(&flow)),
        SetupRulesIntent::ActionAllowed { action, flow } => {
            SetupRulesAnswer::ActionAllowed(setup_action_allowed(&action, &flow))
        }
        SetupRulesIntent::Help {
            step,
            no_libraries,
            packaging,
            language,
        } => SetupRulesAnswer::Help(help_view(step, no_libraries, packaging.as_deref(), &language)),
        SetupRulesIntent::WizardStart {
            browser_language,
            needs_code,
        } => {
            let mut data = WizardData::initial(model::default_locale(browser_language.as_deref()));
            data.needs_code = needs_code;
            let state = WizardState {
                step: SetupStep::Welcome,
                data,
            };
            keep(context, state.clone());
            SetupRulesAnswer::WizardStart(view::wizard_view(&state, browser_language.as_deref().unwrap_or("en")))
        }
        SetupRulesIntent::Wizard { language } => SetupRulesAnswer::Wizard(view::wizard_view(
            &current(context),
            language.as_deref().unwrap_or("en"),
        )),
        SetupRulesIntent::WizardAction { action, language } => {
            let next = wizard_reduce(&current(context), *action);
            keep(context, next.clone());
            SetupRulesAnswer::WizardAction(view::wizard_view(&next, language.as_deref().unwrap_or("en")))
        }
    }
}
