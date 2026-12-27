//! L'habillage de l'instantané : une carte par lecture, une par salle, une
//! ligne par connecté sans lecture (`SessionCard.tsx`, `WatchGroupCard.tsx`,
//! `IdleSessions.tsx`, `SessionsSummary.tsx`).

use serde_json::Value;

use super::{GroupCard, GroupMember, IdleSession, SessionCard, SessionsPage};
use crate::admin::session_rules::app::session_app;
use crate::admin::session_rules::explain::explain_playback;
use crate::admin::session_rules::feedback::TargetState;
use crate::admin::session_rules::format::{channels_label, codec_label, join_parts, range_label, resolution_label};
use crate::admin::sessions::{delivery_of, is_listening, listening_line, now_playing_title, session_offers_message};
use crate::jellyfin::JellyfinClient;
use crate::library::cards::image_url::{ImageBox, image_url_boxed};
use crate::offline::rules::js_date::js_date_parse;
use crate::text::encode_uri_component;

const DELIVERY_ORDER: [&str; 5] = ["direct", "remux", "audio", "video", "pending"];

pub struct PageContext<'a> {
    pub locale: &'a str,
    pub now: f64,
    pub session_states: bool,
    pub group_chat: bool,
    pub jellyfin: Option<&'a JellyfinClient>,
}

fn s<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}
fn n(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn item_of(session: &Value) -> Option<&Value> {
    session.get("nowPlaying").filter(|i| !i.is_null())
}

fn artwork(item: &Value, listening: bool, width: u32, ctx: &PageContext<'_>) -> Option<String> {
    if let Some(url) = s(item, "imageUrl").filter(|u| u.starts_with("https://")) {
        return Some(url.to_owned());
    }
    let id = s(item, "imageItemId").filter(|id| !id.is_empty())?;
    let width = if listening { 240 } else { width };
    Some(image_url_boxed(
        ctx.jellyfin?,
        id,
        "Primary",
        ImageBox::width(width),
        Some(80),
        s(item, "imageTag"),
    ))
}

/// L'image large d'un titre de la bibliothèque : celle que montre un écran de poche, en grand.
fn scene(item: &Value, listening: bool, ctx: &PageContext<'_>) -> Option<String> {
    let id = s(item, "imageItemId").filter(|id| !id.is_empty() && !listening)?;
    let size = ImageBox::width(960);
    Some(image_url_boxed(ctx.jellyfin?, id, "Backdrop", size, Some(80), None))
}

/// La photo d'un compte, à son étiquette : une photo changée change d'adresse.
fn face(session: &Value, ctx: &PageContext<'_>) -> Option<String> {
    let tag = s(session, "userImageTag").filter(|tag| !tag.is_empty())?;
    let id = encode_uri_component(s(session, "userId").filter(|id| !id.is_empty())?);
    let query = [("maxWidth", "160"), ("quality", "85"), ("tag", tag)];
    Some(ctx.jellyfin?.url(&format!("/Users/{id}/Images/Primary"), &query))
}

fn source_line(session: &Value) -> Option<String> {
    let src = session.get("source").filter(|v| !v.is_null())?;
    let video = join_parts(&[
        codec_label(s(src, "videoCodec")),
        resolution_label(n(src, "width"), n(src, "height")),
        range_label(s(src, "videoRange")),
    ]);
    let audio = join_parts(&[
        codec_label(s(src, "audioCodec")),
        channels_label(n(src, "audioChannels")),
        s(src, "audioLanguage").map(str::to_uppercase),
    ]);
    let line = join_parts(&[Some(video), Some(audio), s(src, "subtitle").map(str::to_owned)]);
    (!line.is_empty()).then_some(line)
}

fn card(session: &Value, item: &Value, ctx: &PageContext<'_>) -> SessionCard {
    let delivery = delivery_of(session, ctx.session_states);
    let title = now_playing_title(item);
    let year = n(item, "productionYear")
        .filter(|_| title.episode.is_none())
        .map(|y| y.to_string());
    let listening = is_listening(item);
    let app = session_app(session);
    SessionCard {
        id: s(session, "id").unwrap_or("").to_owned(),
        user_id: s(session, "userId").unwrap_or("").to_owned(),
        user_name: s(session, "userName").unwrap_or("").to_owned(),
        family_guest_of: s(session, "familyGuestOf").map(str::to_owned),
        app_text: app.text(),
        app,
        via_tentacle: b(session, "viaTentacle"),
        supports_remote_control: b(session, "supportsRemoteControl"),
        is_paused: b(session, "isPaused"),
        position_ticks: n(session, "positionTicks").unwrap_or(0.0),
        position_at: n(session, "positionAt").unwrap_or(0.0),
        run_time_ticks: n(item, "runTimeTicks"),
        subline: listening_line(item).or(year),
        listening,
        artwork: artwork(item, listening, 160, ctx),
        scene: scene(item, listening, ctx),
        face: face(session, ctx),
        from_extension: b(item, "fromExtension"),
        offers_message: session_offers_message(Some(item)),
        delivery: delivery.to_owned(),
        explanation: explain_playback(session, delivery, ctx.locale),
        completion: (delivery != "direct")
            .then(|| {
                session
                    .pointer("/transcoding/completionPercentage")
                    .and_then(Value::as_f64)
            })
            .flatten()
            .map(|p| p.round() as u32),
        source_line: source_line(session),
        title,
    }
}

/// « il y a 3 minutes » d'une dernière activité (secondes, minutes, heures).
fn last_active(iso: &str, now: f64, locale: &str) -> String {
    let fr = locale.to_ascii_lowercase().starts_with("fr");
    let at = js_date_parse(iso).map_or(now, |d| d.ms);
    let seconds = ((at - now) / 1000.0).round().min(0.0) as i64;
    let (count, unit_fr, unit_en) = if seconds.abs() < 60 {
        (-seconds, "seconde", "second")
    } else if (seconds as f64 / 60.0).round().abs() < 60.0 {
        (-((seconds as f64 / 60.0).round() as i64), "minute", "minute")
    } else {
        (-((seconds as f64 / 3600.0).round() as i64), "heure", "hour")
    };
    match (count, fr) {
        (0, true) => "maintenant".to_owned(),
        (0, false) => "now".to_owned(),
        (c, true) => format!("il y a {c} {unit_fr}{}", if c > 1 { "s" } else { "" }),
        (c, false) => format!("{c} {unit_en}{} ago", if c > 1 { "s" } else { "" }),
    }
}

fn member(m: &Value, sessions: &[Value], ctx: &PageContext<'_>) -> GroupMember {
    let session = s(m, "sessionId").and_then(|id| sessions.iter().find(|x| s(x, "id") == Some(id)));
    let drift = n(m, "driftMs");
    let in_playback = b(m, "inPlayback");
    let status = match () {
        _ if !in_playback => "notInPlayback",
        _ if b(m, "buffering") => "buffering",
        _ if drift.is_some_and(|d| d.abs() >= 250.0) => "drift",
        _ => "inSync",
    };
    GroupMember {
        user_id: s(m, "userId").unwrap_or("").to_owned(),
        user_name: s(m, "userName").unwrap_or("").to_owned(),
        is_host: b(m, "isHost"),
        status: status.to_owned(),
        drift_ms: drift.map(|d| d.round() as i64),
        face: session.and_then(|x| face(x, ctx)),
        no_session: session.is_none() && in_playback,
        app: session.map(session_app),
        delivery: session
            .filter(|x| item_of(x).is_some())
            .map(|x| delivery_of(x, ctx.session_states).to_owned()),
    }
}

fn group(g: &Value, sessions: &[Value], ctx: &PageContext<'_>) -> (GroupCard, TargetState) {
    let members: Vec<&Value> = g
        .get("members")
        .and_then(Value::as_array)
        .map(|m| m.iter().collect())
        .unwrap_or_default();
    let member_session = |m: &Value| s(m, "sessionId").and_then(|id| sessions.iter().find(|x| s(x, "id") == Some(id)));
    let item = members.iter().filter_map(|m| member_session(m)).find_map(item_of);
    let reading = members
        .iter()
        .filter_map(|m| member_session(m))
        .any(|x| item_of(x).is_some());
    let is_paused = b(g, "isPaused");
    let card = GroupCard {
        group_id: s(g, "groupId").unwrap_or("").to_owned(),
        is_paused,
        position_ticks: n(g, "positionTicks").unwrap_or(0.0),
        position_at: n(g, "positionAt").unwrap_or(0.0),
        run_time_ticks: item.and_then(|i| n(i, "runTimeTicks")),
        title: item.map(now_playing_title),
        artwork: item.and_then(|i| artwork(i, false, 120, ctx)),
        scene: item.and_then(|i| scene(i, is_listening(i), ctx)),
        closing: ctx.group_chat
            && members
                .iter()
                .all(|m| !b(m, "inPlayback") && s(m, "sessionId").is_none()),
        members: members.iter().map(|m| member(m, sessions, ctx)).collect(),
    };
    (
        card,
        TargetState {
            playing: reading,
            is_paused,
        },
    )
}

pub fn build_page(raw: &Value, ctx: &PageContext<'_>) -> SessionsPage {
    let sessions: Vec<Value> = raw
        .get("sessions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut counts: Vec<(String, u32)> = DELIVERY_ORDER.iter().map(|k| ((*k).to_owned(), 0)).collect();
    let (mut playing, mut idle, mut targets) = (Vec::new(), Vec::new(), Vec::new());
    for session in &sessions {
        let id = s(session, "id").unwrap_or("").to_owned();
        targets.push((
            id.clone(),
            TargetState {
                playing: item_of(session).is_some(),
                is_paused: b(session, "isPaused"),
            },
        ));
        match item_of(session) {
            Some(item) => {
                let card = card(session, item, ctx);
                if let Some(slot) = counts.iter_mut().find(|(k, _)| *k == card.delivery) {
                    slot.1 += 1;
                }
                playing.push(card);
            }
            None => idle.push(IdleSession {
                id,
                user_name: s(session, "userName").unwrap_or("").to_owned(),
                face: face(session, ctx),
                family_guest_of: s(session, "familyGuestOf").map(str::to_owned),
                app: session_app(session),
                via_tentacle: b(session, "viaTentacle"),
                supports_remote_control: b(session, "supportsRemoteControl"),
                last_active: last_active(s(session, "lastActivity").unwrap_or(""), ctx.now, ctx.locale),
            }),
        }
    }
    let mut groups = Vec::new();
    for g in raw.get("groups").and_then(Value::as_array).cloned().unwrap_or_default() {
        let (card, target) = group(&g, &sessions, ctx);
        targets.push((card.group_id.clone(), target));
        groups.push(card);
    }
    SessionsPage {
        playing,
        groups,
        idle,
        counts,
        clock_offset_ms: n(raw, "serverTime").map_or(0.0, |t| t - ctx.now),
        targets,
        group_chat: ctx.group_chat,
    }
}
