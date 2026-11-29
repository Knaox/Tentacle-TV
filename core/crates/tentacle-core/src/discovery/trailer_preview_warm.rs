//! La PRÉPARATION des aperçus (`POST /api/trailers/preview/warm`, capacité
//! `trailers.previewWarm`) — portage de `fetchTrailerPreviewWarm` (api-client) et du contrat de
//! `trailerPreviewWarm.ts` (shared) : le client dit les titres que ses cartes MONTRENT (40 au
//! plus), le serveur prépare leur aperçu en fond (catalogue, premiers segments d'une vidéo qu'il
//! tient déjà — jamais une extraction YouTube) et rend tout de suite ceux qui sont prêts, sous la
//! forme de la réponse du survol : la carte qui les garde n'a plus rien à demander au survol.
//!
//! Sans la capacité (serveur d'avant, connexion directe) : rien n'est demandé.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::features::TRAILER_PREVIEW_WARM;
use super::trailer_preview::{TrailerPreviewOutcome, found, preview_item_id_of, preview_lang_of, read_preview};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::Provider;

/// `TRAILER_PREVIEW_WARM_ROUTE`.
pub const TRAILER_PREVIEW_WARM_ROUTE: &str = "/api/trailers/preview/warm";
/// `TRAILER_PREVIEW_WARM_MAX_SUBJECTS` : un écran de cartes.
pub const TRAILER_PREVIEW_WARM_MAX_SUBJECTS: usize = 40;

/// Un aperçu déjà prêt : le titre, et ce que son survol en ferait.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewWarmReady")]
pub struct PreviewWarmReady {
    /// Le titre : son identifiant Jellyfin — ou, préparé par sa clé TMDB
    /// (`trailerPreviewWarmTitles`), cette clé (« movie:603 »).
    pub item_id: String,
    pub outcome: TrailerPreviewOutcome,
}

/// La réponse : `answered` faux = refus, panne ou fonction absente (la carte attend avant de
/// redemander) ; `ready` : les aperçus prêts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewWarm")]
pub struct PreviewWarm {
    pub answered: bool,
    pub ready: Vec<PreviewWarmReady>,
}

/// Les titres lisibles, sans doublon, 40 au plus (`parseTrailerPreviewWarmBody`).
pub fn warm_subjects(item_ids: &[String]) -> Vec<String> {
    let mut subjects: Vec<String> = Vec::new();
    for id in item_ids.iter().filter_map(|id| preview_item_id_of(id)) {
        if subjects.len() >= TRAILER_PREVIEW_WARM_MAX_SUBJECTS {
            break;
        }
        if !subjects.contains(&id) {
            subjects.push(id);
        }
    }
    subjects
}

/// Le corps de la demande : `dailymotion` comme l'aperçu au survol (`dm=1`).
pub fn warm_body(subjects: &[String], lang: Option<&str>) -> Value {
    let mut body = json!({
        "subjects": subjects.iter().map(|id| json!({ "itemId": id })).collect::<Vec<_>>(),
        "dailymotion": true,
    });
    if let Some(lang) = lang.and_then(preview_lang_of) {
        body["lang"] = Value::from(lang);
    }
    body
}

/// Prépare les aperçus de ces titres ; rend ceux qui sont déjà prêts.
pub async fn trailer_preview_warm(
    context: &CoreContext,
    item_ids: &[String],
    lang: Option<&str>,
) -> Result<PreviewWarm, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    let refused = PreviewWarm {
        answered: false,
        ready: Vec::new(),
    };
    let subjects = warm_subjects(item_ids);
    if subjects.is_empty() {
        return Ok(PreviewWarm {
            answered: true,
            ready: Vec::new(),
        });
    }
    if context.capabilities.provider_of(&TRAILER_PREVIEW_WARM, context) != Some(Provider::Tentacle) {
        return Ok(refused);
    }
    let server = context.tentacle()?;
    let Ok(response) = server
        .post::<Value>(TRAILER_PREVIEW_WARM_ROUTE, &warm_body(&subjects, lang))
        .await
    else {
        return Ok(refused);
    };
    let Some(entries) = response.get("ready").and_then(Value::as_array) else {
        return Ok(refused);
    };
    let access = server.access();
    let ready = entries
        .iter()
        .filter_map(|entry| {
            let item_id = entry
                .pointer("/subject/itemId")
                .and_then(Value::as_str)
                .and_then(preview_item_id_of)?;
            let read = read_preview(entry.get("preview")?, &access.server_url)?;
            Some(PreviewWarmReady {
                item_id,
                outcome: found(read, access.token.as_ref(), context),
            })
        })
        .collect();
    Ok(PreviewWarm { answered: true, ready })
}
