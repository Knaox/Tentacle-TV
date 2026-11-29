//! LE CATALOGUE DES RÉGLAGES — une structure, plusieurs rendus : celui du
//! mobile et du web étroit (six rubriques), celui du web large et du bureau
//! (sept rubriques, par intention, avec sa recherche). Le client fait
//! correspondre chaque identifiant à SON composant et à SA route ; ce qui
//! paraît se décide ici, d'après le contexte qu'il donne.

mod data;
pub mod data_saver;
mod door;
mod rules;
#[cfg(test)]
mod tests;
mod types;
mod wide_rules;

pub use data::{SettingsCatalog, WideEquivalent, WideSettingsCatalog, settings_catalog, wide_settings_catalog};
pub use door::{
    SettingsCatalogAnswer, SettingsCatalogIntent, SettingsSectionView, SettingsView, WideSectionView, WideSettingsView,
    handle_settings_catalog, settings_view, wide_settings_view,
};
pub use rules::{
    SettingsSectionTarget, find_settings_section, is_settings_entry_visible, meets_settings_requirement,
    resolve_settings_section, setting_scope_of, settings_section_summary, settings_section_target,
    visible_settings_groups, visible_settings_sections,
};
pub use types::{
    SettingsCatalogContext, SettingsCatalogEntry, SettingsCatalogGroup, SettingsCatalogSection, SettingsControlSpec,
    SettingsEntryKind, SettingsI18nRef, SettingsRequirement, SettingsSectionSummary, WideSettingEntry,
    WideSettingsGroup, WideSettingsSection,
};
pub use wide_rules::{
    WideSettingsSearchHit, first_wide_section, is_wide_setting_visible, normalize_settings_query, search_wide_settings,
    visible_wide_groups, visible_wide_sections, wide_setting_path,
};
