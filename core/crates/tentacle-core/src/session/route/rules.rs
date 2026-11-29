//! Les RÈGLES du routage — pures, sans réseau : qui peut parler à Jellyfin
//! en direct quand un serveur Tentacle est là, par quelles adresses le
//! tenter, et ce qui retient un compte sur le relais.

use serde_json::Value;

use super::JellyfinRouteReason;
use crate::host::Platform;
use crate::net::normalize_base_url;

/// Un jeton FRAPPÉ par le serveur Tentacle (TV jumelée, session de profil,
/// « voir en tant que ») : un JWT, trois parties. Un jeton Jellyfin n'a
/// jamais de point. La même règle que le serveur (`routes/config.ts`).
pub fn is_tentacle_token(token: &str) -> bool {
    token.contains('.') && token.split('.').count() == 3
}

/// Une session avec serveur peut-elle tenter le direct ? Non pour le web (il
/// vit chez le serveur), la TV (jumelée : un jeton d'appareil), et tout jeton
/// qui n'est pas un jeton Jellyfin de l'utilisateur.
pub fn eligibility(platform: Platform, token: Option<&str>) -> Result<(), JellyfinRouteReason> {
    match platform {
        Platform::Web => return Err(JellyfinRouteReason::Web),
        Platform::Tv | Platform::Server => return Err(JellyfinRouteReason::DeviceToken),
        Platform::Mobile | Platform::Desktop => {}
    }
    match token.filter(|token| !token.is_empty()) {
        None => Err(JellyfinRouteReason::NoToken),
        Some(token) if is_tentacle_token(token) => Err(JellyfinRouteReason::DeviceToken),
        Some(_) => Ok(()),
    }
}

/// Les adresses de Jellyfin que le serveur PUBLIE (`GET /api/config` →
/// `addresses`), la locale d'abord : le serveur ne la donne qu'à un client du
/// réseau local, et seulement si la lecture directe est allumée.
pub fn candidates(config: &Value) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for pointer in ["/addresses/local/jellyfin", "/addresses/public/jellyfin"] {
        let Some(url) = config.pointer(pointer).and_then(Value::as_str) else {
            continue;
        };
        let url = normalize_base_url(url);
        let web = url.starts_with("http://") || url.starts_with("https://");
        if web && !found.iter().any(|known| known.eq_ignore_ascii_case(url)) {
            found.push(url.to_owned());
        }
    }
    found
}

/// Une restriction que le compte porte et que Jellyfin NE tient PAS seul —
/// relevé du mandataire `/api/jellyfin` (rapport « routage », § 2 b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restriction {
    /// Politique absente ou illisible : fermé à l'échec.
    Unreadable,
    /// Bibliothèques bornées : Jellyfin rend leurs titres par `Ids`, `ParentId`, série.
    Libraries,
    /// Contrôle parental : Jellyfin sert le FLUX d'un titre que le compte ne voit pas.
    Parental,
    /// Lecture ou conversions interdites : Jellyfin ne les garde pas.
    Playback,
}

/// La restriction qui retient ce compte sur le relais, d'après la politique
/// que Jellyfin rend (`/Users/Me` → `Policy`). `None` : rien ne s'y oppose.
/// Un administrateur n'est jamais retenu : il peut tout changer lui-même.
pub fn restriction(policy: Option<&Value>) -> Option<Restriction> {
    let Some(policy) = policy.filter(|policy| policy.is_object()) else {
        return Some(Restriction::Unreadable);
    };
    if policy.get("IsAdministrator").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let flag = |name: &str| policy.get(name).and_then(Value::as_bool);
    let listed = |name: &str| {
        policy
            .get(name)
            .and_then(Value::as_array)
            .is_some_and(|list| !list.is_empty())
    };
    match flag("EnableAllFolders") {
        None => return Some(Restriction::Unreadable),
        Some(false) => return Some(Restriction::Libraries),
        Some(true) if listed("BlockedMediaFolders") => return Some(Restriction::Libraries),
        Some(true) => {}
    }
    let rated = policy.get("MaxParentalRating").is_some_and(Value::is_number);
    if rated
        || ["BlockedTags", "AllowedTags", "BlockUnratedItems"]
            .into_iter()
            .any(listed)
    {
        return Some(Restriction::Parental);
    }
    let playback = [
        "EnableMediaPlayback",
        "EnableVideoPlaybackTranscoding",
        "EnableAudioPlaybackTranscoding",
        "EnablePlaybackRemuxing",
    ];
    if playback.into_iter().any(|name| flag(name) == Some(false)) {
        return Some(Restriction::Playback);
    }
    None
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_a_jellyfin_token_of_a_phone_or_a_desktop_may_try_the_direct_route() {
        assert_eq!(eligibility(Platform::Mobile, Some("0123abcd")), Ok(()));
        assert_eq!(eligibility(Platform::Desktop, Some("0123abcd")), Ok(()));
        assert_eq!(
            eligibility(Platform::Web, Some("0123abcd")),
            Err(JellyfinRouteReason::Web)
        );
        assert_eq!(
            eligibility(Platform::Tv, Some("0123abcd")),
            Err(JellyfinRouteReason::DeviceToken)
        );
        assert_eq!(
            eligibility(Platform::Mobile, Some("a.b.c")),
            Err(JellyfinRouteReason::DeviceToken)
        );
        assert_eq!(
            eligibility(Platform::Mobile, Some("")),
            Err(JellyfinRouteReason::NoToken)
        );
        assert_eq!(eligibility(Platform::Desktop, None), Err(JellyfinRouteReason::NoToken));
        assert!(!is_tentacle_token("a.b"), "deux parties : pas un JWT");
    }

    #[test]
    fn the_published_addresses_come_local_first_without_doubles() {
        let config = json!({ "addresses": {
            "local": { "tentacle": "http://192.168.1.2:3000", "jellyfin": "http://192.168.1.2:8096/" },
            "public": { "tentacle": null, "jellyfin": "https://jf.example.test" } } });
        assert_eq!(
            candidates(&config),
            ["http://192.168.1.2:8096", "https://jf.example.test"]
        );
        let same = json!({ "addresses": { "local": { "jellyfin": "https://JF.test" },
            "public": { "jellyfin": "https://jf.test/" } } });
        assert_eq!(candidates(&same), ["https://JF.test"]);
        // Serveur d'avant 1.24.0, lecture directe coupée, adresse sans schéma : rien.
        assert!(candidates(&json!({ "version": "1.23.0" })).is_empty());
        assert!(
            candidates(&json!({ "addresses": { "local": { "jellyfin": null }, "public": { "jellyfin": "" } } }))
                .is_empty()
        );
        assert!(candidates(&json!({ "addresses": { "public": { "jellyfin": "jf.test" } } })).is_empty());
    }

    fn open() -> Value {
        json!({ "IsAdministrator": false, "EnableAllFolders": true, "BlockedMediaFolders": [],
            "MaxParentalRating": null, "BlockedTags": [], "AllowedTags": [], "BlockUnratedItems": [],
            "EnableMediaPlayback": true, "EnableVideoPlaybackTranscoding": true,
            "EnableAudioPlaybackTranscoding": true, "EnablePlaybackRemuxing": true,
            "RemoteClientBitrateLimit": 8000000, "IsDisabled": false, "AccessSchedules": [] })
    }

    fn with(field: &str, value: Value) -> Value {
        let mut policy = open();
        policy[field] = value;
        policy
    }

    #[test]
    fn an_open_account_is_not_held_back_and_what_jellyfin_holds_does_not_count() {
        assert_eq!(restriction(Some(&open())), None);
        // Plafond distant, plages horaires : Jellyfin les tient lui-même en direct.
        assert_eq!(
            restriction(Some(&with("AccessSchedules", json!([{ "DayOfWeek": "Monday" }])))),
            None
        );
    }

    #[test]
    fn each_restriction_jellyfin_does_not_hold_keeps_the_account_on_the_relay() {
        let cases = [
            (with("EnableAllFolders", json!(false)), Restriction::Libraries),
            (with("BlockedMediaFolders", json!(["x"])), Restriction::Libraries),
            (with("MaxParentalRating", json!(13)), Restriction::Parental),
            (with("BlockedTags", json!(["horreur"])), Restriction::Parental),
            (with("AllowedTags", json!(["enfants"])), Restriction::Parental),
            (with("BlockUnratedItems", json!(["Movie"])), Restriction::Parental),
            (with("EnableMediaPlayback", json!(false)), Restriction::Playback),
            (
                with("EnableVideoPlaybackTranscoding", json!(false)),
                Restriction::Playback,
            ),
            (
                with("EnableAudioPlaybackTranscoding", json!(false)),
                Restriction::Playback,
            ),
            (with("EnablePlaybackRemuxing", json!(false)), Restriction::Playback),
        ];
        for (policy, expected) in cases {
            assert_eq!(restriction(Some(&policy)), Some(expected), "{policy}");
        }
    }

    #[test]
    fn an_unreadable_policy_holds_back_and_an_administrator_never_is() {
        assert_eq!(restriction(None), Some(Restriction::Unreadable));
        assert_eq!(restriction(Some(&json!("x"))), Some(Restriction::Unreadable));
        assert_eq!(
            restriction(Some(&json!({ "IsAdministrator": false }))),
            Some(Restriction::Unreadable)
        );
        let admin = json!({ "IsAdministrator": true, "EnableAllFolders": false, "MaxParentalRating": 10 });
        assert_eq!(restriction(Some(&admin)), None);
    }
}
