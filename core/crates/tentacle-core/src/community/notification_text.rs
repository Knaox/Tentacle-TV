//! Le TEXTE d'une notification à partir de sa ligne BRUTE — portage de
//! `api-client/utils/notificationText.ts` (`formatNotifTitle`,
//! `notifBodyText`) : le serveur stocke le sujet, le statut, « auteur puis
//! extrait », jamais une phrase traduite ; les premières lignes portaient une
//! phrase française déjà composée, relue pour être retraduite.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::family::protocol::is_family_notification_type;

/// Un paramètre du texte : un texte tel quel, ou une clé à traduire (le statut d'un ticket).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum NotificationParam {
    Text(String),
    Key(#[serde(deserialize_with = "crate::wire::fixed")] crate::wire::FixedStr),
}

/// Le titre : une clé et ses paramètres, ou le texte brut (`key` absent).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NotificationTitle {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub text: Option<String>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub params: BTreeMap<&'static str, NotificationParam>,
}

fn status_key(raw: &str) -> Option<&'static str> {
    match raw {
        "open" => Some("tickets:statusOpen"),
        "in_progress" => Some("tickets:statusInProgress"),
        "resolved" => Some("tickets:statusResolved"),
        "closed" => Some("tickets:statusClosed"),
        _ => None,
    }
}

/// Le corps des notifications adressées aux administrateurs : première ligne l'auteur, le reste l'extrait.
pub fn parse_ticket_body(body: Option<&str>) -> (String, String) {
    match body {
        None | Some("") => (String::new(), String::new()),
        Some(body) => match body.split_once('\n') {
            Some((username, excerpt)) => (username.to_owned(), excerpt.to_owned()),
            None => (String::new(), body.to_owned()),
        },
    }
}

/// « Réponse sur "<sujet>" » (les toutes premières lignes).
fn legacy_reply(title: &str) -> Option<&str> {
    let rest = title.strip_prefix("Réponse sur")?;
    let rest = rest.trim_start_matches(char::is_whitespace);
    if rest.len() == title.len() - "Réponse sur".len() {
        return None;
    }
    let inner = rest.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.is_empty() && !inner.contains(['\n', '\r', '\u{2028}', '\u{2029}'])).then_some(inner)
}

/// « Ticket "<sujet>" — <statut> » : le PREMIER guillemet suivi du tiret, ni sujet ni statut sur deux lignes.
fn legacy_status(title: &str) -> Option<(&str, &str)> {
    let rest = title.strip_prefix("Ticket")?;
    let trimmed = rest.trim_start_matches(char::is_whitespace);
    if trimmed.len() == rest.len() {
        return None;
    }
    let body = trimmed.strip_prefix('"')?;
    let mut from = 0;
    while let Some(offset) = body[from..].find('"') {
        let quote = from + offset;
        let subject = &body[..quote];
        if subject.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
            return None;
        }
        let after = body[quote + 1..].trim_start_matches(char::is_whitespace);
        if let Some(status) = after.strip_prefix('—') {
            let status = status.trim_start_matches(char::is_whitespace);
            if !status.is_empty() && !status.contains(['\n', '\r', '\u{2028}', '\u{2029}']) && !subject.is_empty() {
                return Some((subject, status));
            }
        }
        from = quote + 1;
    }
    None
}

fn fr_status(raw: &str) -> Option<&'static str> {
    match raw {
        "Ouvert" => Some("open"),
        "En cours" => Some("in_progress"),
        "Résolu" => Some("resolved"),
        "Fermé" => Some("closed"),
        _ => None,
    }
}

fn keyed(key: &str, params: &[(&'static str, NotificationParam)]) -> NotificationTitle {
    NotificationTitle {
        key: Some(key.to_owned()),
        text: None,
        params: params.iter().cloned().collect(),
    }
}

fn raw(text: &str) -> NotificationTitle {
    NotificationTitle {
        key: None,
        text: Some(text.to_owned()),
        params: BTreeMap::new(),
    }
}

fn text(value: &str) -> NotificationParam {
    NotificationParam::Text(value.to_owned())
}

pub fn title_of(kind: &str, title: &str, body: Option<&str>) -> NotificationTitle {
    match kind {
        "ticket_reply" => keyed(
            "notifications:ticketReplyTitle",
            &[("subject", text(legacy_reply(title).unwrap_or(title)))],
        ),
        "ticket_status" => {
            if let Some(key) = body.and_then(status_key) {
                return keyed(
                    "notifications:ticketStatusTitle",
                    &[("subject", text(title)), ("status", NotificationParam::Key(key))],
                );
            }
            match legacy_status(title)
                .and_then(|(subject, status)| fr_status(status).and_then(status_key).map(|key| (subject, key)))
            {
                Some((subject, key)) => keyed(
                    "notifications:ticketStatusTitle",
                    &[("subject", text(subject)), ("status", NotificationParam::Key(key))],
                ),
                None => raw(title),
            }
        }
        "ticket_new" | "ticket_user_reply" | "ticket_user_closed" => {
            let key = match kind {
                "ticket_new" => "notifications:ticketNewTitle",
                "ticket_user_reply" => "notifications:ticketUserReplyTitle",
                _ => "notifications:ticketUserClosedTitle",
            };
            let (username, _) = parse_ticket_body(body);
            keyed(key, &[("username", text(&username)), ("subject", text(title))])
        }
        "music_playlist_shared" => keyed(
            "notifications:musicPlaylistSharedTitle",
            &[("name", text(body.unwrap_or(""))), ("playlist", text(title))],
        ),
        kind if is_family_notification_type(kind) => {
            keyed(&format!("family:notifications.{kind}"), &[("name", text(title))])
        }
        _ => raw(title),
    }
}

/// Ce que la ligne montre sous le titre.
pub fn body_of(kind: &str, body: Option<&str>) -> Option<String> {
    let body = body.filter(|body| !body.is_empty())?;
    match kind {
        "ticket_status" | "music_playlist_shared" => None,
        "ticket_new" | "ticket_user_reply" | "ticket_user_closed" => {
            Some(parse_ticket_body(Some(body)).1).filter(|excerpt| !excerpt.is_empty())
        }
        _ => Some(body.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    struct Row {
        r#type: String,
        title: String,
        body: Option<String>,
    }

    /// Le titre dit comme le `t` du test TypeScript : la clé, puis ses paramètres en JSON trié.
    fn said(title: &NotificationTitle) -> String {
        let Some(key) = &title.key else {
            return title.text.clone().unwrap_or_default();
        };
        if title.params.is_empty() {
            return key.clone();
        }
        let params: BTreeMap<&str, String> = title
            .params
            .iter()
            .map(|(name, param)| match param {
                NotificationParam::Text(value) => (*name, value.clone()),
                NotificationParam::Key(key) => (*name, (*key).to_owned()),
            })
            .collect();
        format!("{key}|{}", serde_json::to_string(&params).unwrap())
    }

    #[test]
    fn matches_the_typescript_rules_on_the_shared_cases() {
        let cases = parity::load::<Row, Value>("community/notification-text.cases.json");
        assert!(cases.len() >= 12, "le jeu de cas communs est trop mince");
        for case in cases {
            let row = &case.input;
            let got = json!({
                "title": said(&title_of(&row.r#type, &row.title, row.body.as_deref())),
                "body": body_of(&row.r#type, row.body.as_deref()),
            });
            parity::assert_same_json(&got, &case.expected, &case.name);
        }
    }
}
