//! Les AMBIANCES d'une extension de musique (détente, concentration, soirée…) — `music/musicMoods.ts` (contrat),
//! `pluginMusic/musicMoods.ts` (api-client) : points `moods` et `mood` du contrat `music`. C'est l'EXTENSION qui
//! les compose ; le cœur les valide, les montre et les joue. Les deux routes vont ensemble : l'une sans l'autre,
//! aucune ambiance, nulle part, sans erreur.

use serde_json::{Value, json};

use super::manifest::MusicProvider;
use super::requests::call;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::js;
use crate::octave::mode::paths::encode_uri_component;
use crate::session::TentacleError;
use crate::text::js_trim;

/// `^[a-z0-9-]{1,40}$` : la clé stable d'une ambiance.
fn mood_id(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// `^#[0-9a-fA-F]{6}$`.
fn color(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text.bytes().skip(1).all(|byte| byte.is_ascii_hexdigit())
}

/// Une ambiance validée (`readMusicMood`) ; `None` si elle n'a pas la forme.
pub fn read_mood(raw: &Value) -> Option<Value> {
    let id = raw["id"].as_str().filter(|id| mood_id(id))?;
    let name = raw["name"]
        .as_str()
        .filter(|name| !js_trim(name).is_empty() && js::utf16_len(name) <= 60)?;
    let tint = raw["color"].as_str().filter(|text| color(text))?;
    let artwork = raw["artworkUrl"].as_str().filter(|url| js::utf16_len(url) <= 2_000);
    // Les mots qui la nomment dans la recherche : son nom d'abord, en minuscules, une fois chacun, trente au plus.
    let mut keywords: Vec<String> = Vec::new();
    let words = raw["keywords"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    for word in std::iter::once(name).chain(words) {
        let lowered = word.to_lowercase();
        if !word.is_empty() && js::utf16_len(word) <= 40 && !keywords.contains(&lowered) {
            keywords.push(lowered);
        }
    }
    keywords.truncate(30);
    Some(
        json!({ "id": id, "name": js_trim(name), "color": tint.to_ascii_lowercase(), "artworkUrl": artwork,
        "keywords": keywords }),
    )
}

/// La réponse de `moods`, validée (`readMusicMoods`) : au plus 40 ambiances, une clé une fois.
pub fn read_moods(raw: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for item in raw["moods"].as_array().into_iter().flatten() {
        if let Some(mood) = read_mood(item)
            && !out.iter().any(|known| known["id"] == mood["id"])
        {
            out.push(mood);
        }
        if out.len() >= 40 {
            break;
        }
    }
    out
}

/// La couleur assombrie (`shade` de `pages/moodModel.ts` : `amount` de 0 à 1 vers le noir) ; une couleur illisible
/// rend l'encre d'Octave.
pub fn shade(tint: &str, amount: f64) -> String {
    let value = tint
        .strip_prefix('#')
        .filter(|_| color(tint))
        .and_then(|hex| u32::from_str_radix(hex, 16).ok());
    let Some(value) = value else {
        return "#0e0b13".to_owned();
    };
    let channel = |shift: u32| js::js_round(f64::from((value >> shift) & 255) * (1.0 - amount)) as i64;
    format!("#{:02x}{:02x}{:02x}", channel(16), channel(8), channel(0))
}

/// Ce que la carte d'une ambiance montre en plus de ce que l'extension dit : sa couleur assombrie là où son nom se
/// pose (`moodBackground` : 40 % vers le noir, en haut à gauche) ; `inks`, celles de la carte du téléphone : du coin du nom
/// (`dark`) à l'autre (`light`), et le voile posé sur son image.
fn with_shade(mut mood: Value) -> Value {
    let color = mood["color"].as_str().unwrap_or_default().to_owned();
    mood["shade"] = json!(shade(&color, 0.4));
    mood["inks"] = json!({ "dark": shade(&color, 0.42), "light": shade(&color, 0.12), "veil": shade(&color, 0.6) });
    mood
}

/// L'extension sert-elle les ambiances ? Il faut les DEUX routes (`hasMoods`).
fn mood_routes(provider: &MusicProvider) -> Option<(String, String)> {
    Some((provider.route("moods")?, provider.route("mood")?))
}

/// Les ambiances, dans la langue de l'interface ; aucune sans les deux routes, ni en échec.
pub async fn moods(context: &CoreContext, provider: &MusicProvider, lang: &str) -> Value {
    let Some((path, _)) = mood_routes(provider) else {
        return json!([]);
    };
    let query: Vec<(&str, &str)> = (!lang.is_empty()).then_some(("lang", lang)).into_iter().collect();
    match call(context, HttpMethod::Get, &path, &query, None).await {
        Ok(raw) => Value::Array(read_moods(&raw).into_iter().map(with_shade).collect()),
        Err(_) => json!([]),
    }
}

/// La playlist d'une ambiance (`fetchMusicMood`) ; `null` : l'extension n'en sert pas, ou la réponse n'a pas la forme.
pub async fn mood(context: &CoreContext, provider: &MusicProvider, id: &str, lang: &str) -> Value {
    read_mix(context, provider, id, lang).await.unwrap_or(Value::Null)
}

/// La même, pour qui doit distinguer une panne (l'extension est momentanément indisponible) d'une absence.
pub async fn read_mix(
    context: &CoreContext,
    provider: &MusicProvider,
    id: &str,
    lang: &str,
) -> Result<Value, TentacleError> {
    let Some((_, base)) = mood_routes(provider) else {
        return Ok(Value::Null);
    };
    let path = format!("{base}/{}", encode_uri_component(id));
    let mut mix = call(context, HttpMethod::Get, &path, &[("lang", lang)], None).await?;
    let Some(read) = read_mood(&mix["mood"]) else {
        return Ok(Value::Null);
    };
    if !mix["tracks"].is_array() || !mix["key"].is_string() || !mix["title"].is_string() {
        return Ok(Value::Null);
    }
    mix["mood"] = with_shade(read);
    if !mix["playlists"].is_array() {
        mix["playlists"] = json!([]);
    }
    Ok(mix)
}

#[cfg(test)]
#[path = "moods_tests.rs"]
mod tests;
