//! L'écran des nouveautés : la sélection (bornes, public, serveur, appareil),
//! et la porte par la porte (première installation, mise à jour, fermeture).

use serde_json::{Value, json};

use super::model::{Feature, Kind, Release};
use super::registry::WHATS_NEW_RELEASES;
use super::select::{Audience, is_newer_version, select};
use crate::host::testing::TestHost;

const NONE: Audience<'static> = Audience {
    is_admin: false,
    capabilities: &[],
    traits: &[],
};

#[test]
fn versions_compare_like_the_old_web() {
    assert!(is_newer_version("1.30.0", "1.29.9"));
    assert!(is_newer_version("v1.10", "1.9.9"));
    assert!(!is_newer_version("1.30.0", "1.30"));
    assert!(!is_newer_version("1.2.x", "1.2.0"), "une partie illisible vaut 0");
}

#[test]
fn the_registry_runs_newest_first() {
    for pair in WHATS_NEW_RELEASES.windows(2) {
        assert!(
            is_newer_version(pair[0].version, pair[1].version),
            "{} puis {}",
            pair[0].version,
            pair[1].version
        );
    }
    let total: usize = WHATS_NEW_RELEASES.iter().map(|release| release.features.len()).sum();
    assert_eq!(
        total, 75,
        "le registre de l'ancien web, entier, les 8 de la 1.50 et les 6 de la 1.60"
    );
}

#[test]
fn the_selection_keeps_seen_lt_v_le_current_newest_first_and_capped() {
    const OLD: &[Feature] = &[Feature::new("v1_0_0", "a", Kind::New, "A")];
    const MID: &[Feature] = &[
        Feature::new("v1_1_0", "b", Kind::Improved, "B").capability("music.library"),
        Feature::new("v1_1_0", "c", Kind::Fixed, "C").admin_only(),
        Feature::new("v1_1_0", "d", Kind::New, "D")
            .requires("liquidGlass")
            .route("/settings"),
    ];
    let releases = [
        Release::new("1.2.0", &[]),
        Release::new("1.1.0", MID),
        Release::new("1.0.0", OLD),
    ];
    let none = select(Some("1.1.0"), Some("1.0.0"), &releases, &NONE, 12);
    assert!(
        none.features.is_empty(),
        "rien que ce compte, ce serveur, cet appareil puisse avoir"
    );
    assert_eq!(none.to, Some("1.1.0"), "la version retenue reste, vide");
    let traits = ["liquidGlass".to_owned()];
    let all = Audience {
        is_admin: true,
        capabilities: &["music.library"],
        traits: &traits,
    };
    let picked = select(Some("1.2.0"), None, &releases, &all, 12);
    let ids: Vec<&str> = picked.features.iter().map(|feature| feature.id).collect();
    assert_eq!(ids, ["b", "c", "d", "a"]);
    assert!(picked.spans_releases);
    assert_eq!(picked.features[0].title_key, "v1_1_0_b_title");
    assert_eq!(picked.features[2].route, Some("/settings"));
    assert_eq!(
        select(Some("1.2.0"), None, &releases, &all, 2).features.len(),
        2,
        "plafonnée"
    );
}

fn decide(host: &TestHost, current: &str) -> Value {
    host.ask(
        json!({ "domain": "library", "type": "whatsNewDecide", "current": current, "isAdmin": false, "traits": [] }),
    )["data"]
        .clone()
}

#[test]
fn a_fresh_install_shows_nothing_and_an_update_from_before_shows_what_came_since() {
    let host = TestHost::with_direct_session();
    // Première installation (à la connexion) : notée, rien montré ensuite.
    let fresh = host.ask(json!({ "domain": "library", "type": "whatsNewFreshInstall", "version": "1.50.0" }));
    assert_eq!(fresh["data"], true);
    assert_eq!(host.platform.item("tentacle_whats_new_seen").as_deref(), Some("1.50.0"));
    assert_eq!(decide(&host, "1.50.0")["kind"], "nothing");

    // Mis à jour depuis 1.21.2 : ce qui est venu depuis, sans ce qui exige un serveur (direct).
    let host = TestHost::with_direct_session();
    host.platform.set_item("tentacle_whats_new_seen", "1.21.2");
    let shown = decide(&host, "1.24.0");
    assert_eq!(shown["kind"], "show", "{shown}");
    assert_eq!(shown["selection"]["to"], "1.24.0");
    assert!(shown["selection"]["features"].as_array().unwrap().len() > 1);
    // Fermer : la version courante est vue.
    host.ask(json!({ "domain": "library", "type": "whatsNewSeen", "version": "1.24.0" }));
    assert_eq!(decide(&host, "1.24.0")["kind"], "nothing");

    // Sans version donnée : celle que l'appareil déclare (le banc : « 1.0.0 »).
    let host = TestHost::with_direct_session();
    let device = host.ask(json!({ "domain": "library", "type": "whatsNewSeen" }));
    assert_eq!(device["data"], true, "{device}");
    assert!(host.platform.item("tentacle_whats_new_seen").is_some());

    // Un intervalle sans rien : la version courante est notée tout de suite.
    let host = TestHost::with_direct_session();
    host.platform.set_item("tentacle_whats_new_seen", "1.41.0");
    assert_eq!(decide(&host, "1.42.0")["kind"], "nothing");
    assert_eq!(host.platform.item("tentacle_whats_new_seen").as_deref(), Some("1.42.0"));
}

#[test]
fn the_floor_is_the_release_before_the_newest_one_not_after_current() {
    use super::select::unseen_floor;
    let releases = [
        Release::new("1.50.0", &[]),
        Release::new("1.42.0", &[]),
        Release::new("1.41.0", &[]),
    ];
    assert_eq!(unseen_floor("1.50.0", &releases), Some("1.42.0"));
    assert_eq!(
        unseen_floor("1.50.3", &releases),
        Some("1.42.0"),
        "un correctif garde sa version"
    );
    assert_eq!(unseen_floor("1.42.0", &releases), Some("1.41.0"));
    assert_eq!(unseen_floor("1.41.0", &releases), None, "rien avant elle");
    assert_eq!(unseen_floor("1.0.0", &releases), None);
}

#[test]
fn never_noted_shows_the_current_version_alone_never_the_whole_registry() {
    // J-3 : le bureau GPUI ouvert sans version vue (profil d'Electron repris sans elle) montrait
    // les 12 premières nouveautés du registre (1.40 → 1.24). Désormais : la version courante seule.
    let host = TestHost::with_direct_session();
    let shown = decide(&host, "1.28.2");
    assert_eq!(shown["kind"], "show", "{shown}");
    let features = shown["selection"]["features"].as_array().unwrap();
    let ids: Vec<&str> = features.iter().map(|feature| feature["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["forYou"], "la 1.28.2 seule, pas la 1.28.0 ni avant");
    assert_eq!(shown["selection"]["spansReleases"], false);
    assert_eq!(shown["selection"]["to"], "1.28.2");

    // Une version courante sans rien pour ce compte : rien, et elle est notée.
    let host = TestHost::with_direct_session();
    let none = decide(&host, "1.41.0");
    assert_eq!(none["kind"], "nothing", "{none}");
    assert_eq!(host.platform.item("tentacle_whats_new_seen").as_deref(), Some("1.41.0"));
}

#[test]
fn the_scene_media_answers_even_when_the_library_does_not() {
    // Une source qui échoue n'est qu'une source de moins : les scènes retombent sur leurs aplats.
    let host = TestHost::with_direct_session();
    let media = host.ask(json!({ "domain": "library", "type": "whatsNewMedia" }));
    assert_eq!(media["type"], "whatsNewMedia", "{media}");
    assert!(media["data"]["posters"].is_array(), "{media}");
}

#[test]
fn an_electron_1_42_profile_sees_the_1_50_alone() {
    // J-3, le cas de Damien : la version vue d'Electron (1.42.0), reprise par la migration.
    let host = TestHost::with_direct_session();
    host.platform.set_item("tentacle_whats_new_seen", "1.42.0");
    let shown = decide(&host, "1.50.0");
    assert_eq!(shown["kind"], "show", "{shown}");
    let features = shown["selection"]["features"].as_array().unwrap();
    assert!(features.iter().all(|feature| feature["version"] == "1.50.0"), "{shown}");
    let ids: Vec<&str> = features.iter().map(|feature| feature["id"].as_str().unwrap()).collect();
    assert_eq!(ids[..2], ["nativeApp", "redesign"]);
    assert!(!ids.contains(&"nativeGlass"), "le verre exige le trait de l'appareil");
    assert_eq!(shown["selection"]["spansReleases"], false);
    // Le même appareil, jamais rien noté (Electron illisible) : la même chose, par le plancher.
    let host = TestHost::with_direct_session();
    let floor = decide(&host, "1.50.0");
    assert_eq!(floor["selection"]["features"], shown["selection"]["features"]);
}

#[test]
fn a_screen_closed_before_its_revision_is_shown_once_more() {
    // Le TestFlight 1533332 a noté « 1.50.0 » en fermant le MAUVAIS écran (le registre d'Electron).
    let host = TestHost::with_direct_session();
    host.platform.set_item("tentacle_whats_new_seen", "1.50.0");
    let shown = decide(&host, "1.50.0");
    assert_eq!(shown["kind"], "show", "{shown}");
    assert!(
        shown["selection"]["features"]
            .as_array()
            .unwrap()
            .iter()
            .all(|feature| feature["version"] == "1.50.0")
    );
    host.ask(json!({ "domain": "library", "type": "whatsNewSeen", "version": "1.50.0" }));
    assert_eq!(
        host.platform.item("tentacle_whats_new_revision").as_deref(),
        Some("1.50.0#1")
    );
    assert_eq!(decide(&host, "1.50.0")["kind"], "nothing", "une fois seulement");

    // Une première installation note aussi la révision : rien à revoir.
    let host = TestHost::with_direct_session();
    host.ask(json!({ "domain": "library", "type": "whatsNewFreshInstall", "version": "1.50.0" }));
    assert_eq!(decide(&host, "1.50.0")["kind"], "nothing");

    // Une version plus récente vue (retour en arrière) : rien, révision ou pas.
    let host = TestHost::with_direct_session();
    host.platform.set_item("tentacle_whats_new_seen", "1.51.0");
    assert_eq!(decide(&host, "1.50.0")["kind"], "nothing");
}

#[test]
fn the_1_60_waits_for_its_number_then_shows_once() {
    let host = TestHost::with_direct_session();
    host.platform.set_item("tentacle_whats_new_seen", "1.50.0");
    assert_eq!(
        decide(&host, "1.52.0")["kind"],
        "nothing",
        "écrite d'avance, jamais annoncée avant la mise à jour"
    );
    let shown = decide(&host, "1.60.0");
    assert_eq!(shown["kind"], "show", "{shown}");
    let features = shown["selection"]["features"].as_array().unwrap();
    assert_eq!(features.len(), 6, "{shown}");
    assert!(features.iter().all(|feature| feature["version"] == "1.60.0"), "{shown}");
    host.ask(json!({ "domain": "library", "type": "whatsNewSeen", "version": "1.60.0" }));
    assert_eq!(decide(&host, "1.60.0")["kind"], "nothing", "une fois seulement");
}
