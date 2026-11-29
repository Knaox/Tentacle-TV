//! Le catalogue des réglages par la PORTE : les tables d'un bloc, puis ce
//! qu'un contexte laisse paraître — les rubriques, leurs groupes, où elles
//! mènent —, et la recherche du web large.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::data::{SettingsCatalog, WideSettingsCatalog, settings_catalog, wide_settings_catalog};
use super::rules::{
    SettingsSectionTarget, resolve_settings_section, settings_section_summary, settings_section_target,
    visible_settings_groups, visible_settings_sections,
};
use super::types::{SettingsCatalogContext, SettingsCatalogGroup, SettingsI18nRef, WideSettingsGroup};
use super::wide_rules::{
    WideSettingsSearchHit, first_wide_section, search_wide_settings, visible_wide_groups, visible_wide_sections,
    wide_setting_path,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SettingsCatalogIntent {
    /// Les tables du mobile et du web étroit, d'un bloc.
    SettingsCatalog,
    /// Ce que ce contexte laisse paraître, et la rubrique à montrer (`selected` : celle qu'on a choisie).
    SettingsView {
        ctx: Box<SettingsCatalogContext>,
        #[serde(default)]
        selected: Option<String>,
    },
    /// Les tables du web large et du bureau, d'un bloc.
    WideSettingsCatalog,
    WideSettingsView {
        ctx: Box<SettingsCatalogContext>,
    },
    /// La recherche des réglages. `texts` : les textes du catalogue dans la
    /// langue de l'interface, par « espace:clé » (absent : vide).
    WideSettingsSearch {
        query: String,
        ctx: Box<SettingsCatalogContext>,
        texts: BTreeMap<String, String>,
    },
    /// Le lien vers un réglage du web large (`/settings/<rubrique>#<id>`).
    WideSettingPath {
        id: String,
    },
}

/// Une rubrique telle qu'elle paraît : où elle mène, son résumé, ses groupes visibles.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsSectionView {
    pub id: String,
    pub target: SettingsSectionTarget,
    pub summary: Option<SettingsI18nRef>,
    pub groups: Vec<SettingsCatalogGroup>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsView {
    pub sections: Vec<SettingsSectionView>,
    /// La rubrique à montrer : celle choisie si elle existe encore, sinon la première.
    pub selected: Option<String>,
}

pub fn settings_view(ctx: &SettingsCatalogContext, selected: Option<&str>) -> SettingsView {
    let sections = visible_settings_sections(ctx)
        .into_iter()
        .map(|section| SettingsSectionView {
            id: section.id.clone(),
            target: settings_section_target(section, ctx),
            summary: settings_section_summary(section, ctx).cloned(),
            groups: visible_settings_groups(section, ctx),
        });
    SettingsView {
        sections: sections.collect(),
        selected: resolve_settings_section(selected, ctx).map(str::to_owned),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WideSectionView {
    pub id: String,
    pub groups: Vec<WideSettingsGroup>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WideSettingsView {
    pub sections: Vec<WideSectionView>,
    /// L'atterrissage de `/settings`.
    pub first: String,
}

pub fn wide_settings_view(ctx: &SettingsCatalogContext) -> WideSettingsView {
    let sections = visible_wide_sections(ctx).into_iter().map(|section| WideSectionView {
        id: section.id.clone(),
        groups: visible_wide_groups(section, ctx),
    });
    WideSettingsView {
        sections: sections.collect(),
        first: first_wide_section(ctx).to_owned(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum SettingsCatalogAnswer {
    SettingsCatalog(Box<SettingsCatalog>),
    SettingsView(SettingsView),
    WideSettingsCatalog(Box<WideSettingsCatalog>),
    WideSettingsView(WideSettingsView),
    WideSettingsSearch(Vec<WideSettingsSearchHit>),
    WideSettingPath(Option<String>),
}

pub fn handle_settings_catalog(intent: SettingsCatalogIntent) -> SettingsCatalogAnswer {
    match intent {
        SettingsCatalogIntent::SettingsCatalog => {
            SettingsCatalogAnswer::SettingsCatalog(Box::new(settings_catalog().clone()))
        }
        SettingsCatalogIntent::SettingsView { ctx, selected } => {
            SettingsCatalogAnswer::SettingsView(settings_view(&ctx, selected.as_deref()))
        }
        SettingsCatalogIntent::WideSettingsCatalog => {
            SettingsCatalogAnswer::WideSettingsCatalog(Box::new(wide_settings_catalog().clone()))
        }
        SettingsCatalogIntent::WideSettingsView { ctx } => {
            SettingsCatalogAnswer::WideSettingsView(wide_settings_view(&ctx))
        }
        SettingsCatalogIntent::WideSettingsSearch { query, ctx, texts } => {
            let translate = |text: &SettingsI18nRef| {
                texts
                    .get(&format!("{}:{}", text.ns, text.key))
                    .cloned()
                    .unwrap_or_default()
            };
            SettingsCatalogAnswer::WideSettingsSearch(search_wide_settings(&query, &ctx, &translate))
        }
        SettingsCatalogIntent::WideSettingPath { id } => SettingsCatalogAnswer::WideSettingPath(wide_setting_path(&id)),
    }
}
