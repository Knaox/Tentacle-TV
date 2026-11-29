//! L'aperçu d'un titre désigné par sa clé TMDB (souvent HORS bibliothèque : le `subject` d'une
//! case de vue d'extension, `movie:603`) — `GET /api/trailers/preview?tmdbId=…&mediaType=…`,
//! même route et même capacité (`trailers.preview`) que l'aperçu d'un titre de la bibliothèque,
//! mêmes refus, même machine (`discovery::preview`). Portage de la branche `tmdbId` de
//! `trailerPreviewPath` (`packages/shared/src/trailers/trailerPreview.ts`).
//!
//! En connexion DIRECTE : rien (`unsupported`) — Jellyfin ne sait rien d'un titre qu'il n'a pas,
//! et le cœur ne parle jamais à TMDB.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::features::TRAILER_PREVIEW;
use super::trailer_preview::{PreviewMissReason, TrailerPreviewOutcome, from_server, missing, preview_lang_of};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::Provider;

/// Le genre d'un titre TMDB (`TrailerPreviewMediaType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TrailerPreviewMediaType {
    Movie,
    Tv,
}

impl TrailerPreviewMediaType {
    fn key(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Tv => "tv",
        }
    }
}

/// L'identifiant TMDB lisible (`previewTmdbIdOf` : `^[1-9]\d{0,9}$`) ; `None` sinon.
pub fn preview_tmdb_id_of(value: f64) -> Option<u64> {
    (value.is_finite() && value.fract() == 0.0 && (1.0..1e10).contains(&value)).then_some(value as u64)
}

/// `trailerPreviewPath` pour une clé TMDB ; `None` : rien à demander. `dm=1`, comme pour un titre
/// de la bibliothèque (`preview_path`).
pub fn preview_title_path(tmdb_id: f64, media_type: TrailerPreviewMediaType, lang: Option<&str>) -> Option<String> {
    let tmdb_id = preview_tmdb_id_of(tmdb_id)?;
    let mut path = format!("/api/trailers/preview?tmdbId={tmdb_id}&mediaType={}", media_type.key());
    if let Some(lang) = lang.and_then(preview_lang_of) {
        path.push_str(&format!("&lang={lang}"));
    }
    path.push_str("&dm=1");
    Some(path)
}

/// L'aperçu d'un titre désigné par sa clé TMDB. `retries` : les refus passagers déjà essuyés
/// pendant ce survol (`state.retries` de la machine).
pub async fn trailer_preview_title(
    context: &CoreContext,
    tmdb_id: f64,
    media_type: TrailerPreviewMediaType,
    lang: Option<&str>,
    retries: f64,
) -> Result<TrailerPreviewOutcome, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    let Some(path) = preview_title_path(tmdb_id, media_type, lang) else {
        return Err(Refusal("invalid_tmdb_id"));
    };
    match context.capabilities.provider_of(&TRAILER_PREVIEW, context) {
        Some(Provider::Tentacle) => from_server(context, &path, retries).await,
        _ => Ok(missing(PreviewMissReason::Unsupported, retries)),
    }
}
