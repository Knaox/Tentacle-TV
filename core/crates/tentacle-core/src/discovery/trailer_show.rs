//! LA SÉANCE DE BANDES-ANNONCES : la file à lire, le flux de chacune et ses sous-titres, ce qui suit un échec.
//! Portage de `packages/shared/src/trailers/player/` (`trailerQueue`, `trailerStream`, `trailerSubtitleMemory`) et de
//! `trailerPlayerApi.ts`.
//!
//! - la file : le catalogue du titre, dans l'ordre du serveur, sans les fichiers de la bibliothèque (le lecteur de
//!   l'app les lit) ; ou UNE vidéo ;
//! - Dailymotion se lit d'abord sans le serveur : ses métadonnées donnent un maître SANS publicité, signé pour cet
//!   appareil ; sinon le relais. YouTube, toujours le relais ;
//! - un sous-titre CHOISI se retient par compte ; sans choix, celui posé dans la langue du serveur, sauf pour une
//!   bande-annonce déjà dans cette langue ; jamais la reconnaissance vocale ;
//! - après un échec : la suivante ; au bout de la file, YouTube s'ouvre dans son app, Dailymotion se ferme (son
//!   lecteur insère des publicités).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::features::TRAILER_CATALOG;
use super::trailer_catalog::{TrailerPlayback, TrailerScope, catalog_path, item_id_of, lang_of, read_catalog};
use super::trailer_library_catalog::catalog_from_library;
use super::trailer_preview_title::TrailerPreviewMediaType;
use super::trailer_rank::played_trailer_version;
use super::trailer_stream::{RelayHeader, RelayStream, RelayedPlayback, TrailerStreamResult, resolve_query};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HttpMethod, HttpRequest};
use crate::session::Provider;

/// La clé du sous-titre retenu, suivie du compte. ⚠️ Traversée par une chaîne : elle ne se renomme pas.
pub const SUBTITLE_KEY: &str = "tentacle_trailer_subtitle:";
/// Ce qu'on garde de « Désactivés ».
const OFF: &str = "off";
const REPORT_PATH: &str = "/api/trailers/report";
const MAX_SUBTITLES: usize = 12;
const MAX_REPORT_MS: f64 = 600_000.0;
const MAX_REASON: usize = 200;
const DAILYMOTION_METADATA: &str = "https://www.dailymotion.com/player/metadata/video/";
const DAILYMOTION_TIMEOUT_MS: u32 = 8_000;
const DAILYMOTION_MAX_BYTES: usize = 512 * 1024;

/// Ce dont on veut voir les bandes-annonces.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum TrailerShowTarget {
    /// Un titre de la bibliothèque.
    Item { item_id: String },
    /// Un titre TMDB, le plus souvent absent de la bibliothèque.
    Title {
        tmdb_id: f64,
        media_type: TrailerPreviewMediaType,
        #[serde(default)]
        #[ts(optional = nullable)]
        season: Option<u32>,
    },
    /// Une vidéo YouTube, seule.
    Youtube {
        yt_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        name: Option<String>,
    },
}

/// Une vidéo de la file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrailerShowEntry {
    /// « yt:… », « dm:… ».
    pub key: String,
    pub playback: RelayedPlayback,
    pub name: String,
    /// `localized`, `subtitled`, `original`, `unknown` ; `null` hors catalogue.
    pub version: Option<String>,
    pub scope: Option<TrailerScope>,
    /// `allocine`, `youtube` ou `dailymotion`.
    pub origin: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrailerShow {
    /// Vide : rien à lire.
    pub entries: Vec<TrailerShowEntry>,
    /// La première à lire : celle qu'on a touchée, sinon la tête de la file.
    pub start: usize,
    /// La langue qui a décidé des versions ; `null` hors catalogue.
    pub language: Option<String>,
}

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

/// Où en est la file, pour décider de la suite.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrailerPlace {
    pub index: usize,
    pub count: usize,
}

/// Ce que l'écran fait d'une vidéo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "step", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum TrailerStep {
    Play {
        stream: RelayStream,
        headers: Vec<RelayHeader>,
        subtitles: Vec<TrailerSubtitle>,
        /// La piste montrée au départ ; `null` : aucune.
        subtitle: Option<String>,
        /// Celle que le bouton « Sous-titres » allume ; `null` : pas de bouton.
        offered: Option<String>,
        /// La version qu'on ENTEND : un doublage par IA que le serveur a écarté ne se dit pas VF.
        version: Option<String>,
    },
    /// Passer à la suivante.
    Next,
    /// L'ouvrir ailleurs (l'app YouTube), et fermer.
    Outside {
        url: String,
    },
    Close,
}

/// L'identité d'une vidéo dans la file.
pub fn entry_key(playback: &RelayedPlayback) -> String {
    match playback {
        RelayedPlayback::Youtube { yt_id } => format!("yt:{yt_id}"),
        RelayedPlayback::Dailymotion { video_id } => format!("dm:{video_id}"),
    }
}

fn primary(lang: &str) -> String {
    lang.split(['-', '_']).next().unwrap_or("").to_lowercase()
}

/// Après un échec (`trailerFailureStep`). `embed` : le serveur ne peut pas extraire YouTube en ce moment.
pub fn failure_step(playback: &RelayedPlayback, place: TrailerPlace, embed: bool) -> TrailerStep {
    let outside = match playback {
        RelayedPlayback::Youtube { yt_id } => Some(TrailerStep::Outside {
            url: format!("https://www.youtube.com/watch?v={yt_id}"),
        }),
        RelayedPlayback::Dailymotion { .. } => None,
    };
    if embed && let Some(outside) = outside {
        return outside;
    }
    if place.index + 1 < place.count {
        return TrailerStep::Next;
    }
    outside.unwrap_or(TrailerStep::Close)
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
fn is_lang(text: &str) -> bool {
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

/// Le maître sans publicité des métadonnées de Dailymotion (`pickDailymotionMaster`) ; protégée, retirée : aucun.
pub fn dailymotion_master(metadata: &Value) -> Option<String> {
    let set = |field: &str| metadata.get(field).and_then(Value::as_bool) == Some(true);
    if metadata.get("error").is_some_and(Value::is_object) || set("is_password_protected") || set("private") {
        return None;
    }
    let lists = metadata.pointer("/qualities/auto")?.as_array()?;
    lists.iter().find_map(|quality| {
        let url = quality.get("url").and_then(Value::as_str)?;
        let host = url.strip_prefix("https://")?.split('/').next()?;
        let hls = quality.get("type").is_none_or(|kind| {
            kind.as_str()
                .is_some_and(|kind| kind.to_lowercase().contains("mpegurl"))
        });
        (host.ends_with(".dailymotion.com") && hls).then(|| url.to_owned())
    })
}

async fn dailymotion_direct(context: &CoreContext, video_id: &str) -> Option<String> {
    let request = HttpRequest::get(format!("{DAILYMOTION_METADATA}{video_id}"))
        .timeout(DAILYMOTION_TIMEOUT_MS)
        .max_response(DAILYMOTION_MAX_BYTES);
    let response = context.host.http.send(request).await.ok()?;
    if !response.is_success() {
        return None;
    }
    dailymotion_master(&serde_json::from_slice(&response.body).ok()?)
}

fn title_path(
    tmdb_id: f64,
    media_type: TrailerPreviewMediaType,
    season: Option<u32>,
    lang: Option<&str>,
) -> Option<String> {
    let whole = tmdb_id.fract() == 0.0 && (1.0..1e15).contains(&tmdb_id);
    let tv = matches!(media_type, TrailerPreviewMediaType::Tv);
    let mut path = whole.then(|| {
        let kind = if tv { "tv" } else { "movie" };
        format!("/api/trailers/catalog?tmdbId={tmdb_id}&mediaType={kind}")
    })?;
    if let Some(season) = season.filter(|season| tv && *season < 1000) {
        path.push_str(&format!("&season={season}"));
    }
    if let Some(lang) = lang_of(lang.map(Value::from).as_ref()) {
        path.push_str(&format!("&lang={lang}"));
    }
    Some(path)
}

/// La file d'une séance ; `start` : la clé de la vidéo touchée.
pub async fn trailer_show(
    context: &CoreContext,
    target: &TrailerShowTarget,
    start: Option<&str>,
    lang: Option<&str>,
) -> Result<TrailerShow, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    let provider = context.capabilities.provider_of(&TRAILER_CATALOG, context);
    let path = match target {
        TrailerShowTarget::Youtube { yt_id, name } => {
            let playback = RelayedPlayback::Youtube { yt_id: yt_id.clone() };
            resolve_query(&playback).ok_or(Refusal("invalid_item_id"))?;
            let entry = TrailerShowEntry {
                key: entry_key(&playback),
                playback,
                name: name.clone().unwrap_or_default(),
                version: None,
                scope: None,
                origin: "youtube".to_owned(),
            };
            return Ok(TrailerShow {
                entries: vec![entry],
                start: 0,
                language: None,
            });
        }
        TrailerShowTarget::Item { item_id } => {
            let id = Value::from(item_id.as_str());
            let id_text = item_id_of(Some(&id)).ok_or(Refusal("invalid_item_id"))?;
            if matches!(provider, Some(Provider::Jellyfin)) {
                let catalog = catalog_from_library(context, &id_text, lang).await;
                return Ok(queue_of(catalog, start));
            }
            catalog_path(Some(&id), lang.map(Value::from).as_ref())
        }
        TrailerShowTarget::Title {
            tmdb_id,
            media_type,
            season,
        } => title_path(*tmdb_id, *media_type, *season, lang),
    };
    let path = path.ok_or(Refusal("invalid_item_id"))?;
    if !matches!(provider, Some(Provider::Tentacle)) {
        return Ok(queue_of(None, start));
    }
    let body: Value = context.tentacle()?.get(&path).await?;
    Ok(queue_of(read_catalog(&body), start))
}

fn queue_of(catalog: Option<super::trailer_catalog::TrailerCatalog>, start: Option<&str>) -> TrailerShow {
    let Some(catalog) = catalog else {
        return TrailerShow {
            entries: Vec::new(),
            start: 0,
            language: None,
        };
    };
    let entries: Vec<TrailerShowEntry> = (catalog.entries.into_iter())
        .filter_map(|entry| {
            let (playback, server) = match entry.playback {
                TrailerPlayback::Jellyfin { .. } => return None,
                TrailerPlayback::Youtube { yt_id } => (RelayedPlayback::Youtube { yt_id }, "youtube"),
                TrailerPlayback::Dailymotion { video_id } => (RelayedPlayback::Dailymotion { video_id }, "dailymotion"),
            };
            Some(TrailerShowEntry {
                key: entry_key(&playback),
                playback,
                name: entry.name,
                version: Some(entry.version),
                scope: Some(entry.scope),
                origin: if entry.source == "allocine" { "allocine" } else { server }.to_owned(),
            })
        })
        .collect();
    let at = start.and_then(|key| entries.iter().position(|entry| entry.key == key));
    TrailerShow {
        start: at.unwrap_or(0),
        entries,
        language: catalog.language,
    }
}

fn subtitle_key(context: &CoreContext) -> Option<String> {
    context.session.user_id().map(|user| format!("{SUBTITLE_KEY}{user}"))
}

/// La vidéo à lire : son flux et ses sous-titres, ou ce qu'il faut faire à la place.
pub async fn trailer_open(
    context: &CoreContext,
    playback: &RelayedPlayback,
    version: Option<String>,
    language: Option<String>,
    place: TrailerPlace,
) -> Result<TrailerStep, Refusal> {
    resolve_query(playback).ok_or(Refusal("invalid_item_id"))?;
    if let RelayedPlayback::Dailymotion { video_id } = playback
        && let Some(url) = dailymotion_direct(context, video_id).await
    {
        return Ok(TrailerStep::Play {
            stream: RelayStream { url, hls: true },
            headers: Vec::new(),
            subtitles: Vec::new(),
            subtitle: None,
            offered: None,
            version,
        });
    }
    let (result, body) = super::trailer_stream::trailer_stream_with_body(context, playback).await?;
    let (stream, headers) = match result {
        TrailerStreamResult::Ready { stream, headers } => (stream, headers),
        TrailerStreamResult::Embed => return Ok(failure_step(playback, place, true)),
        TrailerStreamResult::Unavailable | TrailerStreamResult::Failed => {
            return Ok(failure_step(playback, place, false));
        }
    };
    let server_url = context
        .tentacle()
        .map(|server| server.access().server_url.clone())
        .unwrap_or_default();
    let subtitles = body
        .as_ref()
        .map(|body| read_subtitles(body, &server_url))
        .unwrap_or_default();
    let text = |pointer: &str| {
        let text = body.as_ref()?.pointer(pointer)?.as_str()?;
        is_lang(text).then(|| text.to_owned())
    };
    let language = language.or_else(|| text("/language"));
    let heard = text("/audio/lang");
    let version = version.map(|claimed| played_trailer_version(&claimed, heard.as_deref(), language.as_deref()));
    let kept = match subtitle_key(context) {
        Some(key) => context.services.store.get(&key).await.ok().flatten(),
        None => None,
    };
    Ok(TrailerStep::Play {
        subtitle: start_subtitle(&subtitles, kept.as_deref(), language.as_deref(), version.as_deref()),
        offered: offered_subtitle(&subtitles, language.as_deref()),
        stream,
        headers,
        subtitles,
        version,
    })
}

/// Retient le sous-titre choisi pour les suivantes ; `None` : désactivés.
pub async fn keep_subtitle(context: &CoreContext, lang: Option<&str>) -> Result<bool, Refusal> {
    let key = subtitle_key(context).ok_or(Refusal("no_session"))?;
    let value = lang.filter(|lang| is_lang(lang)).unwrap_or(OFF);
    let store = &context.services.store;
    store.set(&key, value).await.map_err(|error| Refusal(error.code()))?;
    Ok(true)
}

/// Le compte rendu d'une lecture au serveur : la première image, ou l'échec et sa raison. Perdu, il ne gêne personne.
pub async fn report(context: &CoreContext, playback: &RelayedPlayback, ms: f64, failure: Option<&str>) {
    let Ok(server) = context.tentacle() else { return };
    let mut body = match playback {
        RelayedPlayback::Youtube { yt_id } => json!({ "ytId": yt_id }),
        RelayedPlayback::Dailymotion { video_id } => json!({ "dmId": video_id }),
    };
    body["ok"] = json!(failure.is_none());
    body["ms"] = json!(if ms.is_finite() {
        ms.clamp(0.0, MAX_REPORT_MS).round()
    } else {
        0.0
    });
    if let Some(reason) = failure {
        body["reason"] = json!(reason.chars().take(MAX_REASON).collect::<String>());
    }
    let request = server.request(HttpMethod::Post, REPORT_PATH, &[]).json(&body);
    let _ = server.send(request, REPORT_PATH).await;
}
