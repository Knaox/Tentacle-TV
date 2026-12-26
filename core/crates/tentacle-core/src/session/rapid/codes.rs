//! Les CODES de la connexion rapide — portage du contrat
//! (`packages/shared/src/quickConnect/quickConnectContract.ts`), tenu égal par
//! les cas communs `core/parity/session/rapid_codes.cases.json`.
//!
//! - le code du SERVEUR : six chiffres ; celui du RELAIS : huit signes dont une
//!   clé de contrôle (somme pondérée modulo 31) — une faute de frappe est
//!   refusée ICI, avant toute requête ;
//! - l'EMPREINTE du secret (`verifier`) : base64url de son SHA-256, ce que le
//!   serveur recalcule au retrait ;
//! - le lien du QR code : l'adresse du SERVEUR de l'utilisateur, puis `/c`, et tout
//!   après le `#`, rien de secret (I-14 : jamais le site `tentacletv.app`, qui ne
//!   sait pas quel serveur reprendre) ; sans serveur connu (code du relais), le
//!   schéma de l'app.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::text::{encode_uri_component, is_js_whitespace};

const SERVER_CODE_LENGTH: usize = 6;
const RELAY_CODE_LENGTH: usize = 8;
/// 31 signes, sans 0, O, 1, I, L.
const RELAY_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";
/// Le chemin du lien du QR code sur le serveur (`<serveur>/c#…`).
pub const LINK_PATH: &str = "/c";
/// L'ancienne forme (le site) : encore LUE, plus jamais écrite.
const LEGACY_LINK_BASE: &str = "https://tentacletv.app/c";
/// La variante au schéma de l'app : le lien d'un code du relais (aucun serveur connu).
pub const APP_LINK_BASE: &str = "tentacle://quick-connect";
const BASE64URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Par où passe un code : le serveur lui-même, ou le relais.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RapidVia {
    Server,
    Relay,
}

/// La clé de contrôle des sept premiers signes d'un code de relais.
pub fn relay_check_char(body: &str) -> Option<char> {
    if body.chars().count() != RELAY_CODE_LENGTH - 1 {
        return None;
    }
    let mut sum = 0;
    for (index, sign) in body.chars().enumerate() {
        sum += (index + 2) * RELAY_ALPHABET.find(sign)?;
    }
    RELAY_ALPHABET.chars().nth(sum % RELAY_ALPHABET.len())
}

/// Ce que l'utilisateur a tapé (espaces, tirets et casse pardonnés) : un code du
/// serveur, un code du relais dont la clé de contrôle tient, ou rien.
pub fn parse_code(input: &str) -> Option<(RapidVia, String)> {
    let tidy: String = input
        .chars()
        .filter(|c| !is_js_whitespace(*c) && *c != '-')
        .flat_map(char::to_uppercase)
        .collect();
    if !tidy.is_empty() && tidy.chars().all(|c| c.is_ascii_digit()) {
        return (tidy.len() == SERVER_CODE_LENGTH).then_some((RapidVia::Server, tidy));
    }
    // Hors de l'alphabet (ASCII), aucune clé de contrôle : compter les signes suffit.
    if tidy.chars().count() != RELAY_CODE_LENGTH {
        return None;
    }
    let last = tidy.chars().last()?;
    let body: String = tidy.chars().take(RELAY_CODE_LENGTH - 1).collect();
    (relay_check_char(&body)? == last).then_some((RapidVia::Relay, tidy))
}

/// `Buffer.toString("base64url")` : sans remplissage.
pub fn base64url(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let block = u32::from(chunk[0]) << 16
            | u32::from(*chunk.get(1).unwrap_or(&0)) << 8
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for index in 0..=chunk.len() {
            text.push(char::from(BASE64URL[(block >> (18 - 6 * index) & 63) as usize]));
        }
    }
    text
}

/// L'inverse ; `None` devant un signe hors de l'alphabet ou une longueur impossible.
pub fn base64url_decode(text: &str) -> Option<Vec<u8>> {
    if text.len() % 4 == 1 {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    for chunk in text.as_bytes().chunks(4) {
        let mut block = 0_u32;
        for sign in chunk {
            block = block << 6 | u32::try_from(BASE64URL.iter().position(|known| known == sign)?).ok()?;
        }
        block <<= 6 * (4 - chunk.len());
        for index in 0..chunk.len() - 1 {
            bytes.push((block >> (16 - 8 * index) & 255) as u8);
        }
    }
    Some(bytes)
}

/// L'empreinte d'un secret, telle que l'appareil la donne à la demande (PKCE, S256).
pub fn verifier_of(secret: &str) -> String {
    base64url(Sha256::digest(secret.as_bytes()).as_slice())
}

/// Ce qu'un QR code de connexion rapide dit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidLink {
    pub code: String,
    pub key: Option<String>,
    pub server_id: Option<String>,
    /// L'adresse du serveur qui a donné le code (`http(s)://…`, sans `/c`) ; rien
    /// pour un lien au schéma de l'app ou l'ancien lien du site.
    pub server_url: Option<String>,
}

/// Le lien du QR : `<serveur>/c#v=1&c=…[&k=…][&s=…]`, ou `tentacle://quick-connect#…`
/// sans serveur (`server_url` : `None`, ou une adresse qui n'est pas `http(s)://`).
pub fn build_link(server_url: Option<&str>, code: &str, key: Option<&str>, server_id: Option<&str>) -> String {
    let base = server_url
        .map(|url| url.trim().trim_end_matches('/'))
        .filter(|url| server_origin(url))
        .map_or_else(|| APP_LINK_BASE.to_owned(), |url| format!("{url}{LINK_PATH}"));
    let mut link = format!("{base}#v=1&c={}", encode_uri_component(code));
    for (name, value) in [("k", key), ("s", server_id)] {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            link.push_str(&format!("&{name}={}", encode_uri_component(value)));
        }
    }
    link
}

/// `decodeURIComponent` : `None` devant un `%` mal formé ou des octets qui ne sont pas de l'UTF-8.
pub(super) fn decode_uri_component(value: &str) -> Option<String> {
    let raw = value.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut index = 0;
    while index < raw.len() {
        if raw[index] == b'%' {
            let hex = std::str::from_utf8(raw.get(index + 1..index + 3)?).ok()?;
            bytes.push(
                u8::from_str_radix(hex, 16)
                    .ok()
                    .filter(|_| hex.bytes().all(|b| b.is_ascii_hexdigit()))?,
            );
            index += 3;
        } else {
            bytes.push(raw[index]);
            index += 1;
        }
    }
    String::from_utf8(bytes).ok()
}

/// Une adresse de serveur qu'un lien peut porter : `http(s)://` suivi d'un hôte, sans
/// requête, fragment ni espace (le fragment du lien, lui, vient après).
pub(super) fn server_origin(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or("");
    let host = rest.split('/').next().unwrap_or("");
    !host.is_empty() && !url.contains(['?', '#']) && !url.chars().any(is_js_whitespace)
}

/// Lit un lien de QR (celui d'un serveur, de l'app, ou l'ancien du site) ; rien s'il n'en est pas un.
pub fn parse_link(url: &str) -> Option<RapidLink> {
    let (base, fragment) = url.split_once('#')?;
    let base = base.strip_suffix('/').unwrap_or(base);
    let server_url = if base == APP_LINK_BASE || base == LEGACY_LINK_BASE {
        None
    } else {
        let server = base.strip_suffix(LINK_PATH).filter(|server| server_origin(server))?;
        Some(server.to_owned())
    };
    let (mut version, mut code, mut key, mut server_id) = (None, None, None, None);
    for pair in fragment.split('&') {
        let Some((name, value)) = pair.split_once('=').filter(|(name, _)| !name.is_empty()) else {
            continue;
        };
        let value = decode_uri_component(value)?;
        match name {
            "v" => version = Some(value),
            "c" => code = Some(value),
            "k" => key = Some(value),
            "s" => server_id = Some(value),
            _ => {}
        }
    }
    let code = code.filter(|code| !code.is_empty())?;
    if version.as_deref() != Some("1") {
        return None;
    }
    parse_code(&code)?;
    Some(RapidLink {
        code,
        key: key.filter(|key| !key.is_empty()),
        server_id: server_id.filter(|id| !id.is_empty()),
        server_url,
    })
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Built {
        #[serde(default)]
        server_url: Option<String>,
        code: String,
        key: Option<String>,
        server_id: Option<String>,
    }

    #[test]
    fn matches_the_typescript_contract_on_the_shared_cases() {
        let cases = parity::load::<Value, Value>("session/rapid_codes.cases.json");
        assert!(cases.len() >= 40, "le jeu de cas communs est trop mince");
        for case in cases {
            let got = if let Some(typed) = case.input.get("typed").and_then(Value::as_str) {
                json!({ "code": parse_code(typed).map(|(via, code)| json!({ "via": via, "code": code })) })
            } else if let Some(link) = case.input.get("link").and_then(Value::as_str) {
                json!({ "link": parse_link(link) })
            } else if let Some(secret) = case.input.get("secret").and_then(Value::as_str) {
                json!({ "verifier": verifier_of(secret) })
            } else {
                let build: Built = serde_json::from_value(case.input["build"].clone()).expect("un lien à bâtir");
                json!({ "built": build_link(
                    build.server_url.as_deref(),
                    &build.code,
                    build.key.as_deref(),
                    build.server_id.as_deref(),
                ) })
            };
            parity::assert_same_json(&got, &case.expected, &case.name);
        }
    }

    #[test]
    fn base64url_round_trips_every_length() {
        for length in 0..40_usize {
            let bytes: Vec<u8> = (0..length).map(|index| (index * 37 + 11) as u8).collect();
            assert_eq!(base64url_decode(&base64url(&bytes)).as_deref(), Some(bytes.as_slice()));
        }
        assert_eq!(base64url(b"\xfb\xff"), "-_8");
        assert_eq!(base64url_decode("a"), None);
        assert_eq!(base64url_decode("ab=d"), None);
    }
}
