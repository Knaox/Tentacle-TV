//! Le catalogue des réglages face au TypeScript : les tables entières, puis
//! ce que chaque contexte laisse paraître, et la recherche.

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::family::testing::assert_parity;
use crate::host::testing::TestHost;
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    Catalog,
    WideCatalog,
    View {
        ctx: SettingsCatalogContext,
        selected: Option<String>,
    },
    Find {
        id: String,
    },
    Scopes,
    WideView {
        ctx: SettingsCatalogContext,
    },
    WidePaths,
    Normalize {
        text: String,
    },
    Search {
        query: String,
        ctx: SettingsCatalogContext,
    },
}

/// Le texte d'ESSAI d'une clé, le même des deux côtés : ses segments, séparés par des espaces.
fn fake_text(text: &SettingsI18nRef) -> String {
    text.key.replace('.', " ")
}

fn run(op: Op) -> Value {
    let json = |value: &dyn erased::Json| value.to_json();
    match op {
        Op::Catalog => json(settings_catalog()),
        Op::WideCatalog => json(wide_settings_catalog()),
        Op::View { ctx, selected } => view_ids(&settings_view(&ctx, selected.as_deref())),
        Op::Find { id } => json!(find_settings_section(&id).map(|section| &section.id)),
        Op::Scopes => {
            let controls = settings_catalog().controls.keys();
            json!(
                controls
                    .map(|id| (id.clone(), setting_scope_of(id)))
                    .collect::<std::collections::BTreeMap<_, _>>()
            )
        }
        Op::WideView { ctx } => wide_view_ids(&wide_settings_view(&ctx)),
        Op::WidePaths => {
            let entries = wide_settings_catalog()
                .sections
                .iter()
                .flat_map(|section| &section.groups)
                .flat_map(|group| &group.entries);
            json!(
                entries
                    .map(|entry| (entry.id.clone(), wide_setting_path(&entry.id)))
                    .collect::<std::collections::BTreeMap<_, _>>()
            )
        }
        Op::Normalize { text } => json!(normalize_settings_query(&text)),
        Op::Search { query, ctx } => json(&search_wide_settings(&query, &ctx, &fake_text)),
    }
}

/// Ce qu'un contexte laisse paraître, réduit aux identifiants (les tables entières sont comparées à part).
fn view_ids(view: &SettingsView) -> Value {
    let group = |group: &SettingsCatalogGroup| {
        let entries: Vec<String> = group
            .entries
            .iter()
            .map(|entry| format!("{}:{}", kind_name(entry.kind), entry.id))
            .collect();
        json!({ "title": group.title.as_ref().map(|title| &title.key), "scope": group.scope, "entries": entries })
    };
    let section = |section: &SettingsSectionView| {
        json!({
            "id": section.id,
            "target": section.target,
            "summary": section.summary.as_ref().map(|summary| &summary.key),
            "groups": section.groups.iter().map(group).collect::<Vec<Value>>(),
        })
    };
    json!({ "sections": view.sections.iter().map(section).collect::<Vec<Value>>(), "selected": view.selected })
}

fn kind_name(kind: SettingsEntryKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|name| name.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn wide_view_ids(view: &WideSettingsView) -> Value {
    let group = |group: &WideSettingsGroup| json!({ "id": group.id, "entries": group.entries.iter().map(|entry| &entry.id).collect::<Vec<_>>() });
    let section = |section: &WideSectionView| json!({ "id": section.id, "groups": section.groups.iter().map(group).collect::<Vec<Value>>() });
    json!({ "sections": view.sections.iter().map(section).collect::<Vec<Value>>(), "first": view.first })
}

mod erased {
    pub trait Json {
        fn to_json(&self) -> serde_json::Value;
    }
    impl<T: serde::Serialize> Json for T {
        fn to_json(&self) -> serde_json::Value {
            serde_json::to_value(self).expect("du JSON")
        }
    }
}

#[test]
fn matches_the_typescript_catalog_and_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("accounts/settingsCatalog.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

#[test]
fn the_data_files_read_whole() {
    // Un fichier de données illisible donnerait un catalogue vide : il se lit.
    let mobile = settings_catalog();
    assert_eq!(mobile.sections.len(), 6);
    assert!(mobile.controls.len() >= 20 && mobile.legacy_aliases.contains_key("appearance"));
    let wide = wide_settings_catalog();
    assert_eq!(wide.sections.len(), 7);
    // Chaque réglage du web large a UNE rubrique : son identifiant est une ancre.
    let ids: Vec<&String> = wide
        .sections
        .iter()
        .flat_map(|section| &section.groups)
        .flat_map(|group| &group.entries)
        .map(|entry| &entry.id)
        .collect();
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), ids.len());
    // Le catalogue du mobile n'emploie aucune condition propre au web large.
    let wide_only = [
        SettingsRequirement::DesktopApp,
        SettingsRequirement::Octave,
        SettingsRequirement::Downloads,
    ];
    let entries = mobile
        .sections
        .iter()
        .flat_map(|section| &section.groups)
        .flat_map(|group| &group.entries);
    assert!(
        entries
            .flat_map(|entry| entry.requires.iter().flatten())
            .all(|requirement| !wide_only.contains(requirement))
    );
}

#[test]
fn offline_only_what_lives_on_the_device_remains() {
    let ctx: SettingsCatalogContext = serde_json::from_value(json!({
        "platform": "mobile", "offline": true, "offlineVisible": true, "abilities": ["push", "tickets"],
    }))
    .expect("un contexte");
    let view = settings_view(&ctx, Some("account"));
    let ids: Vec<&str> = view.sections.iter().map(|section| section.id.as_str()).collect();
    assert!(!ids.contains(&"account") && ids.contains(&"playback"), "{ids:?}");
    // La rubrique choisie a disparu : la première visible la remplace.
    assert_eq!(view.selected.as_deref(), ids.first().copied());
}

#[test]
fn the_catalog_answers_through_the_door() {
    let host = TestHost::new();
    let ask = |intent: Value| {
        let mut intent = intent;
        intent["domain"] = json!("accounts");
        host.ask(intent)
    };
    assert_eq!(
        ask(json!({ "type": "settingsCatalog" }))["data"]["sections"]
            .as_array()
            .map(Vec::len),
        Some(6)
    );
    let ctx = json!({ "platform": "web", "abilities": ["manageAccount"], "family": true });
    let view = ask(json!({ "type": "wideSettingsView", "ctx": ctx }));
    assert_eq!(view["data"]["first"], "playback");
    assert_eq!(
        ask(json!({ "type": "wideSettingPath", "id": "theme" }))["data"],
        "/settings/appearance#theme"
    );
    assert_eq!(
        ask(json!({ "type": "wideSettingPath", "id": "inconnu" }))["data"],
        json!(null)
    );
    let texts =
        json!({ "settingsWeb:entries.theme.label": "Thème", "settingsWeb:entries.theme.keywords": "sombre, clair" });
    let hits = ask(json!({ "type": "wideSettingsSearch", "query": "  THÈ ", "ctx": ctx, "texts": texts }));
    assert_eq!(
        hits["data"],
        json!([{ "entryId": "theme", "sectionId": "appearance", "groupId": "theme", "score": 8 }])
    );
}
