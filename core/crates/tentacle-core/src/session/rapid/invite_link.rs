//! LE QR CODE D'UNE INVITATION (« le téléphone scanne l'ordinateur ») — contrat
//! `packages/shared/src/quickConnect/quickConnectInvite.ts` :
//!
//! `tentacle://quick-connect#v=1&i=<code>&p=<témoin>&s=<serveur>&u=<adresse>[&u=<adresse>]`
//!
//! - au schéma de l'APP : l'appareil photo du système l'ouvre dans Tentacle, et aucune page n'est demandée à
//!   personne ; tout est après le `#` ;
//! - `i` et non `c` : une app d'avant n'y voit pas le code d'un appareil à valider, elle dit que ce QR code
//!   n'est pas pour elle ;
//! - les ADRESSES du serveur, la publique d'abord : le téléphone garde celle qu'il emploie, et une adresse de
//!   la maison ne vaut plus rien dehors ;
//! - le TÉMOIN ne donne aucun accès. Il sert à PROUVER que la clé reçue par le serveur est celle du téléphone
//!   qui a visé l'écran (`proof`) ; la session n'est remise qu'après la confirmation, à qui tient le secret.
//!
//! ⚠️ Les noms de ce fichier traversent la porte ou le QR code : ils ne se renomment pas.

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use ts_rs::TS;

use super::codes::{APP_LINK_BASE, RapidVia, base64url, decode_uri_component, parse_code, parse_link, server_origin};
use super::deliver::origin_of;
use crate::net::normalize_base_url;
use crate::text::encode_uri_component;

/// L'étiquette de ce que signe la preuve (`quickConnectJoinProofMessage`).
const PROOF_LABEL: &str = "tentacle-quick-connect-join-v1";
/// Deux adresses suffisent (la publique, celle de la maison) ; au-delà, le QR code grossit pour rien.
const MAX_ADDRESSES: usize = 2;

/// Ce que dit le QR code d'une invitation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InviteLink {
    pub code: String,
    pub pass: String,
    pub server_id: String,
    /// Celles du serveur, dans l'ordre où les essayer.
    pub addresses: Vec<String>,
}

pub(super) fn build(link: &InviteLink) -> String {
    let mut text = format!("{APP_LINK_BASE}#v=1&i={}", encode_uri_component(&link.code));
    let fields = [("p", &link.pass), ("s", &link.server_id)];
    let addresses = link.addresses.iter().map(|address| ("u", address));
    for (name, value) in fields.into_iter().chain(addresses) {
        text.push_str(&format!("&{name}={}", encode_uri_component(value)));
    }
    text
}

/// Lit le QR code d'une invitation ; rien s'il n'en est pas un.
pub(super) fn parse(text: &str) -> Option<InviteLink> {
    let (base, fragment) = text.trim().split_once('#')?;
    if base.strip_suffix('/').unwrap_or(base) != APP_LINK_BASE {
        return None;
    }
    let (mut version, mut code, mut pass, mut server_id) = (None, None, None, None);
    let mut addresses = Vec::new();
    for pair in fragment.split('&') {
        let Some((name, value)) = pair.split_once('=') else {
            continue;
        };
        let value = decode_uri_component(value)?;
        match name {
            "v" => version = Some(value),
            "i" => code = Some(value),
            "p" => pass = Some(value),
            "s" => server_id = Some(value),
            // `https://chez-vous.fr@ailleurs.test` se lit « chez vous » et mène ailleurs : jamais dans une adresse.
            "u" if server_origin(&value) && !value.contains('@') && addresses.len() < MAX_ADDRESSES => {
                addresses.push(value);
            }
            _ => {}
        }
    }
    let code = code.and_then(|code| server_code(&code))?;
    (version.as_deref() == Some("1") && !addresses.is_empty()).then_some(())?;
    Some(InviteLink {
        code,
        pass: pass.filter(|pass| !pass.is_empty())?,
        server_id: server_id.filter(|id| !id.is_empty())?,
        addresses,
    })
}

/// Six chiffres, espaces et tirets pardonnés : une invitation ne passe jamais par le relais.
pub(super) fn server_code(typed: &str) -> Option<String> {
    parse_code(typed).and_then(|(via, code)| (via == RapidVia::Server).then_some(code))
}

/// `base64url(HMAC-SHA256(témoin, étiquette ⏎ code ⏎ empreinte ⏎ clé))` — ce que le serveur refait.
pub(super) fn proof(pass: &str, code: &str, verifier: &str, key: Option<&str>) -> Option<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(pass.as_bytes()).ok()?;
    mac.update(
        [PROOF_LABEL, code, verifier, key.unwrap_or_default()]
            .join("\n")
            .as_bytes(),
    );
    Some(base64url(mac.finalize().into_bytes().as_slice()))
}

/// Un hôte que seule la machine elle-même connaît : un téléphone n'y trouverait que lui-même.
fn only_here(address: &str) -> bool {
    let Some(origin) = origin_of(address) else {
        return true;
    };
    let authority = origin.split_once("://").map_or("", |(_, rest)| rest);
    let host = if authority.starts_with('[') {
        authority.split(']').next().unwrap_or_default().trim_start_matches('[')
    } else {
        authority.split(':').next().unwrap_or_default()
    };
    matches!(host, "localhost" | "::1" | "0.0.0.0" | "::") || host.starts_with("127.") || host.ends_with(".localhost")
}

/// Les adresses que porte le QR code : ce que le serveur dit de lui, puis celle qu'emploie cet ordinateur ;
/// celles en HTTPS d'abord (joignables de partout), jamais une adresse que seule cette machine connaît.
pub(super) fn phone_addresses(told: &[String], own: &str) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for address in told.iter().map(String::as_str).chain([own]) {
        let address = normalize_base_url(address.trim());
        let known = kept.iter().any(|kept| origin_of(kept) == origin_of(address));
        if server_origin(address) && !only_here(address) && !known {
            kept.push(address.to_owned());
        }
    }
    kept.sort_by_key(|address| !address.starts_with("https://"));
    kept.truncate(MAX_ADDRESSES);
    kept
}

/// Ce qu'est un QR code visé : l'app n'a qu'un seul viseur, c'est ici que se dit quoi en faire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "outcome", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RapidScan {
    /// Un appareil connecté invite celui-ci : `rapid/join`, avec ce même texte. `server_urls` : où cela connecterait.
    /// Un lien venu d'AILLEURS que du viseur (le système, une page web) ne se rejoint qu'après les avoir montrées :
    /// n'importe qui peut fabriquer un lien vers son propre serveur.
    Invite { server_urls: Vec<String> },
    /// Un appareil attend d'être validé : `rapid/lookup`, avec ce même texte, depuis une session.
    Request { server_url: Option<String> },
    /// Autre chose.
    Unknown,
}

/// `rapid/scan`.
pub(super) fn scan(text: &str) -> RapidScan {
    if let Some(link) = parse(text) {
        return RapidScan::Invite {
            server_urls: link.addresses,
        };
    }
    match parse_link(text.trim()) {
        Some(link) => RapidScan::Request {
            server_url: link.server_url,
        },
        None => RapidScan::Unknown,
    }
}
