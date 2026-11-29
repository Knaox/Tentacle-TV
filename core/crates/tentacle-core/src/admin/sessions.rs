//! Les SESSIONS EN DIRECT de l'administration — portage de
//! `packages/shared/src/adminSessions/{delivery,nowPlaying,listening}.ts`
//! (parité : `core/parity/admin/sessions.cases.json`), et le modèle de la page
//! (`admin.sessions`) : chaque session de `GET /api/admin/sessions` habillée
//! de son mode de diffusion, de son titre, de sa ligne d'écoute.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;

const AUDIO_ONLY: [&str; 2] = ["Audio", "AudioBook"];

fn text<'a>(value: &'a Value, pointer: &str) -> Option<&'a str> {
    value.pointer(pointer).and_then(Value::as_str)
}

fn has_video(session: &Value) -> bool {
    if session.pointer("/source/videoCodec").is_some() {
        return true;
    }
    !AUDIO_ONLY.contains(&text(session, "/nowPlaying/type").unwrap_or(""))
}

/// `direct`, `remux`, `audio`, `video`, `pending` (`deliveryOf`).
pub fn delivery_of(session: &Value, session_states: bool) -> &'static str {
    let video = has_video(session);
    if let Some(transcoding) = session.get("transcoding").filter(|t| !t.is_null()) {
        let flag = |key: &str| transcoding.get(key).and_then(Value::as_bool).unwrap_or(false);
        if video && !flag("isVideoDirect") {
            return "video";
        }
        return if flag("isAudioDirect") { "remux" } else { "audio" };
    }
    if text(session, "/playMethod") == Some("Transcode") {
        if !video {
            return "audio";
        }
        return if session_states { "pending" } else { "video" };
    }
    "direct"
}

/// « S1 E2 » (`sessionEpisodeCode`).
pub fn session_episode_code(season: Option<f64>, episode: Option<f64>) -> Option<String> {
    let parts: Vec<String> = [season.map(|s| format!("S{s}")), episode.map(|e| format!("E{e}"))]
        .into_iter()
        .flatten()
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

fn generic_episode_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    let rest = ["episode", "épisode", "ep.", "ep"]
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix));
    rest.is_some_and(|rest| {
        let digits = rest.trim_start_matches(char::is_whitespace);
        !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NowPlayingTitle {
    pub title: String,
    pub episode: Option<String>,
    pub full: String,
}

pub fn now_playing_title(item: &Value) -> NowPlayingTitle {
    let name = crate::text::js_trim(text(item, "/name").unwrap_or("")).to_owned();
    let series = crate::text::js_trim(text(item, "/seriesName").unwrap_or("")).to_owned();
    if text(item, "/type") != Some("Episode") {
        return NowPlayingTitle {
            title: name.clone(),
            episode: None,
            full: name,
        };
    }
    let number = |key: &str| item.get(key).and_then(Value::as_f64);
    let code = session_episode_code(number("seasonNumber"), number("episodeNumber"));
    let own = (!name.is_empty() && !(code.is_some() && generic_episode_name(&name))).then(|| name.clone());
    let full = |title: &str, episode: &Option<String>| match episode {
        Some(episode) => format!("{title} — {episode}"),
        None => title.to_owned(),
    };
    if series.is_empty() {
        let title = own.clone().or_else(|| code.clone()).unwrap_or_else(|| name.clone());
        let episode = own.is_some().then_some(code).flatten();
        return NowPlayingTitle {
            full: full(&title, &episode),
            title,
            episode,
        };
    }
    let joined: Vec<String> = [code, own].into_iter().flatten().collect();
    let episode = (!joined.is_empty()).then(|| joined.join(" · "));
    NowPlayingTitle {
        full: full(&series, &episode),
        title: series,
        episode,
    }
}

pub fn is_listening(item: &Value) -> bool {
    item.get("fromExtension") == Some(&Value::Bool(true)) || AUDIO_ONLY.contains(&text(item, "/type").unwrap_or(""))
}

/// « Artiste · Album » d'une écoute ; `None` : pas une écoute, ou rien à dire.
pub fn listening_line(item: &Value) -> Option<String> {
    if !is_listening(item) {
        return None;
    }
    let parts: Vec<&str> = ["artists", "album"]
        .iter()
        .filter_map(|key| item.get(*key).and_then(Value::as_str).map(crate::text::js_trim))
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// On écrit à qui regarde, pas à qui écoute (`sessionOffersMessage`).
pub fn session_offers_message(item: Option<&Value>) -> bool {
    item.is_none_or(|item| !is_listening(item))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminSessionView {
    /// La session telle que le serveur la rend.
    #[ts(type = "unknown")]
    pub session: Value,
    /// `null` : rien en lecture.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub delivery: Option<crate::wire::FixedStr>,
    pub title: Option<NowPlayingTitle>,
    pub listening: Option<String>,
    pub offers_message: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminSessionsView {
    pub sessions: Vec<AdminSessionView>,
    /// Les salles de Watch Together, telles que le serveur les rend.
    #[ts(type = "unknown")]
    pub groups: Value,
}

pub fn decorate(raw: &Value, session_states: bool) -> AdminSessionsView {
    let sessions = raw
        .get("sessions")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|session| {
                    let item = session.get("nowPlaying").filter(|n| !n.is_null());
                    AdminSessionView {
                        delivery: item.map(|_| delivery_of(session, session_states)),
                        title: item.map(now_playing_title),
                        listening: item.and_then(listening_line),
                        offers_message: session_offers_message(item),
                        session: session.clone(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    AdminSessionsView {
        sessions,
        groups: raw.get("groups").cloned().unwrap_or(Value::Array(Vec::new())),
    }
}

pub async fn admin_sessions(context: &CoreContext) -> Result<AdminSessionsView, Refusal> {
    let raw: Value = context.tentacle()?.get("/api/admin/sessions").await?;
    Ok(decorate(&raw, context.capabilities.server_has("admin.sessionStates")))
}
