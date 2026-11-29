//! Le registre des fonctions du moteur (`capabilities/features`), EN DIRECT puis AVEC le serveur de
//! banc, confronté au tableau du BRIEF de la refonte (§ 4) : ce qui doit marcher sans serveur Tentacle, et
//! qui le rend. Un écart est listé avec la session qui le porte ; l'essai échoue s'il y en a un.
//! Coupé sans `TENTACLE_LIVE=1`.

mod live;

use serde_json::{Value, json};

/// (clé ou préfixe de clé, fournisseur attendu en direct — `None` : absente —, session propriétaire, ligne du § 4)
const DIRECT: &[(&str, Option<&str>, &str, &str)] = &[
    (
        "account.preferences",
        Some("jellyfin"),
        "comptes",
        "Préférences du compte",
    ),
    ("library.home", Some("jellyfin"), "parcourir", "Accueil"),
    ("library.catalog", Some("jellyfin"), "parcourir", "Bibliothèques"),
    ("library.detail", Some("jellyfin"), "fiche", "Fiche"),
    ("library.userData", Some("jellyfin"), "parcourir", "Ma liste, favoris"),
    (
        "library.personalRating",
        Some("jellyfin"),
        "fiche",
        "Note personnelle (NOUVEAU : chez Jellyfin)",
    ),
    ("discovery.forYou", Some("jellyfin"), "fiche", "« Pour vous »"),
    (
        "discovery.dismiss",
        Some("jellyfin"),
        "fiche",
        "« Ne plus me proposer »",
    ),
    (
        "discovery.libraryAdditions",
        Some("jellyfin"),
        "ensemble",
        "Nouveautés (vérification différée)",
    ),
    (
        "discovery.localTrailers",
        Some("jellyfin"),
        "fiche",
        "Bandes-annonces de la bibliothèque",
    ),
    (
        "discovery.trailerRelay",
        Some("jellyfin"),
        "fiche",
        "Bandes-annonces YouTube : résolues par l'appareil",
    ),
    (
        "discovery.outsideLibrary",
        None,
        "fiche",
        "Hors bibliothèque : serveur seulement",
    ),
    ("playback.segments", Some("jellyfin"), "lecture", "Passages"),
    (
        "offline.keep",
        Some("jellyfin"),
        "lecture",
        "Hors ligne (films, séries)",
    ),
    ("octave.library", Some("jellyfin"), "octave", "Octave : bibliothèque"),
    ("octave.playlists", Some("jellyfin"), "octave", "Octave : playlists"),
    ("octave.favorites", Some("jellyfin"), "octave", "Octave : favoris"),
    (
        "octave.offline",
        Some("jellyfin"),
        "octave",
        "Octave : hors ligne EN DIRECT",
    ),
    ("family.", Some("*"), "comptes", "Famille EN DIRECT (NOUVEAU)"),
    (
        "watchTogether.session",
        Some("jellyfin"),
        "ensemble",
        "Watch Together par SyncPlay",
    ),
    (
        "watchTogether.chat",
        None,
        "ensemble",
        "Chat de Watch Together : serveur seulement",
    ),
    (
        "extensions.titles",
        None,
        "extensions",
        "Extensions : absentes en direct",
    ),
];

/// Avec un serveur Tentacle qui déclare tout (banc `1.50.0+preview.refonte`).
const SERVER: &[(&str, Option<&str>, &str, &str)] = &[
    (
        "account.preferences",
        Some("tentacle"),
        "comptes",
        "Préférences : le serveur synchronise",
    ),
    ("library.personalRating", Some("tentacle"), "fiche", "Note personnelle"),
    ("discovery.forYou", Some("tentacle"), "fiche", "« Pour vous »"),
    ("discovery.trendingNow", Some("tentacle"), "fiche", "Tendances"),
    ("playback.segments", Some("tentacle"), "lecture", "Passages"),
    (
        "offline.serverPrepare",
        Some("tentacle"),
        "lecture",
        "Allégé préparé par le serveur",
    ),
    ("octave.library", Some("tentacle"), "octave", "Octave"),
    ("octave.offline", Some("tentacle"), "octave", "Octave hors ligne"),
    ("family.", Some("tentacle"), "comptes", "Famille du serveur"),
    (
        "watchTogether.session",
        Some("tentacle"),
        "ensemble",
        "Watch Together, canal du serveur",
    ),
    (
        "watchTogether.chat",
        Some("tentacle"),
        "ensemble",
        "Chat de Watch Together",
    ),
    ("extensions.titles", Some("tentacle"), "extensions", "Extensions"),
];

fn provider(state: &Value) -> String {
    if state["available"] != true {
        return "—".to_owned();
    }
    let provider = &state["provider"];
    provider
        .as_str()
        .map(str::to_lowercase)
        .or_else(|| provider.as_object().and_then(|o| o.keys().next().cloned()))
        .unwrap_or_else(|| provider.to_string())
}

fn compare(mode: &str, expected: &[(&str, Option<&str>, &str, &str)], gaps: &mut Vec<String>) {
    let view = live::ok(&json!({ "domain": "capabilities", "type": "refresh" }));
    assert_eq!(view["settled"], true, "{mode} : registre réglé");
    let states = view["features"].as_array().cloned().unwrap_or_default();
    for (key, wanted, owner, line) in expected {
        let matching: Vec<&Value> = states
            .iter()
            .filter(|state| {
                state["key"].as_str().is_some_and(|k| {
                    if key.ends_with('.') {
                        k.starts_with(key)
                    } else {
                        k == *key
                    }
                })
            })
            .collect();
        let got: Vec<String> = matching.iter().map(|state| provider(state)).collect();
        let shown = if matching.is_empty() {
            "(clé inconnue du registre)".to_owned()
        } else {
            got.join("/")
        };
        let fine = match wanted {
            None => matching.is_empty() || got.iter().all(|p| p == "—"),
            Some("*") => got.iter().any(|p| p != "—"),
            Some(wanted) => !got.is_empty() && got.iter().all(|p| p.contains(wanted)),
        };
        live::report(&format!(
            "{mode:7} | {key:28} | attendu {:9} | obtenu {shown:24} | {}",
            wanted.unwrap_or("absente"),
            if fine { "OK" } else { "ÉCART" }
        ));
        if !fine {
            gaps.push(format!(
                "[{owner}] {mode} — {line} : `{key}` attendu {}, obtenu {shown}",
                wanted.unwrap_or("absente")
            ));
        }
    }
}

#[test]
fn the_engine_registry_matches_what_the_brief_promises() {
    let Some(banc) = live::banc() else { return };
    let _engine = live::Engine::start("features", "mobile");
    let mut gaps = Vec::new();

    live::login_direct(&banc, &banc.user, &banc.password);
    compare("direct", DIRECT, &mut gaps);
    live::ok(&json!({ "domain": "session", "type": "logout" }));

    live::login_server(&banc, &banc.user, &banc.password);
    compare("serveur", SERVER, &mut gaps);
    live::ok(&json!({ "domain": "session", "type": "logout" }));

    for gap in &gaps {
        live::report(&format!("ÉCART {gap}"));
    }
    assert!(gaps.is_empty(), "{} écart(s) au BRIEF § 4", gaps.len());
}
