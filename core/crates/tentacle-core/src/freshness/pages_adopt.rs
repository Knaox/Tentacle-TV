//! LA REPRISE DE L'ANCIENNE BASE — jusqu'à la 1.50, l'app mobile gardait ces pages elle-même (`tentacle_octave_cache.db`, une
//! ligne par clé de React Query). À la première ouverture, elle rend ses lignes telles quelles ; ici, chaque clé redevient la
//! question du moteur. Rien n'est redemandé, rien n'est perdu : une playlist gardée depuis des mois s'ouvre encore hors ligne.
//! Une clé que plus rien ne demande (une recherche de la bibliothèque) n'est pas reprise. PUR.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::pages::owner_name;

/// Une ligne d'avant (`StoredEntry`, api-client). La toute première forme n'avait pas de `key` : c'était `id`.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    id: String,
    #[serde(default)]
    key: Option<String>,
    owner: String,
    data: Value,
    saved_at: f64,
    used_at: f64,
}

pub struct OldPage {
    pub owner: String,
    pub intent: Value,
    pub data: Value,
    pub saved_at: i64,
    pub used_at: i64,
}

/// La question d'une clé d'avant, et si sa réponse était une suite de pages (`{ pages, pageParams }`).
fn intent_of(key: &[Value]) -> Option<(Value, bool)> {
    let text = |at: usize| key.get(at).and_then(Value::as_str);
    let rows = |call: &str| json!({ "domain": "octave", "type": "musicRows", "call": call });
    let with = |mut intent: Value, name: &str, value: Value| {
        intent[name] = value;
        intent
    };
    if text(0)? != "music" {
        return None;
    }
    Some(match text(1)? {
        call @ ("home" | "playlists" | "shelves") => (rows(call), false),
        call @ ("album" | "artist" | "playlist") => (with(rows(call), "id", json!(text(2)?)), false),
        "albums" => {
            let intent = with(rows("albums"), "sort", json!(text(2)?));
            (with(intent, "limit", key.get(3)?.clone()), true)
        }
        call @ ("artists" | "liked") => (with(rows(call), "limit", key.get(2)?.clone()), true),
        "status" => (json!({ "domain": "octave", "type": "music", "call": "status" }), false),
        "list-prefs" => (
            json!({ "domain": "octave", "type": "music", "call": "listPrefs", "key": text(2)? }),
            false,
        ),
        "pending" => (
            json!({ "domain": "octave", "type": "extensionRows", "call": "pending" }),
            false,
        ),
        "external" => {
            let call = text(2).filter(|call| matches!(*call, "album" | "artist" | "playlist"))?;
            // La clé nommait l'extension avec sa page (« ext:<extension>:<id> ») ; la question ne porte que l'identifiant.
            let (_, id) = text(3)?.strip_prefix("ext:")?.split_once(':')?;
            (
                json!({ "domain": "octave", "type": "extensionRows", "call": call, "id": id }),
                false,
            )
        }
        "external-search" => (
            json!({ "domain": "octave", "type": "extensionRows", "call": "search", "q": text(4)?,
                "limit": key.get(5)?, "kind": key.get(6) }),
            true,
        ),
        _ => return None,
    })
}

/// Une ligne d'avant, en autant de pages que le moteur en demande.
pub fn old_pages(row: &str) -> Vec<OldPage> {
    let Ok(stored) = serde_json::from_str::<Stored>(row) else {
        return Vec::new();
    };
    let key = stored.key.as_deref().unwrap_or(&stored.id);
    let key: Vec<Value> = serde_json::from_str(key).unwrap_or_default();
    let (Some((intent, paged)), Some((server, user))) = (intent_of(&key), stored.owner.rsplit_once('|')) else {
        return Vec::new();
    };
    let owner = owner_name(server, user);
    let page = |intent: Value, data: Value| OldPage {
        owner: owner.clone(),
        intent,
        data,
        saved_at: stored.saved_at as i64,
        used_at: stored.used_at as i64,
    };
    if !paged {
        return vec![page(intent, stored.data)];
    }
    let (Value::Array(pages), Value::Array(cursors)) = (&stored.data["pages"], &stored.data["pageParams"]) else {
        return Vec::new();
    };
    let of = |(data, cursor): (&Value, &Value)| {
        let mut intent = intent.clone();
        intent["cursor"] = cursor.clone();
        page(intent, data.clone())
    };
    pages.iter().zip(cursors).map(of).collect()
}
