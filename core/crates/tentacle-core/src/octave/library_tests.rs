use serde_json::{Value, json};

use crate::octave::door::tests::ask_with;
use crate::octave::search_history_device::{RECENT_MUSIC_SEARCHES_KEY, RECENT_SEARCH_TRACKS_KEY};
use crate::parity;

/// Chaque cas porte l'intention (`type`, `op` et leurs champs) : la règle se
/// prouve par la porte. L'historique de l'appareil qu'un cas porte dans son
/// entrée (`searches`, `tracks`) va dans le stockage de l'hôte de test : le
/// cœur le lit lui-même, et y écrit ce qu'un geste change.
#[test]
fn search_history_and_shelves_match_the_typescript_rules_through_the_door() {
    let cases = parity::load::<Value, Value>("octave/library.cases.json");
    assert!(
        cases.len() >= 150,
        "le jeu de cas communs est trop mince : {}",
        cases.len()
    );
    let mut writes = 0;
    for case in cases {
        let mut intent = case.input.clone();
        intent["domain"] = json!("octave");
        let mut items = Vec::new();
        if let Some(fields) = intent.as_object_mut() {
            for (field, key) in [
                ("searches", RECENT_MUSIC_SEARCHES_KEY),
                ("tracks", RECENT_SEARCH_TRACKS_KEY),
            ] {
                if let Some(Value::String(raw)) = fields.remove(field) {
                    items.push((key, raw));
                }
            }
        }
        let before = items
            .iter()
            .find(|(key, _)| *key == RECENT_MUSIC_SEARCHES_KEY)
            .map(|(_, raw)| raw.clone());
        let (reply, host) = ask_with(&items, intent);
        assert_eq!(reply["status"], "ok", "{} — {reply}", case.name);
        assert_eq!(reply["data"], case.expected, "{}", case.name);
        // Un geste sur l'appareil s'ÉCRIT : la clé porte la liste rendue — ou
        // n'a pas bougé (une requête trop courte ne change rien).
        if let Some(expected) = case.expected.get("deviceSearches").filter(|list| !list.is_null()) {
            let after = host.platform.item(RECENT_MUSIC_SEARCHES_KEY);
            let written = after.as_deref().and_then(|raw| serde_json::from_str::<Value>(raw).ok());
            assert!(
                written.as_ref() == Some(expected) || after == before,
                "écriture — {} : {after:?}",
                case.name
            );
            writes += usize::from(written.as_ref() == Some(expected));
        }
    }
    assert!(writes >= 4, "trop peu d'écritures constatées : {writes}");
}

#[test]
fn a_search_too_short_writes_nothing() {
    let stored = r#"["Daft Punk","air"]"#.to_owned();
    let intent = json!({ "domain": "octave", "type": "searchHistory", "op": "device", "now": 1_800_000_000_000_i64, "push": " x " });
    let (reply, host) = ask_with(&[(RECENT_MUSIC_SEARCHES_KEY, stored.clone())], intent);
    assert_eq!(reply["data"]["deviceSearches"], json!(["Daft Punk", "air"]));
    assert_eq!(host.platform.item(RECENT_MUSIC_SEARCHES_KEY), Some(stored));
}
