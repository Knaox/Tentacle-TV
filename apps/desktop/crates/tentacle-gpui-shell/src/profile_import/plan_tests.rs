//! Les règles de la reprise (`plan.rs`) : le cas d'une mise à jour depuis Electron (J-1), et ceux
//! d'une app qui a déjà servi (J-2).

use std::collections::{BTreeMap, BTreeSet};

use super::{ELECTRON_SEEN_FLOOR, MAX_VALUE_BYTES, Origin, SessionChoice, Source, Step, importable, plan};

fn source(origin: Origin, pairs: &[(&str, &str)]) -> Source {
    Source {
        origin,
        pairs: pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect(),
    }
}

fn electron() -> Source {
    source(
        Origin::Electron,
        &[
            ("tentacle_server_url", "http://serveur.test"),
            ("tentacle_token", "jeton-electron"),
            ("tentacle_user", "{\"Id\":\"u\"}"),
            ("tentacle_device_id", "graine-electron"),
            ("tentacle_language", "en"),
            ("tentacle_whats_new_seen", "1.43.0"),
            ("tentacle_profile_launch_stay", "{\"profileId\":\"p\"}"),
            ("tentacle_query_cache_v1", "{…}"),
            ("tentacle_debug_onglet", "x"),
            ("disclaimer_accepted", "true"),
        ],
    )
}

fn applied(steps: &[Step]) -> BTreeMap<String, Option<String>> {
    steps
        .iter()
        .map(|step| match step {
            Step::Set(key, value) => (key.clone(), Some(value.clone())),
            Step::Remove(key) => (key.clone(), None),
        })
        .collect()
}

fn set(map: &BTreeMap<String, Option<String>>, key: &str) -> Option<String> {
    map.get(key).cloned().flatten()
}

/// J-1 : une app neuve après Electron — tout passe, la session entière, sauf les caches.
#[test]
fn a_fresh_app_takes_everything_electron_knew() {
    let result = plan(&|_| None, &[electron()], true);
    assert_eq!(result.session, SessionChoice::From(Origin::Electron));
    let map = applied(&result.steps);
    assert_eq!(set(&map, "tentacle_token").as_deref(), Some("jeton-electron"));
    assert_eq!(
        set(&map, "tentacle_device_id").as_deref(),
        Some("graine-electron"),
        "le même appareil"
    );
    assert_eq!(set(&map, "tentacle_whats_new_seen").as_deref(), Some("1.43.0"));
    assert_eq!(
        set(&map, "tentacle_profile_launch_stay").as_deref(),
        Some("{\"profileId\":\"p\"}")
    );
    for left in [
        "tentacle_query_cache_v1",
        "tentacle_debug_onglet",
        "disclaimer_accepted",
    ] {
        assert!(!map.contains_key(left), "{left} reste derrière");
    }
    assert_eq!(result.filled, 3);
}

/// J-2 : l'app a déjà une session (Damien s'est reconnecté) — rien de la session d'Electron, pas
/// même son jeton ; ce qui manque se comble, ce qui est là reste.
#[test]
fn a_session_already_there_wins_and_only_gaps_are_filled() {
    let here: BTreeSet<&str> = [
        "tentacle_user",
        "tentacle_token",
        "tentacle_device_id",
        "tentacle_language",
    ]
    .into();
    let result = plan(&|key| here.contains(key).then(|| "là".to_owned()), &[electron()], true);
    assert_eq!(result.session, SessionChoice::Kept);
    let map = applied(&result.steps);
    for key in [
        "tentacle_token",
        "tentacle_user",
        "tentacle_device_id",
        "tentacle_server_url",
        "tentacle_language",
    ] {
        assert!(!map.contains_key(key), "{key} ne s'écrase pas");
    }
    assert_eq!(set(&map, "tentacle_whats_new_seen").as_deref(), Some("1.43.0"));
    assert!(
        result.steps.iter().all(|step| matches!(step, Step::Set(..))),
        "rien n'est effacé"
    );
}

/// J-2, l'app livrée après la 1.50 TestFlight : la session de la 1.50 (plus récente) gagne sur celle
/// d'Electron ; les réglages de la 1.50 passent avant ceux d'Electron.
#[test]
fn the_previous_gpui_profile_comes_before_electron() {
    let previous = source(
        Origin::Previous,
        &[
            ("tentacle_user", "{\"Id\":\"u\"}"),
            ("tentacle_device_id", "graine-150"),
            ("tentacle_server_url", "http://serveur.test"),
            ("tentacle_whats_new_seen", "1.50.0"),
        ],
    );
    let result = plan(&|_| None, &[previous, electron()], true);
    assert_eq!(result.session, SessionChoice::From(Origin::Previous));
    let map = applied(&result.steps);
    assert_eq!(set(&map, "tentacle_device_id").as_deref(), Some("graine-150"));
    assert_eq!(set(&map, "tentacle_whats_new_seen").as_deref(), Some("1.50.0"));
    assert_eq!(
        set(&map, "tentacle_language").as_deref(),
        Some("en"),
        "le reste d'Electron comble"
    );
    // Le jeton de la 1.50 est au coffre (Trousseau partagé) : celui d'Electron n'y entre pas.
    assert!(!map.contains_key("tentacle_token"));
}

/// Un bloc repris ne se mêle pas aux restes d'une session morte d'ici (identité adoptée).
#[test]
fn a_taken_session_clears_what_does_not_belong_to_it_but_never_the_seed() {
    let here: BTreeSet<&str> = ["tentacle_device_id_jf", "tentacle_device_id", "tentacle_direct_session"].into();
    let result = plan(&|key| here.contains(key).then(|| "là".to_owned()), &[electron()], true);
    assert!(result.steps.contains(&Step::Remove("tentacle_device_id_jf".into())));
    assert!(result.steps.contains(&Step::Remove("tentacle_direct_session".into())));
    assert!(
        result
            .steps
            .contains(&Step::Set("tentacle_device_id".into(), "graine-electron".into()))
    );
}

/// Electron déconnecté : pas de session, mais le serveur et la graine se reprennent (connexion
/// préremplie, même appareil).
#[test]
fn without_any_session_the_server_and_the_seed_still_come() {
    let logged_out = source(
        Origin::Electron,
        &[
            ("tentacle_server_url", "http://serveur.test"),
            ("tentacle_device_id", "graine-electron"),
            ("tentacle_token", "jeton-mort"),
        ],
    );
    let result = plan(&|_| None, &[logged_out], true);
    assert_eq!(result.session, SessionChoice::None);
    let map = applied(&result.steps);
    assert_eq!(set(&map, "tentacle_server_url").as_deref(), Some("http://serveur.test"));
    assert_eq!(set(&map, "tentacle_device_id").as_deref(), Some("graine-electron"));
    assert!(
        !map.contains_key("tentacle_token"),
        "un jeton sans session ne passe pas"
    );
}

#[test]
fn caches_markers_and_the_media_root_never_pass() {
    let big = "x".repeat(MAX_VALUE_BYTES + 1);
    assert!(!importable(Origin::Electron, "tentacle_octave_search_listens", &big));
    assert!(importable(Origin::Electron, "tentacle_octave_search_listens", "[]"));
    assert!(!importable(Origin::Previous, "tentacle_profile_import", "{}"));
    assert!(!importable(Origin::Previous, "tentacle_downloads_root", "/ailleurs"));
    assert!(
        importable(Origin::Previous, "tentacle_debug_onglet", "x"),
        "la 1.50 parle déjà ce format"
    );
    assert!(!importable(Origin::Electron, "tentacle_octave_art_known", "[]"));
}

/// Les nouveautés vues : jamais un recul ; un Electron trouvé sans version → 1.49.0 (la 1.50 se montre).
#[test]
fn the_seen_whats_new_version_only_moves_forward() {
    let seen = |result: &super::Plan| {
        result.steps.iter().find_map(|step| match step {
            Step::Set(key, value) if key == "tentacle_whats_new_seen" => Some(value.clone()),
            _ => None,
        })
    };
    let old = source(Origin::Electron, &[("tentacle_whats_new_seen", " 1.43.0 ")]);
    assert_eq!(
        seen(&plan(&|_| None, std::slice::from_ref(&old), true)).as_deref(),
        Some("1.43.0")
    );
    let here_newer = |key: &str| (key == "tentacle_whats_new_seen").then(|| "1.50.0".to_owned());
    assert_eq!(
        seen(&plan(&here_newer, std::slice::from_ref(&old), true)),
        None,
        "jamais un recul"
    );
    let here_older = |key: &str| (key == "tentacle_whats_new_seen").then(|| "1.9.0".to_owned());
    assert_eq!(
        seen(&plan(&here_older, std::slice::from_ref(&old), true)).as_deref(),
        Some("1.43.0"),
        "1.43 > 1.9"
    );
    let previous = source(Origin::Previous, &[("tentacle_whats_new_seen", "1.50.0")]);
    assert_eq!(
        seen(&plan(&|_| None, &[old, previous], true)).as_deref(),
        Some("1.50.0"),
        "la plus récente des sources"
    );
    let nothing = source(Origin::Electron, &[("tentacle_language", "fr")]);
    assert_eq!(
        seen(&plan(&|_| None, std::slice::from_ref(&nothing), true)).as_deref(),
        Some(ELECTRON_SEEN_FLOOR)
    );
    assert_eq!(
        seen(&plan(&|_| None, &[], true)).as_deref(),
        Some(ELECTRON_SEEN_FLOOR),
        "Electron illisible"
    );
    assert_eq!(seen(&plan(&|_| None, &[], false)), None, "installation neuve : rien");
    let garbage = source(Origin::Electron, &[("tentacle_whats_new_seen", "jamais")]);
    assert_eq!(
        seen(&plan(&|_| None, &[garbage], true)).as_deref(),
        Some(ELECTRON_SEEN_FLOOR)
    );
}
