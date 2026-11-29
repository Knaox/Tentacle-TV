//! Les sessions de transcodage du direct : leur identifiant vient de l'aléa
//! que l'APPELANT donne au moteur — qui, lui, ne connaît ni hôte ni hasard.

use super::engine_bench::{bench, direct};
use crate::offline::engine::engine_types::{EngineLimits, EngineOutput};
use crate::offline::engine::rows::OfflineVariant;

/// La valeur d'un paramètre d'une adresse.
fn query_value<'a>(url: &'a str, name: &str) -> &'a str {
    url.split(['?', '&'])
        .find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or_else(|| panic!("{name} absent de {url}"))
}

#[test]
fn a_transcode_session_takes_the_identifier_drawn_by_the_caller_or_derives_one() {
    let mut bench = bench();
    // Trois tirages : un bon, un trop court, un qui casserait une adresse.
    let mut draws = ["0123456789abcdef0123456789abcdef", "court", "pas/une&adresse=sûre"].into_iter();
    bench
        .engine
        .set_session_ids(move || draws.next().unwrap_or_default().to_owned());
    let limits = EngineLimits {
        parallel: 3,
        ..EngineLimits::default()
    };
    bench.engine.set_limits(limits, 0).expect("réglage");
    // Des identifiants de Jellyfin : 32 chiffres hexadécimaux.
    for index in 1..=3 {
        bench.add(&format!("{index:032x}"), OfflineVariant::Light, index);
    }
    let started = bench.engine.start(direct(), 1_000).expect("démarrage");
    let urls: Vec<&str> = started
        .iter()
        .filter_map(|output| match output {
            EngineOutput::Playlist { url, .. } => Some(url.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(urls.len(), 3);
    // Le tirage de l'appelant, tel quel — et l'appareil annoncé en dérive.
    assert_eq!(
        query_value(urls[0], "playSessionId"),
        "0123456789abcdef0123456789abcdef"
    );
    assert_eq!(query_value(urls[0], "deviceId"), "tentacle-dl-01234567");
    // Un tirage inutilisable n'entre jamais dans une adresse : l'heure, le
    // fichier et un compteur donnent un identifiant sûr, et jamais deux fois le même.
    let derived: Vec<&str> = urls[1..].iter().map(|url| query_value(url, "playSessionId")).collect();
    for session in &derived {
        assert_eq!(session.len(), 32, "{session}");
        assert!(session.bytes().all(|byte| byte.is_ascii_hexdigit()), "{session}");
    }
    assert_ne!(derived[0], derived[1]);
}
