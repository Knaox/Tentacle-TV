//! L'ENVELOPPE signée du flux :
//! `{ "format": 1, "keyId": "…", "manifest": "<texte JSON>", "signature": "<base64>" }`.
//! La signature ed25519 porte sur les OCTETS UTF-8 du champ `manifest`, tels quels. Le
//! texte du manifeste, une fois vérifié, est lu par le MOTEUR (`app_update::manifest`).

use serde_json::Value;

use crate::crypto::{PublicKey, base64_decode, public_key_from_base64, verify_ed25519};

/// Pourquoi une enveloppe est refusée. Liste FERMÉE : jamais un texte venu du réseau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopeError {
    Unreadable,
    UnknownFormat,
    Incomplete,
    BadSignature,
    UnknownKey,
}

impl EnvelopeError {
    pub fn code(self) -> &'static str {
        match self {
            Self::Unreadable => "envelope_unreadable",
            Self::UnknownFormat => "envelope_format",
            Self::Incomplete => "envelope_incomplete",
            Self::BadSignature => "bad_signature",
            Self::UnknownKey => "unknown_key",
        }
    }
}

#[derive(Clone)]
pub struct TrustedKey {
    pub id: String,
    pub key: PublicKey,
}

/// Les clés `id:base64` séparées par des virgules ; une clé illisible est ignorée.
pub fn parse_keys(text: &str) -> Vec<TrustedKey> {
    text.split(',')
        .filter_map(|entry| {
            let (id, key) = entry.trim().split_once(':')?;
            Some(TrustedKey {
                id: id.to_owned(),
                key: public_key_from_base64(key)?,
            })
        })
        .collect()
}

/// Vérifie l'enveloppe et rend le texte du manifeste.
pub fn open_envelope(envelope: &str, keys: &[TrustedKey]) -> Result<String, EnvelopeError> {
    let value: Value = serde_json::from_str(envelope).map_err(|_| EnvelopeError::Unreadable)?;
    let object = value.as_object().ok_or(EnvelopeError::Unreadable)?;
    if object.get("format").and_then(Value::as_i64) != Some(1) {
        return Err(EnvelopeError::UnknownFormat);
    }
    let text = |key: &str| object.get(key).and_then(Value::as_str).unwrap_or_default();
    let (key_id, manifest) = (text("keyId"), text("manifest"));
    let (false, Some(signature)) = (manifest.is_empty(), base64_decode(text("signature"))) else {
        return Err(EnvelopeError::Incomplete);
    };
    let trusted = keys.iter().find(|k| k.id == key_id).ok_or(EnvelopeError::UnknownKey)?;
    if verify_ed25519(&trusted.key, manifest.as_bytes(), &signature) {
        Ok(manifest.to_owned())
    } else {
        Err(EnvelopeError::BadSignature)
    }
}
