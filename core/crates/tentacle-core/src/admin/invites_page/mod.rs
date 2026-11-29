//! ADMIN › INVITATIONS, la page (`AdminInvites.tsx`, `inviteFormat.ts`,
//! `inviteDraft.ts`) : les cartes rangées (actives d'abord, les plus récentes
//! en tête), les compteurs des filtres, ce que dit chaque carte (« Expire dans
//! 3 jours », « Créée il y a 2 heures par … », dates complètes en infobulle),
//! et la règle du brouillon de création (préréglages, saisie libre, bornes).

mod draft;
mod relative;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::invites::{InviteCard, InviteStatus, InvitesView};
use super::users_list::medium_date_time;
use crate::family::iso_date::js_date_parse;

pub use draft::{InviteCreated, InviteDraft, InviteDraftResult, invite_created, is_local_only_url, resolve_draft};
pub use relative::signed_relative;

pub const INVITE_MAX_USES_LIMIT: u32 = 100;
pub const INVITE_EXPIRY_HOURS_LIMIT: u32 = 720;
const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// Ce que dit une carte : une clé de l'espace `adminInvites` et ce qu'elle cite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInviteLine")]
pub struct InviteLine {
    pub key: String,
    pub when: Option<String>,
    pub name: Option<String>,
    /// La date complète (l'infobulle).
    pub title: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInviteRow")]
pub struct InviteRow {
    pub card: InviteCard,
    /// `null` : épuisée (son échéance ne dit plus rien).
    pub expiry: Option<InviteLine>,
    /// Expire dans moins d'un jour.
    pub soon: bool,
    pub created: InviteLine,
    /// Remplissage de la jauge (0 à 1).
    pub ratio: f64,
    /// L'infobulle de chaque compte inscrit (« Léa · inscription le 2 nov. 2026, 11:00 »), dans l'ordre de `card.usages`.
    pub used_on: Vec<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInvitesPage")]
pub struct InvitesPage {
    pub rows: Vec<InviteRow>,
    /// `all`, `active`, `expired`, `exhausted`.
    pub counts: Vec<(String, u32)>,
    pub link_base: String,
}

fn at(iso: Option<&str>) -> Option<i64> {
    iso.and_then(js_date_parse)
}

fn status_key(status: InviteStatus) -> &'static str {
    match status {
        InviteStatus::Active => "active",
        InviteStatus::Expired => "expired",
        InviteStatus::Exhausted => "exhausted",
    }
}

/// La page, d'après la liste lue (`invites_view`).
pub fn invites_page(view: InvitesView, now: i64, locale: &str, tz: i32) -> InvitesPage {
    let mut counts: Vec<(String, u32)> = ["all", "active", "expired", "exhausted"]
        .iter()
        .map(|k| ((*k).to_owned(), 0))
        .collect();
    counts[0].1 = view.invites.len() as u32;
    let mut rows: Vec<InviteRow> = view
        .invites
        .into_iter()
        .map(|card| {
            if let Some(slot) = counts.iter_mut().find(|(k, _)| k == status_key(card.status)) {
                slot.1 += 1;
            }
            let expires = at(card.expires_at.as_deref());
            let created = at(card.created_at.as_deref()).unwrap_or(now);
            let expiry = (card.status != InviteStatus::Exhausted).then(|| match expires {
                None => InviteLine {
                    key: "neverExpires".into(),
                    when: None,
                    name: None,
                    title: None,
                },
                Some(expiry) => {
                    let when = signed_relative(expiry, now, locale);
                    let key = match (expiry > now, when.is_some()) {
                        (true, true) => "expiresIn",
                        (true, false) => "expiresUnderMinute",
                        (false, true) => "expiredAgo",
                        (false, false) => "expiredJustNow",
                    };
                    InviteLine {
                        key: key.into(),
                        when,
                        name: None,
                        title: Some(medium_date_time(expiry, locale, tz)),
                    }
                }
            });
            let when = signed_relative(created.min(now), now, locale);
            let name = card.created_by.clone();
            let key = match (when.is_some(), name.is_some()) {
                (true, true) => "createdAgoBy",
                (true, false) => "createdAgo",
                (false, true) => "createdJustNowBy",
                (false, false) => "createdJustNow",
            };
            let used_on = card
                .usages
                .iter()
                .map(|u| at(u.used_at.as_deref()).map(|ms| medium_date_time(ms, locale, tz)))
                .collect();
            InviteRow {
                used_on,
                soon: card.status == InviteStatus::Active && expires.is_some_and(|e| e - now > 0 && e - now < DAY),
                ratio: if card.max_uses > 0 {
                    (card.current_uses as f64 / card.max_uses as f64).min(1.0)
                } else {
                    0.0
                },
                created: InviteLine {
                    key: key.into(),
                    when,
                    name,
                    title: Some(medium_date_time(created, locale, tz)),
                },
                expiry,
                card,
            }
        })
        .collect();
    // Actives d'abord, puis les plus récentes.
    rows.sort_by_key(|row| {
        (
            row.card.status != InviteStatus::Active,
            -at(row.card.created_at.as_deref()).unwrap_or(0),
        )
    });
    InvitesPage {
        rows,
        counts,
        link_base: view.link_base,
    }
}
