//! Ce que la porte rend des arrivées dans la bibliothèque (`discovery.*`) :
//! la visite en différé, et les mots d'une annonce.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::additions::{Announcement, check_additions};
use super::additions_format::{
    AnnouncementText, LibItem, PushLang, compose_items, compose_requested, push_target, released_suffix,
};
use super::features::LIBRARY_ADDITIONS;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::Provider;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "DiscoveryGender")]
pub enum Gender {
    M,
    F,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DiscoveryAdditionsIntent {
    /// La visite en différé : ce qui est arrivé depuis la dernière, prêt à annoncer.
    /// Avec un serveur Tentacle, rien n'est regardé : c'est lui qui pousse.
    CheckAdditions {
        #[serde(default)]
        #[ts(optional)]
        lang: Option<PushLang>,
    },
    ComposeItems {
        items: Vec<LibItem>,
        #[serde(default)]
        #[ts(optional)]
        lang: Option<PushLang>,
    },
    ComposeRequested {
        items: Vec<LibItem>,
        #[serde(default)]
        #[ts(optional)]
        lang: Option<PushLang>,
    },
    PushTarget {
        items: Vec<LibItem>,
    },
    ReleasedSuffix {
        gender: Gender,
        plural: bool,
    },
}

/// Ce qu'une visite rend.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiscoveryAdditions {
    /// Faux : la visite n'a pas eu lieu — un serveur Tentacle pousse ses annonces.
    pub checked: bool,
    /// L'annonce à poser, ou `null` : rien de neuf.
    pub announcement: Option<Announcement>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum DiscoveryAdditionsAnswer {
    CheckAdditions(DiscoveryAdditions),
    ComposeItems(AnnouncementText),
    ComposeRequested(AnnouncementText),
    PushTarget(Option<String>),
    ReleasedSuffix(String),
}

pub async fn handle(
    context: &CoreContext,
    intent: DiscoveryAdditionsIntent,
) -> Result<DiscoveryAdditionsAnswer, Refusal> {
    use DiscoveryAdditionsAnswer as A;
    use DiscoveryAdditionsIntent as I;
    Ok(match intent {
        I::CheckAdditions { lang } => {
            A::CheckAdditions(match context.capabilities.provider_of(&LIBRARY_ADDITIONS, context) {
                Some(Provider::Tentacle) => DiscoveryAdditions {
                    checked: false,
                    announcement: None,
                },
                Some(_) => DiscoveryAdditions {
                    checked: true,
                    announcement: check_additions(context, lang.unwrap_or_default()).await?,
                },
                None => return Err(Refusal("no_session")),
            })
        }
        I::ComposeItems { items, lang } => A::ComposeItems(compose_items(&items, lang.unwrap_or_default())),
        I::ComposeRequested { items, lang } => A::ComposeRequested(compose_requested(&items, lang.unwrap_or_default())),
        I::PushTarget { items } => A::PushTarget(push_target(&items)),
        I::ReleasedSuffix { gender, plural } => A::ReleasedSuffix(released_suffix(gender == Gender::F, plural)),
    })
}
