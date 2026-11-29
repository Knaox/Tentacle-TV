//! Les RÈGLES du catalogue du web large — pendant de `wideSettingsRules.ts`.
//! Une ligne dont les conditions ne tiennent pas n'existe pas (ni dans sa
//! page, ni dans la recherche) ; un groupe vide, une rubrique vide
//! disparaissent avec elle.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;

use super::data::wide_settings_catalog;
use super::rules::{has_capability, meets_all};
use super::types::{SettingsCatalogContext, SettingsI18nRef, WideSettingEntry, WideSettingsGroup, WideSettingsSection};

pub fn is_wide_setting_visible(entry: &WideSettingEntry, ctx: &SettingsCatalogContext) -> bool {
    has_capability(entry.capability.as_ref(), ctx) && meets_all(entry.requires.as_ref(), ctx)
}

pub fn visible_wide_groups(section: &WideSettingsSection, ctx: &SettingsCatalogContext) -> Vec<WideSettingsGroup> {
    let reduced = section.groups.iter().map(|group| WideSettingsGroup {
        entries: group
            .entries
            .iter()
            .filter(|entry| is_wide_setting_visible(entry, ctx))
            .cloned()
            .collect(),
        ..group.clone()
    });
    reduced.filter(|group| !group.entries.is_empty()).collect()
}

pub fn visible_wide_sections(ctx: &SettingsCatalogContext) -> Vec<&'static WideSettingsSection> {
    let sections = wide_settings_catalog().sections.iter();
    sections
        .filter(|section| !visible_wide_groups(section, ctx).is_empty())
        .collect()
}

/// La première rubrique visible : l'atterrissage de `/settings` sur grand écran.
pub fn first_wide_section(ctx: &SettingsCatalogContext) -> &'static str {
    visible_wide_sections(ctx)
        .first()
        .map_or("appearance", |section| section.id.as_str())
}

/// Un lien vers un réglage : sa rubrique et son ancre. Rien : identifiant inconnu.
pub fn wide_setting_path(id: &str) -> Option<String> {
    let holds = |section: &&WideSettingsSection| {
        section
            .groups
            .iter()
            .any(|group| group.entries.iter().any(|entry| entry.id == id))
    };
    let section = wide_settings_catalog().sections.iter().find(holds)?;
    Some(format!("/settings/{}#{id}", section.id))
}

/// Minuscules, sans accents ni ponctuation : « Sous-titres » se trouve en tapant « sous titre ».
pub fn normalize_settings_query(text: &str) -> String {
    let bare: String = text.nfd().filter(|c| !('\u{0300}'..='\u{036F}').contains(c)).collect();
    let mut out = String::with_capacity(bare.len());
    for c in bare.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out.truncate(out.trim_end_matches(' ').len());
    out
}

/// Un réglage trouvé : où il est, et ce qu'il pèse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WideSettingsSearchHit {
    pub entry_id: String,
    pub section_id: String,
    pub group_id: String,
    pub score: u32,
}

fn words_of(text: &str) -> Vec<String> {
    normalize_settings_query(text).split(' ').map(str::to_owned).collect()
}

/// La recherche des réglages : chaque mot tapé doit se trouver (en PRÉFIXE,
/// sans accents) dans le libellé, les mots-clés, l'explication, le groupe ou
/// la rubrique du réglage ; le libellé pèse le plus. `translate` rend un texte
/// du catalogue dans la langue de l'interface.
pub fn search_wide_settings(
    query: &str,
    ctx: &SettingsCatalogContext,
    translate: &dyn Fn(&SettingsI18nRef) -> String,
) -> Vec<WideSettingsSearchHit> {
    let normalized = normalize_settings_query(query);
    let words: Vec<&str> = normalized.split(' ').filter(|word| !word.is_empty()).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for section in visible_wide_sections(ctx) {
        for group in visible_wide_groups(section, ctx) {
            for entry in &group.entries {
                let fields = [
                    (words_of(&translate(&entry.label)), 8),
                    (
                        entry
                            .keywords
                            .as_ref()
                            .map_or_else(|| words_of(""), |keywords| words_of(&translate(keywords))),
                        4,
                    ),
                    (words_of(&translate(&group.title)), 2),
                    (words_of(&translate(&section.label)), 2),
                    (words_of(&translate(&entry.description)), 1),
                ];
                let weight_of = |word: &str| {
                    let found = fields
                        .iter()
                        .filter(|(texts, _)| texts.iter().any(|text| text.starts_with(word)));
                    found.map(|(_, weight)| *weight).max().unwrap_or(0)
                };
                let weights: Vec<u32> = words.iter().map(|word| weight_of(word)).collect();
                if weights.iter().all(|weight| *weight > 0) {
                    hits.push(WideSettingsSearchHit {
                        entry_id: entry.id.clone(),
                        section_id: section.id.clone(),
                        group_id: group.id.clone(),
                        score: weights.iter().sum(),
                    });
                }
            }
        }
    }
    // À score égal, l'ordre du rail (le tri est stable).
    hits.sort_by_key(|hit| std::cmp::Reverse(hit.score));
    hits
}
