//! La rubrique « Suggestions pour la suite » de la page d'une playlist (S1205), telle que le moteur la dit
//! (`octave.pageSuggestions`) : ses titres dans l'ordre où ils se liront après la playlist, celui qui joue.
//! Rien n'est décidé ici — quand demander, quel lot montrer, les conditions : `core/…/octave/continuation/`.

use serde_json::{Value, json};
use tentacle_client::Client;

use super::door;
use super::models::Track;

/// Ce que la page montre sous son dernier titre ; sans titres : pas de rubrique.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rubric {
    pub tracks: Vec<Track>,
    /// La clé du titre de la rubrique que la lecture joue.
    pub current_key: Option<String>,
}

impl Rubric {
    pub fn read(told: &Value) -> Self {
        let tracks = told.get("tracks").and_then(Value::as_array);
        Self {
            tracks: tracks
                .map(|tracks| tracks.iter().filter_map(suggested).collect())
                .unwrap_or_default(),
            current_key: told.get("currentKey").and_then(Value::as_str).map(str::to_owned),
        }
    }
}

/// Un titre de la rubrique : marqué « suggéré » (sa pastille ; jamais gardé hors ligne), comme dans la file.
fn suggested(raw: &Value) -> Option<Track> {
    let mut track = Track::from_value(raw)?;
    track.raw["suggested"] = Value::Bool(true);
    Some(track)
}

/// La rubrique de la page de `playlist` ; `keys` : ses titres dans l'ordre affiché ; `near` : le bas de la page va
/// être vu (le moteur demande alors son lot, une fois). Un refus : pas de rubrique.
pub async fn page(client: &Client, playlist: &str, keys: &[String], near: bool) -> Rubric {
    let ask = json!({ "type": "pageSuggestions", "playlistId": playlist, "keys": keys, "near": near });
    door::ask(client, ask)
        .await
        .map(|told| Rubric::read(&told))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Rubric;

    #[test]
    fn la_rubrique_se_lit_dans_l_ordre_du_moteur_et_ses_titres_sont_marques() {
        let told = json!({ "tracks": [
            { "key": "jf:a", "title": "A", "artists": [], "availability": "library" },
            { "key": "ext:x:b", "title": "B", "artists": [], "availability": "remote" }
        ], "currentKey": "ext:x:b", "fromQueue": true, "loading": false });
        let rubric = Rubric::read(&told);
        let keys: Vec<&str> = rubric.tracks.iter().map(|track| track.key.as_str()).collect();
        assert_eq!(keys, ["jf:a", "ext:x:b"]);
        assert_eq!(rubric.current_key.as_deref(), Some("ext:x:b"));
        assert!(rubric.tracks.iter().all(crate::data::enrich::is_suggestion));
    }

    #[test]
    fn sans_titres_pas_de_rubrique() {
        let hidden = json!({ "tracks": [], "currentKey": null, "fromQueue": false, "loading": true });
        assert!(Rubric::read(&hidden).tracks.is_empty());
        assert_eq!(Rubric::read(&json!(null)), Rubric::default());
    }
}
