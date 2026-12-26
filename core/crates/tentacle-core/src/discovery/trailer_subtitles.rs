//! LES SOUS-TITRES d'une bande-annonce : ceux que le relais offre, celui du lancement, celui qu'on retient. Portage de
//! `packages/shared/src/trailers/player/` (`trailerStream`, `trailerSubtitleMemory`).
//!
//! Un choix se retient par compte ; sans choix, celui posé dans la langue du serveur, sauf pour une bande-annonce déjà
//! dans cette langue ; jamais la reconnaissance vocale.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;

/// La clé du sous-titre retenu, suivie du compte. ⚠️ Traversée par une chaîne : elle ne se renomme pas.
pub const SUBTITLE_KEY: &str = "tentacle_trailer_subtitle:";
/// Ce qu'on garde de « Désactivés ».
const OFF: &str = "off";
const MAX_SUBTITLES: usize = 12;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrailerSubtitle {
    pub lang: String,
    pub label: String,
    /// Reconnaissance vocale.
    pub auto: bool,
    /// Le WebVTT, derrière le serveur.
    pub url: String,
}

fn primary(lang: &str) -> String {
    lang.split(['-', '_']).next().unwrap_or("").to_lowercase()
}

/// La piste au lancement (`trailerStartSubtitle`) : le choix retenu l'emporte, « Désactivés » compris.
pub fn start_subtitle(
    tracks: &[TrailerSubtitle],
    kept: Option<&str>,
    language: Option<&str>,
    version: Option<&str>,
) -> Option<String> {
    if let Some(kept) = kept.filter(|kept| !kept.is_empty()) {
        if kept == OFF {
            return None;
        }
        let exact = tracks.iter().find(|track| track.lang.eq_ignore_ascii_case(kept));
        let near = || tracks.iter().find(|track| primary(&track.lang) == primary(kept));
        return exact.or_else(near).map(|track| track.lang.clone());
    }
    let wanted = primary(language.filter(|_| version != Some("localized"))?);
    tracks
        .iter()
        .find(|track| !track.auto && primary(&track.lang) == wanted)
        .map(|track| track.lang.clone())
}

/// Celle que le bouton allume : la langue du serveur, sinon la première posée, sinon la première.
pub fn offered_subtitle(tracks: &[TrailerSubtitle], language: Option<&str>) -> Option<String> {
    let wanted = primary(language.unwrap_or(""));
    let mut posed = tracks.iter().filter(|track| !track.auto);
    let own = posed.clone().find(|track| primary(&track.lang) == wanted);
    own.or_else(|| posed.next())
        .or_else(|| tracks.first())
        .map(|track| track.lang.clone())
}

/// `[a-zA-Z]{2,3}(-[a-zA-Z0-9]{2,8}){0,2}`.
pub(super) fn is_lang(text: &str) -> bool {
    let mut parts = text.split('-');
    let head = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    (2..=3).contains(&head.len())
        && head.bytes().all(|byte| byte.is_ascii_alphabetic())
        && rest.len() <= 2
        && rest
            .iter()
            .all(|part| (2..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric()))
}

/// Un chemin relayé par CE serveur, jamais une adresse ailleurs.
fn is_relay_path(path: &str) -> bool {
    path.strip_prefix("/api/trailers/").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_./?=&%-".contains(&byte))
    })
}

/// Les sous-titres d'une réponse de `/resolve` : illisibles ou étrangers au relais, écartés.
pub fn read_subtitles(body: &Value, server_url: &str) -> Vec<TrailerSubtitle> {
    let mut out: Vec<TrailerSubtitle> = Vec::new();
    for raw in body.get("subtitles").and_then(Value::as_array).into_iter().flatten() {
        let text = |field: &str| raw.get(field).and_then(Value::as_str);
        let (Some(path), Some(lang)) = (text("path").filter(|path| is_relay_path(path)), text("lang")) else {
            continue;
        };
        if !is_lang(lang) || out.iter().any(|track| track.lang == lang) {
            continue;
        }
        out.push(TrailerSubtitle {
            lang: lang.to_owned(),
            label: text("label")
                .filter(|label| !label.is_empty())
                .unwrap_or(lang)
                .to_owned(),
            auto: raw.get("auto").and_then(Value::as_bool) == Some(true),
            url: format!("{server_url}{path}"),
        });
        if out.len() == MAX_SUBTITLES {
            break;
        }
    }
    out
}

fn subtitle_key(context: &CoreContext) -> Option<String> {
    context.session.user_id().map(|user| format!("{SUBTITLE_KEY}{user}"))
}

/// Le choix gardé de ce compte ; `None` : aucun.
pub async fn kept_subtitle(context: &CoreContext) -> Option<String> {
    context.services.store.get(&subtitle_key(context)?).await.ok().flatten()
}

/// Retient le sous-titre choisi pour les suivantes ; `None` : désactivés.
pub async fn keep_subtitle(context: &CoreContext, lang: Option<&str>) -> Result<bool, Refusal> {
    let key = subtitle_key(context).ok_or(Refusal("no_session"))?;
    let value = lang.filter(|lang| is_lang(lang)).unwrap_or(OFF);
    let store = &context.services.store;
    store.set(&key, value).await.map_err(|error| Refusal(error.code()))?;
    Ok(true)
}
