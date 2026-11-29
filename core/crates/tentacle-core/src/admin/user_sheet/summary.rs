//! Les règles PURES de la fiche des droits d'un compte — portage de
//! `apps/web/src/components/admin/users/rights/rightsModel.ts` (gelé : règles
//! transcrites, tests transcrits) et des trois fonctions de
//! `parental/parentalModel.ts` qu'elle lit (`ratingChoices`, `currentRating`,
//! `ratingLabel`). Les droits sont lus tels que le serveur les rend
//! (`UserRights`, clés camelCase) : le serveur revérifie tout.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::accounts::user_rights::UserRightsRating;
use crate::family::parental::{AccessScheduleDto, guest_schedule_never};

/// Les droits de « Gestion », dans l'ordre de la rubrique.
pub const MANAGEMENT_FLAGS: [&str; 2] = ["enableContentDeletion", "enablePublicSharing"];

/// Un fragment du résumé : une clé de l'espace `userRights` et ses valeurs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminRightsSummaryPart")]
pub struct SummaryPart {
    pub key: String,
    /// Les valeurs à poser (`{{count}}`, `{{mbps}}`…), dans l'ordre.
    pub values: Vec<(String, String)>,
}

fn part(key: &str) -> SummaryPart {
    SummaryPart {
        key: key.to_owned(),
        values: Vec::new(),
    }
}

fn part_with(key: &str, values: &[(&str, String)]) -> SummaryPart {
    SummaryPart {
        key: key.to_owned(),
        values: values
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.clone()))
            .collect(),
    }
}

fn flag(rights: &Value, key: &str) -> bool {
    rights.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn number(rights: &Value, key: &str) -> Option<f64> {
    rights.get(key).and_then(Value::as_f64)
}

fn count(rights: &Value, key: &str) -> usize {
    rights.get(key).and_then(Value::as_array).map_or(0, Vec::len)
}

/// Un nombre comme JavaScript l'écrit (`2.5`, `3`).
fn js_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

/// Bits par seconde → Mbit/s affichés, au dixième (0 : sans limite).
pub fn mbps_from_bits(bits: f64) -> f64 {
    if bits > 0.0 {
        (bits / 100_000.0).round() / 10.0
    } else {
        0.0
    }
}

/// Mbit/s → bits par seconde.
pub fn bits_from_mbps(mbps: f64) -> f64 {
    (mbps * 1_000_000.0).round()
}

/// Les plages qui ne s'ouvrent jamais (« Jamais ») ?
pub fn is_never_schedule(list: &[AccessScheduleDto]) -> bool {
    let never = guest_schedule_never();
    !list.is_empty() && list.iter().all(|schedule| never.contains(schedule))
}

/// La note maximale posée, en noms (« 12/PG-13 +2 ») ; `None` : aucune, ou inconnue de la table.
pub fn rating_name(ratings: &[UserRightsRating], score: Option<f64>, sub_score: Option<f64>) -> Option<String> {
    let score = score?;
    let mut names: Vec<&str> = Vec::new();
    for rating in ratings {
        if rating.score == score && rating.sub_score == sub_score && !names.contains(&rating.name.as_str()) {
            names.push(&rating.name);
        }
    }
    match names.len() {
        0 => None,
        1 | 2 => Some(names.join("/")),
        n => Some(format!("{} +{}", names[..2].join("/"), n - 2)),
    }
}

/// Une restriction de contenu est-elle posée (même règle que le serveur) ?
pub fn has_parental_restriction(rights: &Value) -> bool {
    !rights.get("maxParentalRating").is_none_or(Value::is_null)
        || count(rights, "blockedTags") > 0
        || count(rights, "allowedTags") > 0
        || count(rights, "blockUnratedItems") > 0
}

/// Le résumé d'une rubrique en une ligne (lu fiche repliée).
pub fn group_summary(group: &str, rights: &Value, library_count: usize, rating: Option<&str>) -> Vec<SummaryPart> {
    match group {
        "account" => {
            let mut parts = Vec::new();
            if flag(rights, "isDisabled") {
                parts.push(part("summary.disabled"));
            }
            parts.push(part(if flag(rights, "isAdministrator") {
                "summary.admin"
            } else {
                "summary.standard"
            }));
            if !flag(rights, "enableRemoteAccess") {
                parts.push(part("summary.localOnly"));
            }
            parts
        }
        "libraries" => vec![if flag(rights, "enableAllFolders") {
            part("summary.allLibraries")
        } else {
            part_with(
                "summary.someLibraries",
                &[
                    ("count", count(rights, "enabledFolders").to_string()),
                    ("total", library_count.to_string()),
                ],
            )
        }],
        "parental" => parental_summary(rights, rating),
        "playback" => playback_summary(rights),
        "offline" => vec![if !flag(rights, "enableContentDownloading") {
            part("summary.noDownload")
        } else if flag(rights, "enableMediaConversion") {
            part("summary.downloadAndLight")
        } else {
            part("summary.download")
        }],
        "management" => {
            let on = MANAGEMENT_FLAGS.iter().filter(|key| flag(rights, key)).count();
            vec![if on > 0 {
                part_with("summary.managementCount", &[("count", on.to_string())])
            } else {
                part("summary.managementNone")
            }]
        }
        _ => Vec::new(),
    }
}

fn parental_summary(rights: &Value, rating: Option<&str>) -> Vec<SummaryPart> {
    let mut parts = Vec::new();
    if let Some(score) = number(rights, "maxParentalRating") {
        parts.push(match rating {
            Some(name) => part_with("summary.ratingMax", &[("rating", name.to_owned())]),
            None => part_with("summary.ratingMaxScore", &[("score", js_number(score))]),
        });
    }
    for (key, field) in [
        ("summary.unrated", "blockUnratedItems"),
        ("summary.allowedTags", "allowedTags"),
        ("summary.blockedTags", "blockedTags"),
    ] {
        let n = count(rights, field);
        if n > 0 {
            parts.push(part_with(key, &[("count", n.to_string())]));
        }
    }
    let schedules: Vec<AccessScheduleDto> = rights
        .get("accessSchedules")
        .and_then(|list| serde_json::from_value(list.clone()).ok())
        .unwrap_or_default();
    if is_never_schedule(&schedules) {
        parts.push(part("summary.scheduleNever"));
    } else if !schedules.is_empty() {
        parts.push(part_with(
            "summary.schedules",
            &[("count", schedules.len().to_string())],
        ));
    }
    if parts.is_empty() {
        parts.push(part("summary.noParental"));
    }
    parts
}

fn playback_summary(rights: &Value) -> Vec<SummaryPart> {
    if !flag(rights, "enableMediaPlayback") {
        return vec![part("summary.noPlayback")];
    }
    let mut parts = Vec::new();
    if !flag(rights, "enableVideoPlaybackTranscoding") {
        parts.push(part("summary.noVideoTranscode"));
    }
    if flag(rights, "forceRemoteSourceTranscoding") {
        parts.push(part("summary.forceTranscode"));
    }
    let bits = number(rights, "remoteClientBitrateLimit").unwrap_or(0.0);
    if bits > 0.0 {
        parts.push(part_with(
            "summary.bitrate",
            &[("mbps", js_number(mbps_from_bits(bits)))],
        ));
    }
    match rights.get("syncPlayAccess").and_then(Value::as_str) {
        Some("None") => parts.push(part("summary.noSyncPlay")),
        Some("JoinGroups") => parts.push(part("summary.syncPlayJoinOnly")),
        _ => {}
    }
    if parts.is_empty() {
        parts.push(part("summary.playbackFull"));
    }
    parts
}

/// Ce qu'un administrateur ne se fait pas à lui-même : se retirer
/// l'administration, se désactiver. La fiche ne l'offre pas d'avance.
pub fn locked_for_self(field: &str, is_self: bool, rights: &Value) -> bool {
    is_self
        && match field {
            "isAdministrator" => flag(rights, "isAdministrator"),
            "isDisabled" => !flag(rights, "isDisabled"),
            _ => false,
        }
}

/// Les gestes qui demandent une confirmation : ils changent qui entre et ce qu'il peut tout faire.
pub fn needs_confirmation(field: &str, next: &Value) -> bool {
    matches!(field, "isAdministrator" | "isDisabled") && next == &Value::Bool(true)
}

/// La clé du refus, dans l'espace `userRights` ; un refus inconnu dit seulement l'échec.
pub fn refusal_key(code: Option<&str>, fields: &[String]) -> String {
    match code {
        Some("self_lockout") if fields.iter().any(|field| field == "accessSchedules") => {
            "refusal.self_lockout_schedule".to_owned()
        }
        Some(code) => format!("refusal.{code}"),
        None => "refusal.unknown".to_owned(),
    }
}
