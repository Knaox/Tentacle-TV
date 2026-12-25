//! La PLACE de chaque réglage dans la « Mue » : les rubriques et leurs panneaux, posés PAR-DESSUS la
//! liste du moteur (`accounts/settingsHere`), qui reste seule à dire ce qui existe ici. PUR.
//!
//! Rien ne se perd par construction : un réglage que le plan ne nomme pas garde le groupe du moteur, et
//! un essai refuse qu'un réglage du catalogue manque ou paraisse deux fois.
use std::collections::BTreeSet;

use tentacle_client::{SettingsI18nRef, WideSettingEntry, WideSettingsView};

/// Un panneau : son titre et ses réglages, dans l'ordre où ils se lisent.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub id: String,
    pub title: SettingsI18nRef,
    pub entries: Vec<WideSettingEntry>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub id: String,
    pub panels: Vec<Panel>,
}

/// Une ligne du plan : la rubrique, le panneau, son titre (`espace:clé`), ses réglages.
type Planned = (&'static str, &'static str, &'static str, &'static [&'static str]);

const PLAN: &[Planned] = &[
    (
        "playback",
        "player",
        "settingsWeb:groups.playback.player",
        &["playbackMode", "skipPassages"],
    ),
    (
        "playback",
        "nextEpisode",
        "settingsWeb:groups.playback.nextEpisode",
        &["upNext", "stillWatching"],
    ),
    (
        "playback",
        "video",
        "settingsWeb:groups.playback.video",
        &["hardwareDecoding", "dataSaver", "hdrAuto", "linuxSession"],
    ),
    (
        "appearance",
        "colorTheme",
        "mueSettings:panels.colorTheme",
        &["colorTheme"],
    ),
    (
        "appearance",
        "filmColors",
        "mueSettings:panels.filmColors",
        &["filmColors"],
    ),
    (
        "appearance",
        "theme",
        "settingsWeb:groups.appearance.theme",
        &["theme", "cardDensity"],
    ),
    (
        "appearance",
        "effects",
        "settingsWeb:groups.appearance.effects",
        &["animations", "liquidGlass", "colorRibbon", "bootIntro", "bootSound"],
    ),
    (
        "appearance",
        "octave",
        "settingsWeb:groups.appearance.octave",
        &["octaveStartup", "octaveAppearance"],
    ),
    ("personalization", "rows", "mueSettings:panels.rows", &["homeRows"]),
    (
        "personalization",
        "hero",
        "settingsWeb:groups.personalization.hero",
        &["heroSource"],
    ),
    (
        "personalization",
        "hover",
        "mueSettings:panels.hover",
        &["cardOpen", "trailerPreviews", "trailerPreviewDelay"],
    ),
    (
        "security",
        "signIn",
        "settingsWeb:groups.security.signIn",
        &["password"],
    ),
    // Haut placé : « Recevoir les versions bêta » se cherche dans Compte et sécurité (Damien, 25/12).
    (
        "security",
        "updates",
        "mueSettings:panels.updates",
        &["appUpdateBeta", "appUpdateQuiet"],
    ),
    ("security", "devices", "mueSettings:panels.devices", &["pairedDevices"]),
    (
        "security",
        "linked",
        "settingsWeb:groups.security.linked",
        &["linkedAccounts"],
    ),
    (
        "security",
        "thisDevice",
        "settingsWeb:groups.security.thisDevice",
        &["changeServer", "clearCache", "performanceMode"],
    ),
    (
        "security",
        "danger",
        "settingsWeb:groups.security.danger",
        &["signOut", "deleteAccount"],
    ),
];

pub fn text_ref(path: &str) -> SettingsI18nRef {
    let (ns, key) = path.split_once(':').unwrap_or(("", path));
    SettingsI18nRef {
        ns: ns.to_owned(),
        key: key.to_owned(),
    }
}

/// Les rubriques du moteur, leurs réglages rangés selon le plan ; `extras` : ceux que lui ne connaît
/// pas (`extras.rs`), montrés seulement si le plan les nomme.
pub fn place(view: &WideSettingsView, extras: &[WideSettingEntry]) -> Vec<Section> {
    let known: Vec<&WideSettingEntry> = view
        .sections
        .iter()
        .flat_map(|section| &section.groups)
        .flat_map(|group| &group.entries)
        .chain(extras)
        .collect();
    let planned: BTreeSet<&str> = PLAN.iter().flat_map(|(.., ids)| ids.iter().copied()).collect();
    let sections = view.sections.iter().map(|section| {
        let mut panels: Vec<Panel> = PLAN
            .iter()
            .filter(|(owner, ..)| *owner == section.id)
            .map(|(_, id, title, ids)| Panel {
                id: (*id).to_owned(),
                title: text_ref(title),
                entries: ids
                    .iter()
                    .filter_map(|id| known.iter().find(|entry| entry.id == *id))
                    .map(|entry| (*entry).clone())
                    .collect(),
            })
            .collect();
        panels.extend(section.groups.iter().map(|group| {
            Panel {
                id: group.id.clone(),
                title: group.title.clone(),
                entries: group
                    .entries
                    .iter()
                    .filter(|entry| !planned.contains(entry.id.as_str()))
                    .cloned()
                    .collect(),
            }
        }));
        panels.retain(|panel| !panel.entries.is_empty());
        Section {
            id: section.id.clone(),
            panels,
        }
    });
    sections.filter(|section| !section.panels.is_empty()).collect()
}

/// Le réglage `id`, là où le plan l'a posé.
pub fn find<'a>(sections: &'a [Section], id: &str) -> Option<(&'a Section, &'a Panel, &'a WideSettingEntry)> {
    sections.iter().find_map(|section| {
        section.panels.iter().find_map(|panel| {
            let entry = panel.entries.iter().find(|entry| entry.id == id)?;
            Some((section, panel, entry))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::extras;

    /// Le catalogue ENTIER du moteur, tel qu'il le livre.
    fn catalog() -> WideSettingsView {
        let raw: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../../core/crates/tentacle-core/src/accounts/settings_catalog/wide.json"
        ))
        .expect("le catalogue");
        serde_json::from_value(serde_json::json!({ "sections": raw["sections"], "first": "playback" }))
            .expect("la vue du catalogue")
    }

    fn ids(sections: &[Section]) -> Vec<String> {
        let entries = sections.iter().flat_map(|section| &section.panels);
        entries
            .flat_map(|panel| panel.entries.iter().map(|entry| entry.id.clone()))
            .collect()
    }

    #[test]
    fn every_setting_of_the_catalog_has_one_place_and_only_one() {
        let view = catalog();
        let placed = ids(&place(&view, &extras::entries()));
        let unique: BTreeSet<&String> = placed.iter().collect();
        assert_eq!(unique.len(), placed.len(), "un réglage paraît deux fois");
        for entry in view.sections.iter().flat_map(|s| &s.groups).flat_map(|g| &g.entries) {
            assert!(placed.contains(&entry.id), "{} n'a plus de place", entry.id);
        }
        for entry in extras::entries() {
            assert!(placed.contains(&entry.id), "{} n'a pas de place", entry.id);
        }
    }

    #[test]
    fn a_setting_the_plan_ignores_keeps_the_group_of_the_engine() {
        let mut view = catalog();
        let mut unknown = view.sections[0].groups[0].entries[0].clone();
        unknown.id = "tomorrow".to_owned();
        let group = view.sections[0].groups[0].id.clone();
        view.sections[0].groups[0].entries.push(unknown);
        let sections = place(&view, &[]);
        let (section, panel, _) = find(&sections, "tomorrow").expect("gardé");
        assert_eq!((section.id.as_str(), panel.id.as_str()), ("playback", group.as_str()));
    }

    #[test]
    fn what_the_engine_removes_has_no_empty_panel() {
        let mut view = catalog();
        view.sections.retain(|section| section.id == "appearance");
        view.sections[0].groups.retain(|group| group.id == "theme");
        let sections = place(&view, &[]);
        assert_eq!(ids(&sections), ["theme"]);
        assert_eq!(sections[0].panels.len(), 1);
    }
}
