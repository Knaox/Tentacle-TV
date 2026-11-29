//! « Reproposer le code PIN et la photo » (serveur 1.30.0,
//! `family.promptsReset`) — ce qu'un APPAREIL en fait. Pendant de
//! `familyPromptsReset.ts`. Le serveur garde la date de la demande ; l'appareil
//! retient celle qu'il a honorée, par profil.
//!
//! ⚠️ Clé traversée par une chaîne : jamais renommée.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::iso_date::js_date_parse;
use crate::accounts::js_object::{js_object_entries, js_object_text};

pub const PROMPTS_RESET_SEEN_KEY: &str = "tentacle_prompts_reset_seen";
/// Les profils retenus sur cet appareil : on n'en garde qu'une poignée.
const KEEP: usize = 20;

fn time_of(value: Option<&str>) -> Option<i64> {
    value.filter(|text| !text.is_empty()).and_then(js_date_parse)
}

/// La demande du serveur est-elle plus récente que ce que l'appareil a honoré ?
pub fn prompts_reset_due(reset_at: Option<&str>, seen_at: Option<&str>) -> bool {
    time_of(reset_at).is_some_and(|reset| time_of(seen_at).is_none_or(|seen| reset > seen))
}

/// Ce que l'appareil a honoré, par profil ; illisible : rien.
pub fn parse_prompts_reset_seen(raw: Option<&str>) -> Vec<(String, String)> {
    js_object_entries(Some(raw.unwrap_or("{}")))
        .unwrap_or_default()
        .into_iter()
        .filter(|(user_id, _)| !user_id.is_empty())
        .filter_map(|(user_id, at)| Some((user_id, at.as_str()?.to_owned())))
        .collect()
}

/// La mémoire après avoir honoré la demande de `user_id` : lui en tête, les
/// autres ensuite, vingt au plus.
pub fn with_prompts_reset_seen(seen: &[(String, String)], user_id: &str, reset_at: &str) -> Vec<(String, String)> {
    std::iter::once((user_id.to_owned(), reset_at.to_owned()))
        .chain(seen.iter().filter(|(id, _)| id != user_id).take(KEEP - 1).cloned())
        .collect()
}

fn seen_at<'a>(seen: &'a [(String, String)], user_id: &str) -> Option<&'a str> {
    seen.iter().find(|(id, _)| id == user_id).map(|(_, at)| at.as_str())
}

/// Ce que donne une demande honorée : à faire (`due`), et le texte à garder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PromptsResetHonored {
    /// Vrai : le premier passage de ce profil est à oublier sur cet appareil.
    pub due: bool,
    /// Le texte à garder sous `tentacle_prompts_reset_seen` ; rien : rien à écrire.
    pub stored: Option<String>,
}

/// Honore la demande du serveur pour ce profil, une fois : l'appelant oublie
/// le « Plus tard » du premier passage, et garde le texte rendu.
pub fn honor_prompts_reset(stored: Option<&str>, user_id: Option<&str>, reset_at: Option<&str>) -> PromptsResetHonored {
    let nothing = PromptsResetHonored {
        due: false,
        stored: None,
    };
    let (Some(user_id), Some(reset_at)) = (user_id.filter(|id| !id.is_empty()), reset_at) else {
        return nothing;
    };
    let seen = parse_prompts_reset_seen(stored);
    if !prompts_reset_due(Some(reset_at), seen_at(&seen, user_id)) {
        return nothing;
    }
    let next = with_prompts_reset_seen(&seen, user_id, reset_at);
    let text = js_object_text(
        next.into_iter()
            .map(|(id, at)| (id, Value::String(at).to_string()))
            .collect(),
    );
    PromptsResetHonored {
        due: true,
        stored: Some(text),
    }
}

/// Une demande reste-t-elle à honorer pour ce profil (sans rien écrire) ?
pub fn prompts_reset_pending(stored: Option<&str>, user_id: Option<&str>, reset_at: Option<&str>) -> bool {
    let (Some(user_id), Some(reset_at)) = (user_id.filter(|id| !id.is_empty()), reset_at) else {
        return false;
    };
    prompts_reset_due(Some(reset_at), seen_at(&parse_prompts_reset_seen(stored), user_id))
}
