//! Les invitations vues par un client : le candidat qu'on peut inviter,
//! l'affiche à montrer, et le dégradé d'une couleur de profil. Suite de
//! `familyClient.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::actions::viewer_of;
use super::types::IncomingInvitation;
use crate::family::iso_date::js_date_parse;

/// Un candidat à l'invitation : s'invite-t-il, et la note qui dit pourquoi non.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CandidateView {
    pub invitable: bool,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub note_key: Option<crate::wire::FixedStr>,
}

pub fn candidate_view(status: Option<&str>) -> CandidateView {
    let (invitable, note_key) = match status {
        None | Some("available") => (true, None),
        Some("in_family") => (false, Some("family:candidates.inFamily")),
        Some("invited") => (false, Some("family:candidates.invited")),
        Some(_) => (false, None),
    };
    CandidateView { invitable, note_key }
}

fn after(date: &str, now: i64) -> Option<bool> {
    js_date_parse(date).map(|at| at > now)
}

/// L'affiche d'invitation à montrer : celle demandée (la cloche) si elle vaut
/// encore ; sinon la plus ancienne qui n'est ni fermée ici, ni expirée, ni
/// remise à plus tard.
pub fn pick_poster_invitation<'a>(
    incoming: &'a [IncomingInvitation],
    now: i64,
    dismissed: &[String],
    requested_id: Option<&str>,
) -> Option<&'a IncomingInvitation> {
    let requested = viewer_of(requested_id).and_then(|id| incoming.iter().find(|invitation| invitation.id == id));
    if let Some(requested) = requested.filter(|invitation| after(&invitation.expires_at, now) == Some(true)) {
        return Some(requested);
    }
    let eligible = |invitation: &&IncomingInvitation| {
        !dismissed.contains(&invitation.id)
            // Une date illisible n'est pas « expirée » (`NaN <= now` est faux).
            && after(&invitation.expires_at, now) != Some(false)
            && invitation.snoozed_until.as_deref().is_none_or(|until| after(until, now) == Some(false))
    };
    let mut candidates: Vec<&IncomingInvitation> = incoming.iter().filter(eligible).collect();
    candidates.sort_by(
        |a, b| match (js_date_parse(&a.created_at), js_date_parse(&b.created_at)) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => std::cmp::Ordering::Equal,
        },
    );
    candidates.first().copied()
}

/// L'invitation qu'une notification de la cloche demande d'afficher.
pub fn family_poster_request_of<'a>(kind: &str, ref_id: Option<&'a str>) -> Option<&'a str> {
    viewer_of(ref_id).filter(|_| kind == "family_invite")
}

/// Les deux arrêts du dégradé d'une couleur de profil ; inconnue : violet.
pub fn profile_color_stops(color: &str) -> [&'static str; 2] {
    match color {
        "pink" => ["#be185d", "#db2777"],
        "blue" => ["#1d4ed8", "#2563eb"],
        "teal" => ["#0f766e", "#0d9488"],
        "green" => ["#15803d", "#16a34a"],
        "amber" => ["#a16207", "#b45309"],
        "orange" => ["#c2410c", "#ea580c"],
        "red" => ["#b91c1c", "#dc2626"],
        _ => ["#6d28d9", "#7c3aed"],
    }
}
