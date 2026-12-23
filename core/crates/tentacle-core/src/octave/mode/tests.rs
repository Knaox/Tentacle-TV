use serde_json::{Value, json};

use crate::octave::door::tests::{ask, ask_with};
use crate::parity;

/// Les valeurs du stockage de l'appareil qu'un cas porte dans son entrée (le
/// TypeScript les recevait en argument) : elles vont dans le stockage de
/// l'hôte de test, et sortent de l'intention — le cœur les lit lui-même.
fn stored_values(intent: &mut Value) -> Vec<(&'static str, String)> {
    const FIELDS: [(&str, &str); 7] = [
        ("startup", "tentacle_octave_startup"),
        ("mirror", "tentacle_octave_launch"),
        ("raw", "tentacle_octave_page"),
        ("theme", "tentacle_octave_theme"),
        ("liquidGlass", "tentacle_octave_liquid_glass"),
        ("autoSync", "tentacle_octave_offline_autosync"),
        ("skipLaunchPin", "tentacle_octave_skip_launch_pin"),
    ];
    let Some(fields) = intent.as_object_mut() else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for (field, key) in FIELDS {
        if let Some(Value::String(raw)) = fields.remove(field) {
            items.push((key, raw));
        }
    }
    // Le mode où l'on était en quittant : « 1 » pour Octave, la clé absente sinon.
    if fields.remove("lastWasOctave") == Some(Value::Bool(true)) {
        items.push(("tentacle_octave_mode", "1".to_owned()));
    }
    items
}

/// Chaque cas porte l'intention (`type` et ses champs) : la règle se prouve par la porte.
#[test]
fn the_mode_matches_the_typescript_rules_through_the_door() {
    let cases = parity::load::<Value, Value>("octave/mode.cases.json");
    assert!(
        cases.len() >= 150,
        "le jeu de cas communs est trop mince : {}",
        cases.len()
    );
    for case in cases {
        let mut intent = case.input.clone();
        intent["domain"] = json!("octave");
        let items = stored_values(&mut intent);
        let (reply, _) = ask_with(&items, intent);
        assert_eq!(reply["status"], "ok", "{} — {reply}", case.name);
        let mut told = reply["data"].clone();
        // Des réglages que la façade TypeScript des cas ne portait pas (ils vivaient dans
        // `crossfadeSetting.ts` et dans la page de la bibliothèque) : prouvés à part, plus bas ;
        // `continuous`, par `octave/door/screen.rs`.
        if let Some(fields) = told.as_object_mut().filter(|_| case.input["type"] == "deviceSettings") {
            fields.remove("crossfadeMs");
            fields.remove("albumSort");
            fields.remove("introSeen");
            fields.remove("lastPlaylist");
            fields.remove("continuous");
        }
        assert_eq!(told, case.expected, "{}", case.name);
    }
}

#[test]
fn the_storage_keys_never_change() {
    let told = ask(json!({ "domain": "octave", "type": "deviceSettings" }));
    assert_eq!(
        told["data"]["keys"],
        json!({
            "mode": "tentacle_octave_mode",
            "startup": "tentacle_octave_startup",
            "launchMirror": "tentacle_octave_launch",
            "page": "tentacle_octave_page",
            "theme": "tentacle_octave_theme",
            "liquidGlass": "tentacle_octave_liquid_glass",
            "autoSync": "tentacle_octave_offline_autosync",
            "skipLaunchPin": "tentacle_octave_skip_launch_pin",
            "orderOutbox": "tentacle_octave_order_outbox",
        })
    );
}

#[test]
fn a_storage_that_does_not_answer_is_a_refusal_not_a_guess() {
    let host = crate::host::testing::TestHost::new();
    host.platform.fail(true);
    let reply = host.ask(json!({ "domain": "octave", "type": "modeLaunch", "owner": "srv|acc" }));
    assert_eq!(reply["status"], "refused", "{reply}");
}

/// Les Réglages d'Octave écrivent par le cœur : les clés et les valeurs du mobile, le défaut jamais écrit.
#[test]
fn a_device_setting_is_written_as_the_mobile_writes_it() {
    let host = crate::host::testing::TestHost::new();
    host.platform.set_item("tentacle_octave_startup", "tentacle");
    host.platform.set_item("tentacle_octave_offline_autosync", "0");
    let write = |setting: &str, value: Value| {
        let reply = host.ask(
            json!({ "domain": "octave", "type": "deviceSettings", "set": { "setting": setting, "value": value } }),
        );
        assert_eq!(reply["status"], "ok", "{reply}");
        reply["data"].clone()
    };
    assert_eq!(write("theme", json!("light"))["theme"], "light");
    assert_eq!(host.platform.item("tentacle_octave_theme").as_deref(), Some("light"));
    // Une valeur inconnue n'entre jamais telle quelle.
    assert_eq!(write("theme", json!("sepia"))["theme"], "same");
    assert_eq!(host.platform.item("tentacle_octave_theme").as_deref(), Some("same"));
    assert_eq!(write("liquidGlass", json!(false))["liquidGlass"], false);
    assert_eq!(
        host.platform.item("tentacle_octave_liquid_glass").as_deref(),
        Some("false")
    );
    // Allumé : le défaut, la clé s'efface ; coupé : « 0 ».
    assert_eq!(write("autoSync", json!(true))["autoSync"], true);
    assert_eq!(host.platform.item("tentacle_octave_offline_autosync"), None);
    assert_eq!(write("skipLaunchPin", json!(false))["skipLaunchPin"], false);
    assert_eq!(
        host.platform.item("tentacle_octave_skip_launch_pin").as_deref(),
        Some("0")
    );
    assert_eq!(write("startup", json!("last"))["startup"], "last");
    assert_eq!(host.platform.item("tentacle_octave_startup"), None);
    assert_eq!(write("startup", json!("octave"))["startup"], "octave");
    assert_eq!(host.platform.item("tentacle_octave_startup").as_deref(), Some("octave"));
    // La transition douce : allumée d'office (5 s, clé absente) ; coupée : « 0 » ; de 2 à 12 s.
    let told = ask(json!({ "domain": "octave", "type": "deviceSettings" }));
    assert_eq!(told["data"]["crossfadeMs"], 5000.0, "{told}");
    assert_eq!(write("crossfade", json!(0))["crossfadeMs"], 0.0);
    assert_eq!(host.platform.item("tentacle_octave_crossfade").as_deref(), Some("0"));
    assert_eq!(write("crossfade", json!(8000))["crossfadeMs"], 8000.0);
    assert_eq!(host.platform.item("tentacle_octave_crossfade").as_deref(), Some("8000"));
    // Le tri des albums de la bibliothèque : une valeur inconnue n'entre jamais.
    assert_eq!(told["data"]["albumSort"], "recent", "{told}");
    assert_eq!(write("albumSort", json!("name"))["albumSort"], "name");
    assert_eq!(
        host.platform.item("tentacle_octave_album_sort").as_deref(),
        Some("name")
    );
    assert_eq!(write("albumSort", json!("zzz"))["albumSort"], "recent");
    // Le repère de la première visite : montré une fois par appareil (« 1 »).
    assert_eq!(told["data"]["introSeen"], false, "{told}");
    assert_eq!(write("introSeen", json!(true))["introSeen"], true);
    assert_eq!(host.platform.item("tentacle_octave_intro_seen").as_deref(), Some("1"));
    // La dernière playlist (la cible du « + ») : la clé d'api-client ; vide, elle s'efface.
    assert_eq!(told["data"]["lastPlaylist"], Value::Null, "{told}");
    assert_eq!(write("lastPlaylist", json!("pl-1"))["lastPlaylist"], "pl-1");
    assert_eq!(
        host.platform.item("tentacle_octave_last_playlist").as_deref(),
        Some("pl-1")
    );
    assert_eq!(write("lastPlaylist", json!("  "))["lastPlaylist"], Value::Null);
    assert_eq!(host.platform.item("tentacle_octave_last_playlist"), None);
    // Un réglage inconnu est un refus : rien n'est écrit.
    let reply =
        host.ask(json!({ "domain": "octave", "type": "deviceSettings", "set": { "setting": "volume", "value": 1 } }));
    assert_eq!(reply["status"], "refused", "{reply}");
}
