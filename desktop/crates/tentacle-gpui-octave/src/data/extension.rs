//! Ce que les pages d'Octave lisent de l'EXTENSION DE MUSIQUE de la séance (`octave.extension`) : ses ambiances,
//! et la playlist d'une ambiance. L'écran ne sait RIEN de l'extension — ni qui elle est, ni d'où elle tient sa
//! musique : le moteur lit ce qu'elle DÉCLARE (son contrat `music`) et valide ce qu'elle rend. Sans extension
//! (ou en direct), chaque appel rend « rien » : aucune rangée, aucun bouton, aucune erreur.

use gpui::Rgba;
use serde_json::{Value, json};
use tentacle_client::Client;
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::theme;

use super::door;
use super::models::Track;

/// Un appel à l'extension de musique → la donnée de sa réponse.
pub async fn call(client: &Client, mut call: Value) -> Result<Value, String> {
    call["type"] = json!("extension");
    door::ask(client, call).await
}

/// `#rrggbb` → la couleur ; une valeur illisible : `None` (le moteur n'en rend pas).
fn color(text: &str) -> Option<Rgba> {
    let hex = text.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    u32::from_str_radix(hex, 16).ok().map(theme::hex)
}

/// Une ambiance (`ExternalMusicMood`), et la teinte assombrie de sa carte (dite par le moteur).
#[derive(Clone, Debug, PartialEq)]
pub struct Mood {
    /// Sa clé STABLE : elle traverse le réseau et les adresses.
    pub id: String,
    pub name: String,
    pub color: Rgba,
    /// La couleur assombrie, là où son nom se pose (`moodBackground`).
    pub shade: Rgba,
    pub artwork_url: Option<String>,
}

impl Mood {
    pub fn read(value: &Value) -> Option<Self> {
        let text = |name: &str| value.get(name).and_then(Value::as_str);
        let tint = color(text("color")?)?;
        Some(Self {
            id: text("id")?.to_owned(),
            name: text("name")?.to_owned(),
            color: tint,
            shade: text("shade").and_then(color).unwrap_or(tint),
            artwork_url: text("artworkUrl").map(str::to_owned),
        })
    }

    /// Le contexte de lecture d'une ambiance (`moodContextId`) : la houle de sa carte, sa vue.
    pub fn context(id: &str) -> String {
        format!("mood:{id}")
    }
}

/// Les ambiances, dans l'ordre de l'extension ; aucune sans extension qui les sert.
pub async fn moods(client: Client, lang: String) -> Result<Vec<Mood>, Refused> {
    let told = call(&client, json!({ "call": "moods", "lang": lang }))
        .await
        .map_err(Refused::new)?;
    Ok(told
        .as_array()
        .map(|list| list.iter().filter_map(Mood::read).collect())
        .unwrap_or_default())
}

/// La playlist d'une ambiance (`ExternalMusicMoodMix`) : ses titres, ceux de la bibliothèque en tête.
#[derive(Clone, Debug, PartialEq)]
pub struct MoodMix {
    pub mood: Mood,
    pub tracks: Vec<Track>,
}

/// `None` : l'extension n'en sert pas, ou l'ambiance n'existe pas.
pub async fn mood(client: Client, id: String, lang: String) -> Result<Option<MoodMix>, Refused> {
    let told = call(&client, json!({ "call": "mood", "id": id, "lang": lang }))
        .await
        .map_err(Refused::new)?;
    let Some(mood) = Mood::read(&told["mood"]) else {
        return Ok(None);
    };
    Ok(Some(MoodMix {
        mood,
        tracks: Track::list(told.get("tracks")),
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn une_ambiance_se_lit_avec_sa_teinte_assombrie() {
        let mood = Mood::read(
            &json!({ "id": "chill", "name": "Détente", "color": "#3b7a8c", "shade": "#234954",
            "artworkUrl": null, "keywords": ["détente"] }),
        )
        .expect("une ambiance");
        assert_eq!((mood.id.as_str(), mood.name.as_str()), ("chill", "Détente"));
        assert_eq!(mood.color, theme::hex(0x3B7A8C));
        assert_eq!(mood.shade, theme::hex(0x234954));
        assert_eq!(Mood::context("chill"), "mood:chill");
        // Sans teinte assombrie (un moteur d'avant) : sa couleur ; sans couleur lisible : rien.
        let plain = Mood::read(&json!({ "id": "a", "name": "A", "color": "#000000" })).expect("une ambiance");
        assert_eq!(plain.shade, plain.color);
        assert!(Mood::read(&json!({ "id": "a", "name": "A", "color": "bleu" })).is_none());
    }
}
