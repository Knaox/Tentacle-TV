//! LES RÉGLAGES ICI — le modèle complet des réglages du web large et du bureau
//! (`/settings/*`), calculé par le moteur : les rubriques et les lignes qui
//! existent ici et maintenant, chacune avec sa portée RÉELLE (`settings_scope`).
//!
//! La plateforme ne dit que ce qu'elle seule sait (`DeviceSettingsFacts` : une
//! coquille de bureau, le verre, la décodeuse, la session graphique…) ; le
//! reste — le mode de la session, ce que le serveur déclare, l'administrateur,
//! la Famille (`family.profiles`) — le moteur le sait lui-même. Une ligne qui
//! n'existe pas dans ce mode (`available: false`) n'est pas rendue.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings_abilities::settings_abilities;
use super::settings_catalog::{
    SettingsCatalogContext, SettingsI18nRef, SettingsRequirement, WideSettingsSearchHit, WideSettingsView,
    search_wide_settings, wide_settings_catalog, wide_settings_view,
};
use super::settings_scope::{SettingScope, setting_scopes};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::FAMILY_PROFILES;
use crate::family::server::server_family_entry_shown;
use crate::session::Provider;

/// Ce que seule la plateforme sait. Un champ absent vaut « non ».
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct DeviceSettingsFacts {
    /// L'app de bureau (coquille ou Dioxus Native) : rien sur le web.
    pub desktop_app: bool,
    /// Le verre natif est possible (macOS 26) ; `liquid_glass` : il est allumé.
    pub glass_toggle: bool,
    pub liquid_glass: bool,
    /// Garder hors ligne existe sur cette plateforme.
    pub downloads: bool,
    #[ts(optional)]
    pub background_transfers: Option<bool>,
    pub hardware_decoding: bool,
    pub hdr_auto: bool,
    pub linux_session: bool,
    pub octave: bool,
    /// L'appareil se sait hors ligne.
    pub offline: bool,
    pub offline_visible: bool,
    pub can_go_offline: bool,
    pub can_switch_profile: bool,
    #[ts(optional)]
    pub launch_asked: Option<bool>,
    pub profile_session: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SettingsHere {
    /// Les rubriques et leurs lignes, celles qui n'existent pas ici retirées.
    pub view: WideSettingsView,
    /// La portée réelle de chaque ligne rendue (« Compte », « Cet appareil », « Octave seulement »).
    pub scopes: BTreeMap<String, SettingScope>,
    /// L'intertitre du rail de chaque rubrique rendue (`watch`, `interface`, `you`).
    pub rail_groups: BTreeMap<String, String>,
    /// Les ANCIENNES rubriques et leur adresse d'aujourd'hui (`WIDE_LEGACY_PATHS` et les routes
    /// d'avant de `App.tsx` : `/settings/devices` → Compte et sécurité, `invites` → l'admin).
    pub legacy_paths: BTreeMap<String, String>,
}

/// `WIDE_LEGACY_PATHS`, plus `/settings/invites` → `/admin/invites` (`App.tsx`).
pub fn settings_legacy_paths() -> BTreeMap<String, String> {
    let mut paths = wide_settings_catalog().legacy_paths.clone();
    paths.insert("invites".to_owned(), "/admin/invites".to_owned());
    paths
}

/// Le contexte du catalogue : la plateforme pour ce qu'elle sait, le moteur pour le reste.
fn context_of(
    context: &CoreContext,
    facts: &DeviceSettingsFacts,
    abilities: Vec<SettingsRequirement>,
    family_entry: Option<bool>,
) -> SettingsCatalogContext {
    let session = context.session.current();
    let family = context.capabilities.provider_of(&FAMILY_PROFILES, context).is_some();
    SettingsCatalogContext {
        platform: "web".to_owned(),
        capabilities: context.capabilities.server().into_iter().map(str::to_owned).collect(),
        offline: facts.offline,
        is_admin: session.as_ref().is_some_and(|session| session.user.is_admin),
        offline_visible: facts.offline_visible,
        can_go_offline: facts.can_go_offline,
        family,
        family_entry: family_entry.or(Some(family)),
        can_switch_profile: facts.can_switch_profile,
        launch_asked: facts.launch_asked,
        liquid_glass: facts.liquid_glass,
        advanced_engine: false,
        engine_options: false,
        abilities,
        boot_intro: false,
        live_transfers: false,
        profile_session: facts.profile_session,
        desktop_app: facts.desktop_app,
        glass_toggle: facts.glass_toggle,
        octave: facts.octave,
        downloads: facts.downloads,
        background_transfers: facts.background_transfers,
        hardware_decoding: facts.hardware_decoding,
        hdr_auto: facts.hdr_auto,
        linux_session: facts.linux_session,
        extension_reco: None,
    }
}

/// L'entrée « Famille » (`familyEntryShown`) : la Famille du SERVEUR se lit dans sa vue
/// d'ensemble (une famille, une invitation valable, un geste possible — recette C-16 h : un compte
/// sans rien de tout cela n'a pas la rubrique, comme dans la référence) ; celle gardée chez
/// Jellyfin existe dès qu'elle est servie.
async fn family_entry(context: &CoreContext) -> Option<bool> {
    match context.capabilities.provider_of(&FAMILY_PROFILES, context) {
        Some(Provider::Tentacle) => server_family_entry_shown(context).await,
        _ => None,
    }
}

/// `settingsHere` : les réglages tels que cet écran doit les montrer.
pub async fn settings_here(context: &CoreContext, facts: &DeviceSettingsFacts) -> Result<SettingsHere, Refusal> {
    let catalog = context_of(
        context,
        facts,
        settings_abilities(context).await,
        family_entry(context).await,
    );
    let mut view = wide_settings_view(&catalog);
    let scopes = setting_scopes(context, None).await?;
    for section in &mut view.sections {
        for group in &mut section.groups {
            group
                .entries
                .retain(|entry| scopes.get(&entry.id).is_none_or(|scope| scope.available));
        }
        section.groups.retain(|group| !group.entries.is_empty());
    }
    view.sections.retain(|section| !section.groups.is_empty());
    let shown: BTreeMap<String, SettingScope> = view
        .sections
        .iter()
        .flat_map(|section| section.groups.iter().flat_map(|group| group.entries.iter()))
        .filter_map(|entry| scopes.get(&entry.id).map(|scope| (entry.id.clone(), scope.clone())))
        .collect();
    let rail_groups = wide_settings_catalog()
        .sections
        .iter()
        .filter(|section| view.sections.iter().any(|shown| shown.id == section.id))
        .map(|section| (section.id.clone(), section.rail_group.clone()))
        .collect();
    Ok(SettingsHere {
        view,
        scopes: shown,
        rail_groups,
        legacy_paths: settings_legacy_paths(),
    })
}

/// `settingsHereSearch` : la recherche des réglages, bornée à ce qui existe ICI
/// (une ligne absente de ce mode ne se trouve pas). `texts` : les textes du
/// catalogue dans la langue de l'interface, par « espace:clé ».
pub async fn settings_here_search(
    context: &CoreContext,
    facts: &DeviceSettingsFacts,
    query: &str,
    texts: &BTreeMap<String, String>,
) -> Result<Vec<WideSettingsSearchHit>, Refusal> {
    let catalog = context_of(
        context,
        facts,
        settings_abilities(context).await,
        family_entry(context).await,
    );
    let scopes = setting_scopes(context, None).await?;
    let translate = |text: &SettingsI18nRef| {
        texts
            .get(&format!("{}:{}", text.ns, text.key))
            .cloned()
            .unwrap_or_default()
    };
    let mut hits = search_wide_settings(query, &catalog, &translate);
    hits.retain(|hit| scopes.get(&hit.entry_id).is_none_or(|scope| scope.available));
    Ok(hits)
}
