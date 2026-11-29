//! Ce que deux écrans de l'assistant PRÉPARENT avec le serveur :
//!
//! - `libraries` : les bibliothèques déjà là (`GET /jellyfin/libraries`) et
//!   celles proposées — « Films » et « Séries », sauf celles qui existent, sur
//!   les dossiers de la pile s'il y en a (`defaultLibraries`) ;
//! - `advice` : les réglages conseillés d'un Jellyfin déjà configuré, d'après
//!   le même rapport que l'administration (`GET /jellyfin/recommended`) et LA
//!   règle du tableau de bord (`admin::attention::advice`).

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::api::{SetupCall, call};
use super::current;
use super::door_session::{link, patch, view};
use super::model::{ExistingLibrary, default_libraries};
use super::view::WizardView;
use crate::admin::attention::advice::{AdviceLocale, JellyfinAdvice, SetupCheck, jellyfin_advice};
use crate::context::CoreContext;
use crate::door::Refusal;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum SetupStepsIntent {
    /// Les bibliothèques : celles qui existent, et celles proposées (noms traduits par l'écran).
    #[serde(rename = "libraries")]
    Libraries {
        movies: String,
        tvshows: String,
        #[serde(default)]
        language: Option<String>,
    },
    /// Les réglages conseillés du Jellyfin choisi, pour la langue retenue.
    #[serde(rename = "advice")]
    Advice,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum SetupStepsAnswer {
    #[serde(rename = "libraries")]
    Libraries(Box<WizardView>),
    #[serde(rename = "advice")]
    Advice(Vec<JellyfinAdvice>),
}

async fn libraries(context: &CoreContext, movies: &str, tvshows: &str) -> Result<(), Refusal> {
    let raw = call(context, &link(context), SetupCall::get("/jellyfin/libraries")).await?;
    let existing: Vec<ExistingLibrary> = serde_json::from_value(raw).unwrap_or_default();
    let state = current(context);
    let read = state.data.context_read();
    let in_stack = read
        .as_ref()
        .and_then(|c| c.flow.selection.as_ref())
        .is_some_and(|s| s.in_stack);
    // Déjà prévues (retour sur l'écran) : on garde ce que l'administrateur a choisi.
    let plans = if state.data.plans.is_empty() {
        default_libraries(read.as_ref(), &existing, movies, tvshows, in_stack)
    } else {
        state.data.plans.clone()
    };
    patch(context, json!({ "existing": existing, "plans": plans }));
    Ok(())
}

async fn advice(context: &CoreContext) -> Result<Vec<JellyfinAdvice>, Refusal> {
    let report = call(context, &link(context), SetupCall::get("/jellyfin/recommended")).await?;
    let checks: Vec<SetupCheck> = report
        .get("checks")
        .and_then(|checks| serde_json::from_value(checks.clone()).ok())
        .unwrap_or_default();
    let locale = current(context).data.locale;
    let locale = AdviceLocale {
        language: locale.language,
        country: locale.country,
    };
    Ok(jellyfin_advice(&checks, &locale))
}

pub async fn handle(context: &CoreContext, intent: SetupStepsIntent) -> Result<SetupStepsAnswer, Refusal> {
    Ok(match intent {
        SetupStepsIntent::Libraries {
            movies,
            tvshows,
            language,
        } => {
            libraries(context, &movies, &tvshows).await?;
            SetupStepsAnswer::Libraries(Box::new(view(context, language.as_deref())))
        }
        SetupStepsIntent::Advice => SetupStepsAnswer::Advice(advice(context).await?),
    })
}
