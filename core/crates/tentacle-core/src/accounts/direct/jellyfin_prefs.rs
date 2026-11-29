//! Les PRÉFÉRENCES DU COMPTE en mode direct : rangées dans les préférences
//! d'affichage de Jellyfin (`DisplayPreferences`), au nom de l'UTILISATEUR,
//! par son jeton — elles suivent le compte sur tous ses appareils, comme
//! celles que le serveur Tentacle garde (`/api/preferences/*`).
//!
//! - Un rangement À NOUS : identifiant `tentacle`, client `tentacle` — rien
//!   d'un autre client de Jellyfin n'y vit, rien de nous ne vit chez eux.
//! - Chaque document (rappels masqués, accueil, reco…) est un TEXTE JSON sous
//!   `CustomPrefs["tentacle.<document>"]` : Jellyfin n'y garde que des textes.
//! - ⚠️ Écrire REMPLACE tout le jeu de `CustomPrefs` de ce rangement (Jellyfin
//!   efface puis repose) : on écrit toujours à partir de ce qu'on vient de
//!   LIRE, en ne changeant qu'un document. Deux appareils qui écrivent au même
//!   instant : le dernier l'emporte (aucun verrou chez Jellyfin).
//!
//! Règles pures : la réponse de Jellyfin entre, le corps à lui écrire sort.
//! L'appel lui-même : `accounts::prefs`.

use serde_json::{Map, Value};

/// Le chemin, l'identifiant et le client du rangement, chez Jellyfin.
pub const ACCOUNT_PREFS_PATH: &str = "/DisplayPreferences/tentacle";
pub const ACCOUNT_PREFS_ID: &str = "tentacle";
pub const ACCOUNT_PREFS_CLIENT: &str = "tentacle";
/// Le préfixe de nos clés dans `CustomPrefs`.
pub const ACCOUNT_PREFS_PREFIX: &str = "tentacle.";

/// Un nom de document utilisable : minuscules, chiffres, `.` et `-`.
pub fn is_pref_document_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b".-".contains(&byte))
}

fn custom_prefs(display_preferences: &Value) -> Option<&Map<String, Value>> {
    display_preferences.get("CustomPrefs").and_then(Value::as_object)
}

/// Un document du compte, lu dans la réponse de Jellyfin. Absent, vide,
/// illisible : rien — jamais une erreur (au pire le réglage reprend son défaut).
pub fn read_account_pref(display_preferences: &Value, name: &str) -> Option<Value> {
    let text = custom_prefs(display_preferences)?
        .get(&format!("{ACCOUNT_PREFS_PREFIX}{name}"))?
        .as_str()?;
    serde_json::from_str(text).ok()
}

/// Le corps à écrire pour changer UN document (`value` absent : le retirer), à
/// partir de la réponse que Jellyfin vient de donner : tout ce qu'elle porte
/// est renvoyé tel quel, seul ce document change.
pub fn account_pref_write_body(display_preferences: &Value, name: &str, value: Option<&Value>) -> Value {
    let mut body = display_preferences.as_object().cloned().unwrap_or_default();
    let mut custom = custom_prefs(display_preferences).cloned().unwrap_or_default();
    let key = format!("{ACCOUNT_PREFS_PREFIX}{name}");
    match value {
        Some(value) => custom.insert(key, Value::String(value.to_string())),
        None => custom.remove(&key),
    };
    body.insert("Id".to_owned(), Value::String(ACCOUNT_PREFS_ID.to_owned()));
    body.insert("Client".to_owned(), Value::String(ACCOUNT_PREFS_CLIENT.to_owned()));
    body.insert("CustomPrefs".to_owned(), Value::Object(custom));
    Value::Object(body)
}
