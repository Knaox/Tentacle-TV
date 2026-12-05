//! ENRICHIR une playlist (M-18, vague 4M ; contrat de l'axe 7 § 2) : l'état, par playlist et par compte, tenu par
//! le serveur et montré TEL QUEL ; ses gestes (la bascule, « Autres suggestions », « Ajouter à la playlist »,
//! « Ne plus proposer ») ; et la liste AFFICHÉE, où chaque suggestion prend sa place stable (`place`, règle du
//! moteur). Une suggestion n'est jamais dans la playlist de Jellyfin : une ligne `suggestion:<id>`, ni réordonnée,
//! ni retirée de Jellyfin, gardée hors ligne avec la playlist seulement si le serveur dit `keepOffline` (règle du
//! moteur, `kept_with_suggestions`) ; son titre porte `SUGGESTION_FIELD` pour entrer dans la file
//! marqué « suggéré ».

use gpui::App;
use serde_json::json;
use tentacle_client::{Client, EnrichState, MusicCall, Placed, SUGGESTION_FIELD, place};
use tentacle_gpui_kit::session;

use super::models::Track;
use super::music::{Outcome, music};
use super::playlist_models::PlaylistEntry;

/// Le préfixe des lignes suggérées dans la liste d'une playlist.
const ROW: &str = "suggestion:";
/// Le champ (côté vue) qui dit de quelle playlist vient une suggestion.
const PLAYLIST_FIELD: &str = "enrichPlaylistId";

/// Le serveur sait enrichir une playlist (fonction `octave.enrich` ← `music.enrich`) ; la bascule demande EN PLUS
/// que l'état le dise (`offered`).
pub fn offered(cx: &App) -> bool {
    session::features(cx).is_some_and(|view| {
        view.settled
            && view
                .features
                .iter()
                .any(|feature| feature.key == "octave.enrich" && feature.available)
    })
}

/// Un geste (ou la lecture) : `op` « get », « set » (`enabled`), « refresh », « remove », « block » (`suggestion`).
pub async fn call(
    client: &Client,
    playlist: &str,
    op: &str,
    enabled: Option<bool>,
    suggestion: Option<&str>,
) -> Outcome<EnrichState> {
    let call = MusicCall::Enrich {
        id: playlist.to_owned(),
        op: op.to_owned(),
        enabled,
        suggestion_id: suggestion.map(str::to_owned),
    };
    music(client, call).await.map(|value| EnrichState::read(&value))
}

/// La réponse de l'extension à un ajout (`playlistAdd`) vaut-elle ACCEPTATION ? `ok`, en place ou en attente de
/// son arrivée dans la bibliothèque ; un refus, une réponse vide ou illisible, non.
pub fn accepted_by(told: &serde_json::Value) -> bool {
    told["ok"] == true
}

/// Une ligne suggérée de la liste ?
pub fn is_row(entry_id: &str) -> bool {
    entry_id.starts_with(ROW)
}

/// Le titre est-il une suggestion (d'Enrichir, ou de la lecture continue dans la file) ?
pub fn is_suggestion(track: &Track) -> bool {
    track.raw.get(SUGGESTION_FIELD).is_some() || track.raw.get("suggested").and_then(|v| v.as_bool()) == Some(true)
}

/// La playlist et l'identifiant d'une suggestion d'Enrichir.
pub fn ids(track: &Track) -> Option<(String, String)> {
    let suggestion = track.raw.get(SUGGESTION_FIELD)?.as_str()?.to_owned();
    let playlist = track.raw.get(PLAYLIST_FIELD)?.as_str()?.to_owned();
    Some((playlist, suggestion))
}

/// Les entrées AFFICHÉES de la playlist : celles données (dans l'ordre montré), les suggestions à leur place.
pub fn interleave(playlist: &str, entries: Vec<PlaylistEntry>, state: &EnrichState) -> Vec<PlaylistEntry> {
    let shown = state.shown();
    if shown.is_empty() {
        return entries;
    }
    let keys: Vec<&str> = entries.iter().map(|entry| entry.track.key.as_str()).collect();
    let anchors: Vec<Option<&str>> = shown.iter().map(|suggestion| suggestion.after.as_deref()).collect();
    let order = place(&keys, &anchors);
    order
        .into_iter()
        .filter_map(|placed| match placed {
            Placed::Entry(at) => entries.get(at).cloned(),
            Placed::Suggestion(at) => {
                let suggestion = shown.get(at)?;
                let mut raw = serde_json::to_value(&suggestion.track).ok()?;
                raw[SUGGESTION_FIELD] = json!(suggestion.id);
                raw[PLAYLIST_FIELD] = json!(playlist);
                Some(PlaylistEntry {
                    entry_id: format!("{ROW}{}", suggestion.id),
                    track: Track::from_value(&raw)?,
                    stats: serde_json::Value::Null,
                    raw,
                })
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::accepted_by;

    #[test]
    fn seul_un_ajout_accepte_laisse_partir_la_suggestion() {
        assert!(accepted_by(&json!({ "ok": true, "state": "added" })));
        assert!(
            accepted_by(&json!({ "ok": true, "state": "pending" })),
            "en attente de la bibliothèque : accepté"
        );
        assert!(!accepted_by(&json!({ "ok": false, "error": "refused" })));
        assert!(
            !accepted_by(&json!({})),
            "une réponse vide (échec du canal) n'est pas une acceptation"
        );
        assert!(!accepted_by(&json!({ "ok": "true" })));
    }
}
