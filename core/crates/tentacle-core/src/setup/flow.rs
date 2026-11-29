//! Le PARCOURS de l'assistant d'installation, lu côté client — portage de
//! `packages/shared/src/setupWizard/setupFlowContract.ts` (parité :
//! `core/parity/setup/flow.cases.json`). Le serveur le fait respecter ; le
//! client l'affiche : les écrans, leur numéro, le retour en arrière.
//!
//! Deux parcours, fixés par le Jellyfin CHOISI : `fresh` (compte CRÉÉ, puis
//! bibliothèques) et `configured` (connexion, puis réglages conseillés — et
//! l'écran des bibliothèques seulement s'il n'en avait AUCUNE). Puis la clé
//! TMDB si le serveur la propose, le récapitulatif, l'installation, l'accès à
//! distance, la fin.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Les écrans de l'assistant (les noms traversent : jamais renommés).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SetupStep {
    Welcome,
    Code,
    Jellyfin,
    Account,
    Libraries,
    SignIn,
    Recommended,
    Tmdb,
    Recap,
    Apply,
    Remote,
    Done,
}

impl SetupStep {
    /// Dans l'ordre de `SETUP_HELP` (setupHelp.ts).
    pub const ALL: [SetupStep; 12] = [
        Self::Welcome,
        Self::Code,
        Self::Jellyfin,
        Self::Account,
        Self::SignIn,
        Self::Libraries,
        Self::Recommended,
        Self::Tmdb,
        Self::Recap,
        Self::Apply,
        Self::Remote,
        Self::Done,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SetupPath {
    Fresh,
    Configured,
}

/// Ce qui fixe la liste des écrans (`SetupFlowShape`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SetupFlowShape {
    pub needs_code: bool,
    pub path: Option<SetupPath>,
    #[serde(default)]
    #[ts(optional)]
    pub no_libraries: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub asks_tmdb: Option<bool>,
}

/// Le Jellyfin choisi, tel que le serveur l'a sondé (`SetupSelection`) — ce que le client en lit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SetupSelection {
    pub url: String,
    pub server_id: String,
    pub server_name: String,
    pub version: String,
    pub in_stack: bool,
    pub path: SetupPath,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub no_libraries: Option<bool>,
}

/// Ce que le serveur tient du parcours (`SetupFlowState`), réduit à ce que les règles lisent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SetupFlowState {
    pub database_pending: bool,
    pub selection: Option<SetupSelection>,
    pub linked: bool,
    #[serde(default)]
    #[ts(optional)]
    pub no_libraries: Option<bool>,
}

const FRESH: [SetupStep; 2] = [SetupStep::Account, SetupStep::Libraries];
const CONFIGURED: [SetupStep; 2] = [SetupStep::SignIn, SetupStep::Recommended];
const CONFIGURED_EMPTY: [SetupStep; 3] = [SetupStep::SignIn, SetupStep::Libraries, SetupStep::Recommended];
const TAIL: [SetupStep; 4] = [SetupStep::Recap, SetupStep::Apply, SetupStep::Remote, SetupStep::Done];

/// Les écrans propres à un parcours (vide ou non, pour le configuré).
pub fn path_only_steps(path: SetupPath, no_libraries: bool) -> &'static [SetupStep] {
    match path {
        SetupPath::Fresh => &FRESH,
        SetupPath::Configured if no_libraries => &CONFIGURED_EMPTY,
        SetupPath::Configured => &CONFIGURED,
    }
}

fn head(shape: &SetupFlowShape) -> Vec<SetupStep> {
    let mut steps = vec![SetupStep::Welcome];
    if shape.needs_code {
        steps.push(SetupStep::Code);
    }
    steps.push(SetupStep::Jellyfin);
    steps
}

fn tail(shape: &SetupFlowShape) -> Vec<SetupStep> {
    let mut steps = Vec::new();
    if shape.asks_tmdb == Some(true) {
        steps.push(SetupStep::Tmdb);
    }
    steps.extend(TAIL);
    steps
}

/// Les écrans du parcours, dans l'ordre. Sans Jellyfin choisi : jusqu'à « Jellyfin ».
pub fn setup_flow_steps(shape: &SetupFlowShape) -> Vec<SetupStep> {
    let mut steps = head(shape);
    if let Some(path) = shape.path {
        steps.extend_from_slice(path_only_steps(path, shape.no_libraries == Some(true)));
        steps.extend(tail(shape));
    }
    steps
}

/// Le nombre d'écrans : le même pour les deux parcours, connu avant le choix.
pub fn setup_flow_length(shape: &SetupFlowShape) -> usize {
    let middle = match shape.path {
        Some(path) => path_only_steps(path, shape.no_libraries == Some(true)).len(),
        None => FRESH.len(),
    };
    head(shape).len() + middle + tail(shape).len()
}

/// Le premier écran d'un parcours, juste après le choix du Jellyfin.
pub fn path_entry(path: SetupPath) -> SetupStep {
    path_only_steps(path, false)[0]
}

/// L'étape où en est le serveur : où reprendre. Base fermée : l'accueil.
pub fn setup_stage(state: &SetupFlowState) -> SetupStep {
    if state.database_pending {
        return SetupStep::Welcome;
    }
    let Some(selection) = &state.selection else {
        return SetupStep::Jellyfin;
    };
    if !state.linked {
        return path_entry(selection.path);
    }
    path_only_steps(selection.path, state.no_libraries == Some(true))[1]
}

/// On ne revient pas en arrière depuis ces écrans : ce qu'ils ont fait est fait.
pub fn no_back(step: SetupStep) -> bool {
    matches!(
        step,
        SetupStep::Welcome | SetupStep::Apply | SetupStep::Remote | SetupStep::Done
    )
}

/// L'écran d'avant, DANS le parcours ; `None` : pas de retour.
pub fn previous_step(steps: &[SetupStep], step: SetupStep) -> Option<SetupStep> {
    let index = steps.iter().position(|s| *s == step)?;
    if index == 0 || no_back(step) {
        return None;
    }
    let previous = steps[index - 1];
    // Du code à l'accueil, oui ; d'après la session ouverte, non.
    let session = matches!(previous, SetupStep::Welcome | SetupStep::Code);
    (!session || step == SetupStep::Code).then_some(previous)
}

/// L'écran d'après, DANS le parcours ; `None` : le dernier, ou hors parcours.
pub fn next_step(steps: &[SetupStep], step: SetupStep) -> Option<SetupStep> {
    let index = steps.iter().position(|s| *s == step)?;
    steps.get(index + 1).copied()
}

/// Le geste appartient-il au parcours en cours ? (`setupActionAllowed`)
pub fn setup_action_allowed(action: &str, state: &SetupFlowState) -> bool {
    if state.database_pending {
        return false;
    }
    let path = state.selection.as_ref().map(|selection| selection.path);
    match action {
        "select" | "detectJellyfin" | "installJellyfin" | "startJellyfin" => true,
        "initialize" => path == Some(SetupPath::Fresh) && !state.linked,
        "connect" => path == Some(SetupPath::Configured),
        "browse" | "createLibraries" | "pickFolder" => {
            state.linked
                && (path == Some(SetupPath::Fresh)
                    || (path == Some(SetupPath::Configured) && state.no_libraries == Some(true)))
        }
        "advice" => path == Some(SetupPath::Configured) && state.linked,
        "verify" | "readLibraries" | "segments" | "tmdb" | "complete" => state.linked,
        _ => false,
    }
}
