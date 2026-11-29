//! Le RÉSUMÉ des droits d'un profil (ce qu'il peut, en mots) et l'ÉDITION
//! simple (TV, mobile). Pendants de `familyRightsSummary.ts` et
//! `familySimpleEditing.ts`. Les mots vivent dans l'espace i18n `family`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::actions::{profile_actions, session_manages};
use super::offers::profile_role_actions;
use super::types::{FamilyOverview, FamilyProfile};
use crate::family::contract::FamilyProfileKind;
use crate::family::parental_libraries::ParentalLibraryOption;
use crate::family::rules::fold_user_id;

/// Une ligne du résumé : son sujet, son ton (`allowed`, `limited`, `denied`,
/// `info`), sa clé i18n et ses variables.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RightsSummaryLine {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub tone: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "Record<string, string | number>")]
    pub params: Option<Map<String, Value>>,
}

fn line(kind: &'static str, tone: &'static str, key: &'static str) -> RightsSummaryLine {
    RightsSummaryLine {
        kind,
        tone,
        key,
        params: None,
    }
}

fn with_params(mut line: RightsSummaryLine, params: Vec<(&str, Value)>) -> RightsSummaryLine {
    line.params = Some(params.into_iter().map(|(key, value)| (key.to_owned(), value)).collect());
    line
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyRightsSummary {
    pub lines: Vec<RightsSummaryLine>,
    /// Quelque chose se règle : « le reste se règle sur le web ou le bureau ».
    pub edit_elsewhere: bool,
}

/// Les bibliothèques d'un profil (`FamilyLibrariesDto`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FamilyLibraries {
    pub available: Vec<ParentalLibraryOption>,
    pub allowed: Option<Vec<String>>,
}

/// Ce que le résumé lit de `features.family`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyFeature {
    pub guests: bool,
    #[serde(default)]
    #[ts(optional)]
    pub guest_requests: Option<bool>,
}

/// La note maximale qui vaut : la plus basse du contrôle voulu et du plafond.
pub fn effective_max_rating(wanted: Option<i64>, ceiling: Option<i64>) -> Option<i64> {
    [wanted, ceiling].into_iter().flatten().min()
}

fn libraries_line(libraries: &FamilyLibraries) -> RightsSummaryLine {
    let Some(allowed) = libraries.allowed.as_ref() else {
        return line("libraries", "allowed", "libraries.all");
    };
    let allowed: Vec<String> = allowed.iter().map(|id| fold_user_id(id)).collect();
    let names: Vec<&str> = libraries
        .available
        .iter()
        .filter(|library| allowed.contains(&fold_user_id(&library.id)))
        .map(|library| library.name.as_str())
        .collect();
    if names.is_empty() {
        return line("libraries", "denied", "libraries.none");
    }
    if names.len() >= libraries.available.len() {
        return line("libraries", "allowed", "libraries.all");
    }
    let key = if names.len() == 1 {
        "libraries.one"
    } else {
        "libraries.some"
    };
    with_params(
        line("libraries", "limited", key),
        vec![
            ("count", names.len().into()),
            ("total", libraries.available.len().into()),
            ("names", names.join(", ").into()),
        ],
    )
}

/// Le nombre de valeurs distinctes de deux listes (`new Set([...a, ...b]).size`).
fn distinct(a: &[String], b: &[String]) -> usize {
    let mut seen: Vec<&String> = Vec::new();
    for value in a.iter().chain(b) {
        if !seen.contains(&value) {
            seen.push(value);
        }
    }
    seen.len()
}

fn parental_lines(profile: &FamilyProfile) -> Vec<RightsSummaryLine> {
    let Some(wanted) = profile.parental.as_ref() else {
        return Vec::new();
    };
    let wanted = wanted.as_ref();
    let ceiling = profile.parental_ceiling.as_ref();
    let max = effective_max_rating(
        wanted.and_then(|w| w.max_parental_rating),
        ceiling.and_then(|c| c.max_parental_rating),
    );
    let mut lines = vec![match max {
        None => line("age", "allowed", "age.none"),
        Some(max) if max <= 0 => line("age", "limited", "age.allAudiences"),
        Some(max) => with_params(line("age", "limited", "age.upTo"), vec![("age", max.into())]),
    }];
    let none: Vec<String> = Vec::new();
    let unrated = distinct(
        wanted.map_or(&none, |w| &w.block_unrated_items),
        ceiling.map_or(&none, |c| &c.block_unrated_items),
    );
    if unrated > 0 {
        lines.push(line("unrated", "limited", "unrated"));
    }
    let tags = distinct(
        wanted.map_or(&none, |w| &w.blocked_tags),
        ceiling.map_or(&none, |c| &c.blocked_tags),
    );
    if tags > 0 {
        lines.push(with_params(
            line("tags", "limited", "tags"),
            vec![("count", tags.into())],
        ));
    }
    let scheduled = wanted.is_some_and(|w| !w.access_schedules.is_empty())
        || ceiling.is_some_and(|c| !c.access_schedules.is_empty());
    if scheduled {
        lines.push(line("schedule", "limited", "schedule"));
    }
    lines
}

fn guest_lines(profile: &FamilyProfile, family: Option<&FamilyFeature>) -> Vec<RightsSummaryLine> {
    let rights = profile.guest_rights;
    let request = if rights.is_some_and(|rights| rights.suspended == Some(true)) {
        line("requestTitles", "denied", "requestTitles.suspended")
    } else if rights.is_some_and(|rights| rights.request_titles) {
        line("requestTitles", "allowed", "requestTitles.on")
    } else {
        line("requestTitles", "denied", "requestTitles.off")
    };
    let hidden = family.is_some_and(|family| family.guest_requests != Some(true));
    let mut lines: Vec<RightsSummaryLine> = if hidden { Vec::new() } else { vec![request] };
    lines.push(line("watchTogether", "denied", "watchTogether.guest"));
    lines.push(line("offline", "denied", "offline.guest"));
    lines
}

fn member_lines(profile: &FamilyProfile, family: Option<&FamilyFeature>) -> Vec<RightsSummaryLine> {
    let mut lines = Vec::new();
    if profile.parent == Some(true) {
        lines.push(line("parent", "allowed", "parent"));
    }
    if let Some(rights) = profile.rights.filter(|_| family.is_none_or(|family| family.guests)) {
        lines.push(if rights.create_guests {
            line("createGuests", "allowed", "createGuests.on")
        } else {
            line("createGuests", "denied", "createGuests.off")
        });
    }
    lines.push(line("account", "info", "account"));
    lines
}

/// Le résumé des droits d'un profil ; le propriétaire n'en a pas (il peut tout).
pub fn family_rights_summary(
    profile: &FamilyProfile,
    libraries: Option<&FamilyLibraries>,
    family: Option<&FamilyFeature>,
) -> FamilyRightsSummary {
    if profile.kind == FamilyProfileKind::Owner {
        return FamilyRightsSummary {
            lines: Vec::new(),
            edit_elsewhere: false,
        };
    }
    let mut lines: Vec<RightsSummaryLine> = libraries.map(libraries_line).into_iter().collect();
    lines.extend(parental_lines(profile));
    lines.extend(if profile.kind == FamilyProfileKind::Guest {
        guest_lines(profile, family)
    } else {
        member_lines(profile, family)
    });
    FamilyRightsSummary {
        edit_elsewhere: lines.iter().any(|line| line.tone != "info"),
        lines,
    }
}

/// Ce qui se règle SIMPLEMENT (TV, mobile) pour un profil.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilySimpleEditing {
    pub request_titles: bool,
    pub create_guests: bool,
    pub parent: bool,
    pub parent_blocked: bool,
    pub age: bool,
    pub libraries: bool,
    pub any: bool,
    pub more_elsewhere: bool,
}

/// `capabilities` : les capacités que le serveur déclare.
pub fn family_simple_editing(
    overview: &FamilyOverview,
    profile: &FamilyProfile,
    viewer_user_id: Option<&str>,
    capabilities: &[String],
    guest_requests: Option<bool>,
) -> FamilySimpleEditing {
    if profile.kind == FamilyProfileKind::Owner || !session_manages(&overview.account) {
        return FamilySimpleEditing::default();
    }
    let actions = profile_actions(overview, profile, viewer_user_id, guest_requests);
    let roles = profile_role_actions(overview, profile, viewer_user_id);
    let guest = profile.kind == FamilyProfileKind::Guest;
    let regulable = profile.parental.is_some() && (guest || roles.member_parental);
    let has = |capability: &str| capabilities.iter().any(|known| known == capability);
    let age = regulable
        && has(if guest {
            "family.parentalControls"
        } else {
            "family.memberParental"
        });
    let libraries = regulable && has("family.libraryLimits");
    let (request_titles, create_guests) = (
        actions.right == Some("requestTitles"),
        actions.right == Some("createGuests"),
    );
    FamilySimpleEditing {
        request_titles,
        create_guests,
        parent: roles.role,
        parent_blocked: roles.role_blocked_by_parental,
        age,
        libraries,
        any: request_titles || create_guests || roles.role || age || libraries,
        more_elsewhere: age,
    }
}

/// Les lignes du résumé que l'édition simple remplace par un réglage.
pub fn edited_summary_kinds(editing: &FamilySimpleEditing) -> Vec<&'static str> {
    [
        (editing.request_titles, "requestTitles"),
        (editing.create_guests, "createGuests"),
        (editing.parent, "parent"),
        (editing.age, "age"),
        (editing.libraries, "libraries"),
    ]
    .into_iter()
    .filter_map(|(on, kind)| on.then_some(kind))
    .collect()
}
