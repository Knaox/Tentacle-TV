//! Domaine `appUpdate` : les mises à jour du bureau — la vue, le geste, le plan du pilote.

pub use tentacle_core::app_update::kinds::{
    ButtonAction as AppUpdateButton, InstallChannel, Phase as AppUpdatePhase, Prompt as AppUpdatePrompt,
};
pub use tentacle_core::app_update::manifest::{Level as AppUpdateLevel, Localized as AppUpdateLocalized};
pub use tentacle_core::app_update::view::AppUpdateView;
pub use tentacle_core::app_update::{
    AppUpdateAction, AppUpdateAnswer, AppUpdateAsset, AppUpdateCommand, AppUpdateEvent, AppUpdateIntent, AppUpdatePlan,
    FeedTold,
};
