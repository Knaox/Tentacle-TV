//! La fenêtre « Nouvelle invitation » : la règle du brouillon (`inviteDraft.ts`), puis
//! l'invitation créée et son lien (`InviteReady.tsx`, `inviteLink.ts`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{HOUR, INVITE_EXPIRY_HOURS_LIMIT, INVITE_MAX_USES_LIMIT};
use crate::admin::users_list::full_date_time;
use crate::family::iso_date::js_date_parse;

/// Le brouillon de la fenêtre « Nouvelle invitation ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInviteDraft")]
pub struct InviteDraft {
    /// Un préréglage, ou `null` : la saisie libre fait foi.
    pub uses: Option<u32>,
    pub custom_uses: String,
    /// Un préréglage (heures), ou `null`.
    pub expiry_hours: Option<u32>,
    pub custom_expiry: String,
    /// La saisie libre est en jours (sinon en heures).
    pub custom_in_days: bool,
}

/// Ce que le brouillon donne : la demande, ou ses erreurs (`range` ; `invalid`, `tooLong`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInviteDraftResult")]
pub struct InviteDraftResult {
    pub max_uses: Option<u32>,
    pub expires_in_hours: Option<u32>,
    pub uses_error: bool,
    pub expiry_error: Option<String>,
    /// L'échéance qui en résulte, écrite en entier (« dimanche 15 novembre 2026 à 17:30 »).
    pub deadline: Option<String>,
}

fn parse_count(text: &str) -> Option<u32> {
    let t = text.trim();
    (!t.is_empty() && t.len() <= 6 && t.chars().all(|c| c.is_ascii_digit()))
        .then(|| t.parse().ok())
        .flatten()
}

/// `resolveDraft`.
pub fn resolve_draft(draft: &InviteDraft, now: i64, locale: &str, tz: i32) -> InviteDraftResult {
    let uses = draft.uses.or_else(|| parse_count(&draft.custom_uses));
    let uses_error = !uses.is_some_and(|u| (1..=INVITE_MAX_USES_LIMIT).contains(&u));
    let hours = draft.expiry_hours.or_else(|| {
        parse_count(&draft.custom_expiry).map(|v| if draft.custom_in_days { v.saturating_mul(24) } else { v })
    });
    let expiry_error = match hours {
        None | Some(0) => Some("invalid".to_owned()),
        Some(h) if h > INVITE_EXPIRY_HOURS_LIMIT => Some("tooLong".to_owned()),
        Some(_) => None,
    };
    let ok = !uses_error && expiry_error.is_none();
    InviteDraftResult {
        max_uses: if ok { uses } else { None },
        expires_in_hours: if ok { hours } else { None },
        deadline: if ok {
            hours.map(|h| full_date_time(now + i64::from(h) * HOUR, locale, tz))
        } else {
            None
        },
        uses_error,
        expiry_error,
    }
}

/// L'invitation tout juste créée (`InviteReady.tsx`) : son lien, son échéance écrite en entier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInviteCreated")]
pub struct InviteCreated {
    pub id: String,
    pub url: String,
    pub max_uses: u32,
    pub deadline: Option<String>,
    /// Le lien ne vaut qu'à la maison (adresse privée, `localhost`) : la page le dit.
    pub local_only: bool,
}

/// Un lien que seul le réseau local sait ouvrir (`isLocalOnlyUrl`) : `localhost`, une adresse
/// privée (IPv4 ou IPv6), un suffixe local, ou un nom sans domaine (`http://nas:3000`).
pub fn is_local_only_url(url: &str) -> bool {
    let Some(rest) = url.split_once("://").map(|(_, r)| r) else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(v6) = authority.strip_prefix('[') {
        v6.split(']').next().unwrap_or("").to_ascii_lowercase()
    } else {
        authority.split(':').next().unwrap_or("").to_ascii_lowercase()
    };
    if host.is_empty() {
        return false;
    }
    const SUFFIXES: [&str; 5] = [".localhost", ".local", ".lan", ".home.arpa", ".internal"];
    if host == "localhost" || SUFFIXES.iter().any(|s| host.ends_with(s)) {
        return true;
    }
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() == 4
        && parts
            .iter()
            .all(|p| (1..=3).contains(&p.len()) && p.chars().all(|c| c.is_ascii_digit()))
    {
        let a: u32 = parts[0].parse().unwrap_or(0);
        let b: u32 = parts[1].parse().unwrap_or(0);
        return a == 10
            || a == 127
            || (a == 192 && b == 168)
            || (a == 172 && (16..=31).contains(&b))
            || (a == 169 && b == 254);
    }
    if host.contains(':') {
        return host == "::1" || host.starts_with("fc") || host.starts_with("fd") || host.starts_with("fe80");
    }
    !host.contains('.')
}

/// La réponse de `POST /api/invites` devenue ce que la fenêtre montre. Règle PURE.
pub fn invite_created(answer: &serde_json::Value, link_base: &str, locale: &str, tz: i32) -> Option<InviteCreated> {
    use serde_json::Value;
    let key = answer.get("key")?.as_str()?;
    let url = crate::admin::invites::build_invite_url(link_base, key);
    Some(InviteCreated {
        id: answer.get("id")?.as_str()?.to_owned(),
        max_uses: answer.get("maxUses").and_then(Value::as_u64).unwrap_or(1) as u32,
        deadline: answer
            .get("expiresAt")
            .and_then(Value::as_str)
            .and_then(js_date_parse)
            .map(|at| full_date_time(at, locale, tz)),
        local_only: is_local_only_url(&url),
        url,
    })
}
