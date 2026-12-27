//! Le jeton d'une adresse de MÉDIA qui part en direct chez Jellyfin.
//!
//! ⚠️ La SEULE place où un jeton entre dans une adresse : un lecteur vidéo
//! ne sait pas poser d'en-tête sur ce qu'il demande (segments, sous-titres).
//! Ces adresses ne se journalisent jamais. Toute requête du cœur, elle, porte
//! son jeton en en-tête (`client`).
//!
//! Portage à l'identique de `withDirectApiKey` (api-client, `directAuth.ts`).

use crate::text::encode_uri_component;

/// Pose `ApiKey=<jeton>` sur `url`, tout `api_key` / `ApiKey` déjà présent
/// (toute casse) retiré. Les autres paramètres gardent leur encodage
/// d'origine — une `TranscodingUrl` de Jellyfin se recopie telle quelle.
pub fn with_direct_api_key(url: &str, token: &str) -> String {
    with_key(url, "ApiKey", token)
}

/// La même chose vers le relais du serveur Tentacle : tous ses âges lisent `api_key`.
pub fn with_relay_api_key(url: &str, token: &str) -> String {
    with_key(url, "api_key", token)
}

fn with_key(url: &str, name: &str, token: &str) -> String {
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let mut params: Vec<&str> = query
        .split('&')
        .filter(|param| !param.is_empty() && !is_api_key(param))
        .collect();
    let api_key = format!("{name}={}", encode_uri_component(token));
    params.push(&api_key);
    format!("{path}?{}", params.join("&"))
}

/// `/^(api_key|apikey)=/i`.
fn is_api_key(param: &str) -> bool {
    let lower = param.to_ascii_lowercase();
    lower.starts_with("api_key=") || lower.starts_with("apikey=")
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;

    #[test]
    fn the_token_replaces_any_key_already_there() {
        assert_eq!(
            with_direct_api_key(
                "https://j.test/Videos/1/master.m3u8?api_key=vieux&MediaSourceId=1",
                "neuf"
            ),
            "https://j.test/Videos/1/master.m3u8?MediaSourceId=1&ApiKey=neuf"
        );
        assert_eq!(
            with_direct_api_key("https://j.test/x", "a b"),
            "https://j.test/x?ApiKey=a%20b"
        );
    }

    #[derive(Deserialize)]
    struct Input {
        url: String,
        token: String,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, String>("jellyfin/direct_api_key.cases.json");
        assert!(cases.len() >= 8, "le jeu de cas communs est trop mince");
        for case in cases {
            assert_eq!(
                with_direct_api_key(&case.input.url, &case.input.token),
                case.expected,
                "{}",
                case.name
            );
        }
    }
}
