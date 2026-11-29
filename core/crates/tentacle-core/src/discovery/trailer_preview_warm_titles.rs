//! La PRÉPARATION des aperçus de titres désignés par leur clé TMDB — les cases d'extension à
//! l'écran (le `subject` d'une case de vue, « movie:603 ») : l'extension de demandes, sous CEF, envoie ses affiches
//! visibles en sujets `{ tmdbId, mediaType }` (`preview/warm.ts`) ; le cœur fait de même. Même
//! route (`POST /api/trailers/preview/warm`), même capacité (`trailers.previewWarm`), même réponse
//! que `trailer_preview_warm` — la clé de chaque aperçu prêt est celle du `subject`. Contrat :
//! `TrailerPreviewWarmSubject` de `packages/shared/src/trailers/trailerPreviewWarm.ts`.
//!
//! En connexion directe et face à un serveur d'avant : rien n'est demandé (`answered` faux).

use serde_json::{Value, json};

use super::features::TRAILER_PREVIEW_WARM;
use super::trailer_preview::{found, preview_lang_of, read_preview};
use super::trailer_preview_title::{TrailerPreviewMediaType, preview_tmdb_id_of};
use super::trailer_preview_warm::{
    PreviewWarm, PreviewWarmReady, TRAILER_PREVIEW_WARM_MAX_SUBJECTS, TRAILER_PREVIEW_WARM_ROUTE,
};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::Provider;

/// Un titre TMDB lisible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WarmTitle {
    pub tmdb_id: u64,
    pub media_type: TrailerPreviewMediaType,
}

impl WarmTitle {
    fn media_key(self) -> &'static str {
        match self.media_type {
            TrailerPreviewMediaType::Movie => "movie",
            TrailerPreviewMediaType::Tv => "tv",
        }
    }

    /// La clé du `subject` : « movie:603 ».
    pub fn key(self) -> String {
        format!("{}:{}", self.media_key(), self.tmdb_id)
    }
}

/// La clé d'un `subject` (« movie:603 », « tv:1399 ») ; `None` : illisible (`previewTmdbIdOf`).
pub fn warm_title_of(key: &str) -> Option<WarmTitle> {
    let (kind, id) = key.split_once(':')?;
    let media_type = match kind {
        "movie" => TrailerPreviewMediaType::Movie,
        "tv" => TrailerPreviewMediaType::Tv,
        _ => return None,
    };
    let digits = !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()) && !id.starts_with('0');
    let tmdb_id = preview_tmdb_id_of(id.parse::<f64>().ok().filter(|_| digits)?)?;
    Some(WarmTitle { tmdb_id, media_type })
}

/// Les titres lisibles, sans doublon, 40 au plus (`parseTrailerPreviewWarmBody`).
pub fn warm_titles(keys: &[String]) -> Vec<WarmTitle> {
    let mut titles: Vec<WarmTitle> = Vec::new();
    for title in keys.iter().filter_map(|key| warm_title_of(key)) {
        if titles.len() >= TRAILER_PREVIEW_WARM_MAX_SUBJECTS {
            break;
        }
        if !titles.contains(&title) {
            titles.push(title);
        }
    }
    titles
}

/// Le corps de la demande : `dailymotion` comme l'aperçu au survol (`dm=1`).
pub fn warm_titles_body(titles: &[WarmTitle], lang: Option<&str>) -> Value {
    let subjects: Vec<Value> = titles
        .iter()
        .map(|title| json!({ "tmdbId": title.tmdb_id, "mediaType": title.media_key() }))
        .collect();
    let mut body = json!({ "subjects": subjects, "dailymotion": true });
    if let Some(lang) = lang.and_then(preview_lang_of) {
        body["lang"] = Value::from(lang);
    }
    body
}

/// Le sujet d'une entrée prête, sous sa clé ; `None` : illisible.
fn ready_key(entry: &Value) -> Option<String> {
    let subject = entry.get("subject")?;
    let id = subject.get("tmdbId")?.as_f64()?;
    let kind = subject.get("mediaType")?.as_str()?;
    warm_title_of(&format!("{kind}:{}", preview_tmdb_id_of(id)?)).map(WarmTitle::key)
}

/// Prépare les aperçus de ces titres TMDB ; rend ceux qui sont déjà prêts, sous leur clé.
pub async fn trailer_preview_warm_titles(
    context: &CoreContext,
    keys: &[String],
    lang: Option<&str>,
) -> Result<PreviewWarm, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    let refused = PreviewWarm {
        answered: false,
        ready: Vec::new(),
    };
    let titles = warm_titles(keys);
    if titles.is_empty() {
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
        .post::<Value>(TRAILER_PREVIEW_WARM_ROUTE, &warm_titles_body(&titles, lang))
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
            let key = ready_key(entry)?;
            let read = read_preview(entry.get("preview")?, &access.server_url)?;
            Some(PreviewWarmReady {
                item_id: key,
                outcome: found(read, access.token.as_ref(), context),
            })
        })
        .collect();
    Ok(PreviewWarm { answered: true, ready })
}
