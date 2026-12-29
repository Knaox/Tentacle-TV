//! MOI, ET CE QUI SE RÈGLE ICI — qui est ouvert, chez quel serveur, et chaque entrée des réglages qui existe pour cette
//! session : son identifiant, et la portée où elle se garde vraiment (« Compte », « Cet appareil »). Une entrée absente
//! n'existe pas : ni ligne, ni place vide.
//!
//! La grammaire est celle du catalogue partagé (`settings_catalog/mobile.json`), leur rangement celui de `plan`. La plateforme ne dit que ce qu'elle seule sait.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::plan::{HandheldGroup, groups_of};
use crate::accounts::settings_abilities::settings_abilities;
use crate::accounts::settings_catalog::{
    SettingsCatalogContext, SettingsRequirement, settings_catalog, visible_settings_groups,
};
use crate::accounts::settings_scope::{SettingScope, ShownScope, setting_scopes};
use crate::capabilities::registry;
use crate::connectivity;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::FAMILY_PROFILES;
use crate::family::profile_session::PROFILE_SESSION_KEY;
use crate::family::server::server_family_entry_shown;
use crate::family::who;
use crate::library::remote::libraries::futures_pair;
use crate::offline::runtime::surface;
use crate::session::{Provider, SessionMode};

/// Ce que seule la plateforme sait. Un champ absent vaut « non ».
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct HandheldFacts {
    /// L'app montre sa navigation locale.
    pub offline: bool,
    /// Le verre du système est possible ici.
    pub liquid_glass: bool,
    pub advanced_player: bool,
    /// Le lecteur a des options sur cette plateforme.
    pub player_options: bool,
    pub boot_intro: bool,
    /// L'appareil sait montrer un transfert en direct.
    pub live_transfers: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HandheldHere {
    pub name: String,
    /// Le serveur tel qu'on le reconnaît : son hôte, sans protocole ni chemin.
    pub server: String,
    pub admin: bool,
    /// Un Jellyfin seul, sans serveur Tentacle.
    pub direct: bool,
    /// L'app est ouverte au nom d'un autre profil de la famille.
    pub profile_session: bool,
    /// Chaque entrée qui existe ici → où elle se garde (`null` : ce n'est pas un réglage).
    pub entries: BTreeMap<String, Option<ShownScope>>,
    /// Les pages qui les portent, par groupe.
    pub groups: Vec<HandheldGroup>,
}

/// Est-ce le compte de l'appareil, et non un autre profil de la famille ?
pub async fn personal(context: &CoreContext) -> bool {
    let marker = context.services.store.get(PROFILE_SESSION_KEY).await;
    marker.ok().flatten().is_none()
}

/// `https://tv.exemple.fr/jellyfin` → `tv.exemple.fr`. PUR.
fn host_of(address: &str) -> String {
    let bare = address.split_once("://").map_or(address, |(_, rest)| rest);
    bare.split('/').next().unwrap_or_default().to_owned()
}

/// En direct, ce que seul un serveur Tentacle sait faire, et que le catalogue ne dit pas de lui-même. PUR.
fn served(id: &str, mode: Option<SessionMode>, devices: bool) -> bool {
    match (id, mode) {
        ("mediaLanguages" | "deleteAccount" | "invites" | "sessions", Some(SessionMode::Direct)) => false,
        ("devices", _) => devices,
        _ => true,
    }
}

/// Les entrées visibles, et leur portée. PUR.
fn entries_of(
    catalog: &SettingsCatalogContext,
    scopes: &BTreeMap<String, SettingScope>,
    mode: Option<SessionMode>,
    devices: bool,
) -> BTreeMap<String, Option<ShownScope>> {
    let sections = &settings_catalog().sections;
    let shown = sections
        .iter()
        .flat_map(|section| visible_settings_groups(section, catalog))
        .flat_map(|group| group.entries);
    shown
        .filter(|entry| scopes.get(&entry.id).is_none_or(|scope| scope.available) && served(&entry.id, mode, devices))
        .map(|entry| {
            let scope = scopes.get(&entry.id).and_then(|scope| scope.scope);
            (entry.id, scope)
        })
        .collect()
}

pub async fn here(context: &CoreContext, facts: &HandheldFacts) -> Result<HandheldHere, Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let mode = Some(session.mode);
    let provider = context.capabilities.provider_of(&FAMILY_PROFILES, context);
    // Hors ligne, rien de tout cela ne paraît : rien à demander au serveur.
    let (mut abilities, family_entry, offer) = if facts.offline {
        (Vec::new(), Some(false), None)
    } else {
        let entry = async {
            match provider {
                Some(Provider::Tentacle) => server_family_entry_shown(context).await,
                _ => None,
            }
        };
        let offer = async { who::offer(context).await.ok() };
        let (abilities, (entry, offer)) = futures_pair(settings_abilities(context), futures_pair(entry, offer)).await;
        (abilities, entry, offer)
    };
    let feature = |key: &str| {
        let known = registry().into_iter().find(|feature| feature.key == key);
        known.is_some_and(|feature| context.capabilities.provider_of(feature, context).is_some())
    };
    // Une TV ou un appareil se relie par le serveur, ou par la connexion rapide de Jellyfin.
    let devices = feature("account.quickConnect") || feature("account.pairTv");
    if session.mode == SessionMode::Direct {
        abilities.push(SettingsRequirement::PairDevices);
    }
    let surface = surface::view(context).await;
    let profile_session = !personal(context).await;
    let family = provider.is_some();
    let catalog = SettingsCatalogContext {
        platform: "mobile".to_owned(),
        capabilities: context.capabilities.server().into_iter().map(str::to_owned).collect(),
        offline: facts.offline,
        is_admin: session.user.is_admin && !profile_session,
        offline_visible: surface.visible,
        can_go_offline: surface.visible && !connectivity::offline_now(context),
        family,
        family_entry: family_entry.or(Some(family)),
        can_switch_profile: offer.as_ref().is_some_and(|offer| offer.can_switch),
        launch_asked: Some(offer.as_ref().is_some_and(|offer| offer.asked)),
        liquid_glass: facts.liquid_glass,
        advanced_engine: facts.advanced_player,
        engine_options: facts.player_options,
        abilities,
        boot_intro: facts.boot_intro,
        live_transfers: facts.live_transfers,
        profile_session,
        ..SettingsCatalogContext::default()
    };
    let scopes = setting_scopes(context, None).await?;
    let entries = entries_of(&catalog, &scopes, mode, devices);
    Ok(HandheldHere {
        name: session.user.name.clone(),
        server: host_of(&session.view().server_url),
        admin: catalog.is_admin,
        direct: session.mode == SessionMode::Direct,
        profile_session,
        groups: groups_of(&entries),
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_is_known_by_its_host() {
        assert_eq!(host_of("https://tv.exemple.fr/jellyfin"), "tv.exemple.fr");
        assert_eq!(host_of("192.168.1.4:8096"), "192.168.1.4:8096");
    }

    #[test]
    fn what_only_a_tentacle_server_keeps_is_not_there_without_one() {
        assert!(!served("mediaLanguages", Some(SessionMode::Direct), true));
        assert!(!served("deleteAccount", Some(SessionMode::Direct), true));
        assert!(served("mediaLanguages", Some(SessionMode::Server), true));
        assert!(!served("devices", Some(SessionMode::Server), false));
    }
}
