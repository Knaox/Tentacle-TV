//! MOI ET LES RÉGLAGES D'UNE APP DE POCHE (téléphone et tablette) : une demande par page, une vue prête, et des gestes qui
//! rendent la page relue. Rien ici n'est neuf : les règles sont celles du compte (`accounts`), de l'accueil
//! (`library::home`) et de la lecture (`playback`), rassemblées pour des écrans qui n'en savent aucune.
//!
//! - `here` : qui est ouvert, et ce qui se règle ici ;
//! - `plan` : quelle page porte chaque réglage ;
//! - `device` : les réglages de cet appareil ;
//! - `playback` : ceux de la lecture, gardés aussi pour le hors ligne ;
//! - `home` et `reco` : l'accueil et ce qu'il recommande ;
//! - `push` : ce dont on veut être prévenu.

pub mod device;
pub mod here;
pub mod home;
pub mod plan;
pub mod playback;
pub mod push;
pub mod reco;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::absent::read::absent_titles;
use crate::library::remote::account::{UserList, user_list_count};
use crate::library::remote::fetch::Remote;
use crate::library::remote::libraries::futures_pair;

/// Combien de titres dans chaque liste ; `null` : on n'a pas pu le savoir.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandheldLists {
    pub watchlist: Option<u32>,
    pub favorites: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum HandheldIntent {
    /// Qui est ouvert, et les réglages qui existent ici.
    HandheldHere {
        #[serde(default)]
        facts: here::HandheldFacts,
    },
    /// Ma liste et les favoris, comptés.
    HandheldLists,
    HandheldPlayback,
    HandheldPlaybackSet {
        change: playback::HandheldPlaybackChange,
    },
    /// L'accueil et ses recommandations (ses rangées : `homeRowsEditor`).
    HandheldHome,
    HandheldHomeSet {
        change: home::HandheldHomeChange,
    },
    HandheldPush,
    HandheldPushSet {
        topic: push::HandheldPushTopic,
        on: bool,
    },
    HandheldPushRegister {
        token: String,
        platform: String,
    },
    HandheldPushTest,
    DeviceSettings,
    DeviceSettingSet {
        change: device::DeviceSettingChange,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum HandheldAnswer {
    HandheldHere(Box<here::HandheldHere>),
    HandheldLists(HandheldLists),
    HandheldPlayback(Box<playback::HandheldPlayback>),
    HandheldPlaybackSet(Box<playback::HandheldPlayback>),
    HandheldHome(Box<home::HandheldHome>),
    HandheldHomeSet(Box<home::HandheldHome>),
    HandheldPush(push::HandheldPush),
    HandheldPushSet(push::HandheldPush),
    HandheldPushRegister,
    /// Combien d'appareils ont reçu l'essai.
    HandheldPushTest(u32),
    DeviceSettings(device::DeviceSettings),
    DeviceSettingSet(device::DeviceSettings),
}

/// Ce que la page de la liste compte aussi : les titres de la bibliothèque, et ceux qui n'y sont pas encore.
async fn count(context: &CoreContext, remote: &Remote, list: UserList) -> Option<u32> {
    let (kept, absent) = futures_pair(user_list_count(remote, list), absent_titles(context, list)).await;
    let absent = u32::try_from(absent.titles.len()).unwrap_or(0);
    Some(kept.ok()?.saturating_add(absent))
}

async fn lists(context: &CoreContext) -> Result<HandheldLists, Refusal> {
    let remote = Remote::open(context)?;
    let (watchlist, favorites) = futures_pair(
        count(context, &remote, UserList::Watchlist),
        count(context, &remote, UserList::Favorites),
    )
    .await;
    Ok(HandheldLists { watchlist, favorites })
}

pub async fn handle(context: &CoreContext, intent: HandheldIntent) -> Result<HandheldAnswer, Refusal> {
    use HandheldAnswer as A;
    use HandheldIntent as I;
    Ok(match intent {
        I::HandheldHere { facts } => A::HandheldHere(Box::new(here::here(context, &facts).await?)),
        I::HandheldLists => A::HandheldLists(lists(context).await?),
        I::HandheldPlayback => A::HandheldPlayback(Box::new(playback::read(context).await?)),
        I::HandheldPlaybackSet { change } => A::HandheldPlaybackSet(Box::new(playback::set(context, change).await?)),
        I::HandheldHome => A::HandheldHome(Box::new(home::read(context).await?)),
        I::HandheldHomeSet { change } => A::HandheldHomeSet(Box::new(home::set(context, change).await?)),
        I::HandheldPush => A::HandheldPush(push::read(context).await?),
        I::HandheldPushSet { topic, on } => A::HandheldPushSet(push::set(context, topic, on).await?),
        I::HandheldPushRegister { token, platform } => {
            push::register(context, &token, &platform).await?;
            A::HandheldPushRegister
        }
        I::HandheldPushTest => A::HandheldPushTest(push::test(context).await?),
        I::DeviceSettings => A::DeviceSettings(device::settings(context).await?),
        I::DeviceSettingSet { change } => A::DeviceSettingSet(device::set(context, &change).await?),
    })
}
