//! Les RÈGLES du catalogue des réglages — pendant de `settingsCatalogRules.ts`.
//! Hors ligne, il ne reste que ce qui vit sur l'appareil : ce qui parle au
//! serveur disparaît au lieu d'échouer, et une rubrique vide disparaît avec.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::data::settings_catalog;
use super::types::{
    SettingsCatalogContext, SettingsCatalogEntry, SettingsCatalogGroup, SettingsCatalogSection, SettingsEntryKind,
    SettingsI18nRef, SettingsRequirement,
};

/// Une condition tient-elle dans ce contexte ? (Celles du web large comprises.)
pub fn meets_settings_requirement(requirement: SettingsRequirement, ctx: &SettingsCatalogContext) -> bool {
    use SettingsRequirement as R;
    match requirement {
        R::Online => !ctx.offline,
        R::Admin => ctx.is_admin,
        R::OfflineVisible => ctx.offline_visible,
        R::CanGoOffline => !ctx.offline && ctx.can_go_offline,
        R::Family => !ctx.offline && ctx.family,
        R::FamilyEntry => ctx.family_entry != Some(false),
        R::CanSwitchProfile => !ctx.offline && ctx.can_switch_profile,
        R::LaunchAsked => ctx.launch_asked != Some(false),
        R::LiquidGlass => ctx.liquid_glass,
        R::AdvancedEngine => ctx.advanced_engine,
        R::EngineOptions => ctx.engine_options,
        R::BootIntro => ctx.boot_intro,
        R::LiveTransfers => ctx.live_transfers,
        R::Personal => !ctx.profile_session,
        R::Tickets | R::ManageAccount | R::PairDevices | R::Push | R::Invites => ctx.abilities.contains(&requirement),
        R::DesktopApp => ctx.desktop_app,
        R::GlassToggle => ctx.glass_toggle,
        R::Octave => ctx.octave,
        R::Downloads => ctx.downloads,
        R::BackgroundTransfers => ctx.background_transfers == Some(true),
        R::HardwareDecoding => ctx.hardware_decoding,
        R::HdrAuto => ctx.hdr_auto,
        R::LinuxSession => ctx.linux_session,
        // Pas encore su : la ligne reste (son composant se tait si le serveur ne sait pas).
        R::ExtensionReco => ctx.extension_reco != Some(false),
    }
}

pub(super) fn meets_all(requires: Option<&Vec<SettingsRequirement>>, ctx: &SettingsCatalogContext) -> bool {
    requires.is_none_or(|all| {
        all.iter()
            .all(|requirement| meets_settings_requirement(*requirement, ctx))
    })
}

pub(super) fn has_capability(capability: Option<&String>, ctx: &SettingsCatalogContext) -> bool {
    capability.is_none_or(|capability| ctx.capabilities.contains(capability))
}

pub fn is_settings_entry_visible(entry: &SettingsCatalogEntry, ctx: &SettingsCatalogContext) -> bool {
    entry
        .platforms
        .as_ref()
        .is_none_or(|platforms| platforms.contains(&ctx.platform))
        && has_capability(entry.capability.as_ref(), ctx)
        && meets_all(entry.requires.as_ref(), ctx)
}

/// Les groupes d'une rubrique, réduits à leurs entrées visibles ; un groupe vide disparaît.
pub fn visible_settings_groups(
    section: &SettingsCatalogSection,
    ctx: &SettingsCatalogContext,
) -> Vec<SettingsCatalogGroup> {
    let reduced = section.groups.iter().map(|group| SettingsCatalogGroup {
        entries: group
            .entries
            .iter()
            .filter(|entry| is_settings_entry_visible(entry, ctx))
            .cloned()
            .collect(),
        ..group.clone()
    });
    reduced.filter(|group| !group.entries.is_empty()).collect()
}

/// Les rubriques à montrer, dans l'ordre : une rubrique sans entrée visible disparaît.
pub fn visible_settings_sections(ctx: &SettingsCatalogContext) -> Vec<&'static SettingsCatalogSection> {
    let sections = settings_catalog().sections.iter();
    sections
        .filter(|section| !visible_settings_groups(section, ctx).is_empty())
        .collect()
}

/// Une rubrique par son identifiant — ou par celui d'avant la refonte.
pub fn find_settings_section(id: &str) -> Option<&'static SettingsCatalogSection> {
    let catalog = settings_catalog();
    let resolved = catalog.legacy_aliases.get(id).map_or(id, String::as_str);
    catalog.sections.iter().find(|section| section.id == resolved)
}

/// Ce qu'ouvre une rubrique : sa page, ou — quand elle ne contient qu'UN
/// volet — ce volet directement, sans page intermédiaire d'une seule ligne.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export)]
pub enum SettingsSectionTarget {
    Page,
    Pane { id: String },
}

pub fn settings_section_target(
    section: &SettingsCatalogSection,
    ctx: &SettingsCatalogContext,
) -> SettingsSectionTarget {
    let groups = visible_settings_groups(section, ctx);
    let mut entries = groups.iter().flat_map(|group| group.entries.iter());
    match (entries.next(), entries.next()) {
        (Some(only), None) if only.kind == SettingsEntryKind::Pane => {
            SettingsSectionTarget::Pane { id: only.id.clone() }
        }
        _ => SettingsSectionTarget::Page,
    }
}

pub fn settings_section_summary<'a>(
    section: &'a SettingsCatalogSection,
    ctx: &SettingsCatalogContext,
) -> Option<&'a SettingsI18nRef> {
    let fitting = section
        .summaries
        .iter()
        .find(|summary| meets_all(summary.requires.as_ref(), ctx));
    fitting.map(|summary| &summary.label)
}

/// La rubrique à montrer sur tablette (ou grand écran) : celle qu'on a choisie
/// si elle existe encore (passer hors ligne en retire), sinon la première.
pub fn resolve_settings_section(selected: Option<&str>, ctx: &SettingsCatalogContext) -> Option<&'static str> {
    let sections = visible_settings_sections(ctx);
    let chosen = selected.and_then(|selected| sections.iter().find(|section| section.id == selected));
    chosen.or(sections.first()).map(|section| section.id.as_str())
}

/// La portée d'un réglage sur place (`settingScopeOf`).
pub fn setting_scope_of(id: &str) -> Option<&'static str> {
    settings_catalog()
        .controls
        .get(id)
        .and_then(|spec| spec.scope.as_deref())
}
