//! Domaine `setup` : l'assistant d'installation — sa vue, ses transitions, ses appels.

pub use tentacle_core::setup::flow::{SetupPath, SetupSelection, SetupStep};
pub use tentacle_core::setup::model::{ExistingLibrary, LibraryPlan, WizardLocale};
pub use tentacle_core::setup::view::{SetupHelpView, WizardDataView, WizardPhaseView, WizardView};
pub use tentacle_core::setup::wizard::{WizardAction, WizardPatch};
pub use tentacle_core::setup::{
    SetupAnswer, SetupIntent, SetupRulesAnswer, SetupRulesIntent, SetupServerAnswer, SetupServerIntent,
    SetupStepsAnswer, SetupStepsIntent,
};
