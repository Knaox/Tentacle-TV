//! LA FICHE d'un profil de la famille : ce qui se règle d'ici (droits, âge, bibliothèques, code, photo),
//! puis ce qui se dit seulement. Le serveur a déjà rendu le contrôle parental à qui peut le régler.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::super::client::{
    FamilyLibraries, FamilyOverview, FamilyProfile, RightsSummaryLine, edited_summary_kinds, family_rights_summary,
    family_simple_editing, profile_actions,
};
use super::super::contract::FamilyProfileKind;
use super::super::gestures::{FamilyParentalChoices, FamilyRight, libraries_of, parental_options};
use super::super::parental::{GuestParentalControls, guest_parental_none};
use super::super::parental_age::{
    ParentalAgeChoice, ParentalAgeCurrent, ParentalAgeSlot, current_capped_by_ceiling, current_parental_age,
    parental_age_choices, parental_age_slots, parental_rating_names, with_parental_age,
};
use super::super::parental_libraries::{ParentalLibraryRow, parental_library_rows};
use super::super::server::call_route;
use super::FamilyPagePerson;
use super::server::{family_feature, overview_of, person_of};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Un interrupteur de la fiche.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyPersonRight {
    pub right: FamilyRight,
    pub on: bool,
    /// Il ne peut pas s'allumer maintenant ; `hint_key` dit pourquoi.
    pub blocked: bool,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label_key: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub hint_key: crate::wire::FixedStr,
}

/// Un palier d'âge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyAgeRow {
    /// Ce qu'on renvoie pour le choisir (`familySetAge`).
    pub key: String,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label_key: crate::wire::FixedStr,
    #[ts(type = "number | null")]
    pub age: Option<i64>,
    /// Une note posée ailleurs, hors palier : ses noms, et elle ne se choisit pas ici.
    pub names: Vec<String>,
    pub selected: bool,
    pub selectable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyAges {
    pub rows: Vec<FamilyAgeRow>,
    /// Le plafond du profil est plus strict : la clé qui le dit, et les notes qu'elle cite.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub ceiling_key: Option<crate::wire::FixedStr>,
    pub ceiling_names: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyPersonSheet {
    pub person: FamilyPagePerson,
    pub rights: Vec<FamilyPersonRight>,
    pub ages: Option<FamilyAges>,
    /// Une case par bibliothèque qu'il pourrait voir.
    pub libraries: Option<Vec<ParentalLibraryRow>>,
    /// Son code se règle d'ici ; vrai : il en a un.
    pub pin: Option<bool>,
    pub can_dress: bool,
    pub can_remove: bool,
    /// Ce qui se dit sans se régler ici (espace `familyRightsSummary`).
    pub summary: Vec<RightsSummaryLine>,
    /// Le reste se règle sur le bureau ou le web.
    pub more_elsewhere: bool,
}

impl FamilyPersonSheet {
    pub(super) fn of(person: FamilyPagePerson) -> Self {
        Self {
            person,
            rights: Vec::new(),
            ages: None,
            libraries: None,
            pin: None,
            can_dress: false,
            can_remove: false,
            summary: Vec::new(),
            more_elsewhere: false,
        }
    }
}

fn wanted(profile: &FamilyProfile) -> GuestParentalControls {
    profile.parental.clone().flatten().unwrap_or_else(guest_parental_none)
}

/// Les paliers d'âge d'un profil. Règle PURE.
pub(super) fn ages_of(profile: &FamilyProfile, options: &FamilyParentalChoices) -> Option<FamilyAges> {
    let ratings = &options.parental_ratings;
    if ratings.is_empty() {
        return None;
    }
    let controls = wanted(profile);
    let choices = parental_age_choices(ratings);
    let current = current_parental_age(&choices, &controls, ratings);
    let ceiling = profile.parental_ceiling.as_ref();
    let limit = ceiling.and_then(|ceiling| ceiling.max_parental_rating);
    let capped = limit.filter(|_| current_capped_by_ceiling(&choices, &current, limit));
    let selected = match &current {
        ParentalAgeCurrent::Choice { key } | ParentalAgeCurrent::Custom { key, .. } => key.clone(),
    };
    let rows = parental_age_slots(&choices, &current)
        .into_iter()
        .map(|slot| match slot {
            ParentalAgeSlot::Choice(ParentalAgeChoice::Age { key, age, .. }) => FamilyAgeRow {
                label_key: if age == 0 {
                    "parentalTv:age.allAges"
                } else {
                    "parentalTv:age.years"
                },
                age: Some(age),
                names: Vec::new(),
                selected: key == selected,
                selectable: true,
                key,
            },
            ParentalAgeSlot::Choice(ParentalAgeChoice::None { key, .. }) => FamilyAgeRow {
                label_key: "parentalTv:age.none",
                age: None,
                names: Vec::new(),
                selected: key == selected,
                selectable: true,
                key,
            },
            ParentalAgeSlot::Custom(custom) => {
                let (key, names) = match custom {
                    ParentalAgeCurrent::Custom { key, names, .. } => (key, names),
                    ParentalAgeCurrent::Choice { key } => (key, Vec::new()),
                };
                FamilyAgeRow {
                    label_key: "parentalTv:age.custom",
                    age: None,
                    names,
                    selected: key == selected,
                    selectable: false,
                    key,
                }
            }
        })
        .collect();
    Some(FamilyAges {
        rows,
        ceiling_key: capped.map(|_| match profile.kind {
            FamilyProfileKind::Guest => "parentalTv:age.ceilingGuest",
            _ => "parentalTv:age.ceilingMember",
        }),
        ceiling_names: capped
            .map(|score| {
                let sub_score = ceiling.and_then(|ceiling| ceiling.max_parental_sub_rating);
                parental_rating_names(ratings, score, sub_score)
            })
            .unwrap_or_default(),
    })
}

fn find<'a>(overview: &'a FamilyOverview, user_id: &str) -> Option<&'a FamilyProfile> {
    let family = overview.family.as_ref()?;
    family.profiles.iter().find(|profile| profile.user_id == user_id)
}

fn rights_of(profile: &FamilyProfile, editing: &super::super::client::FamilySimpleEditing) -> Vec<FamilyPersonRight> {
    let mut rights = Vec::new();
    if editing.request_titles {
        let held = profile.guest_rights;
        rights.push(FamilyPersonRight {
            right: FamilyRight::RequestTitles,
            on: held.is_some_and(|held| held.request_titles),
            blocked: false,
            label_key: "family:rights.requestTitles",
            hint_key: if held.is_some_and(|held| held.suspended == Some(true)) {
                "family:rights.requestTitlesSuspended"
            } else {
                "family:rights.requestTitlesHint"
            },
        });
    }
    if editing.create_guests {
        rights.push(FamilyPersonRight {
            right: FamilyRight::CreateGuests,
            on: profile.rights.is_some_and(|rights| rights.create_guests),
            blocked: false,
            label_key: "family:rights.createGuests",
            hint_key: "family:rights.createGuestsHint",
        });
    }
    if editing.parent {
        let on = profile.parent == Some(true);
        rights.push(FamilyPersonRight {
            right: FamilyRight::Parent,
            on,
            blocked: editing.parent_blocked && !on,
            label_key: "familyWeb:roles.parent",
            hint_key: if editing.parent_blocked && !on {
                "familyWeb:roles.parentBlocked"
            } else {
                "familyWeb:roles.parentHint"
            },
        });
    }
    rights
}

pub(super) async fn sheet(context: &CoreContext, user_id: &str) -> Result<Option<FamilyPersonSheet>, Refusal> {
    let Some((raw, overview)) = overview_of(context).await? else {
        return Ok(None);
    };
    let Some(profile) = find(&overview, user_id) else {
        return Ok(None);
    };
    let viewer = context.session.user_id();
    let feature = family_feature(context).await;
    let guest_requests = feature.and_then(|feature| feature.guest_requests);
    let capabilities: Vec<String> = context.capabilities.server().into_iter().map(str::to_owned).collect();
    let actions = profile_actions(&overview, profile, viewer.as_deref(), guest_requests);
    let editing = family_simple_editing(&overview, profile, viewer.as_deref(), &capabilities, guest_requests);
    // Les bibliothèques se lisent dès que ce compte peut régler ce profil, même pour les dire seulement.
    let reads_libraries = profile.parental.is_some() && context.capabilities.server_has("family.libraryLimits");
    let libraries = if reads_libraries {
        libraries_of(context, user_id).await.ok()
    } else {
        None
    };
    let ages = if editing.age {
        parental_options(context)
            .await
            .ok()
            .and_then(|options| ages_of(profile, &options))
    } else {
        None
    };
    let said = libraries.as_ref().map(|libraries| FamilyLibraries {
        available: libraries.available.clone(),
        allowed: libraries.allowed.clone(),
    });
    let summary = family_rights_summary(profile, said.as_ref(), feature.as_ref());
    let edited = edited_summary_kinds(&editing);
    let guest = profile.kind == FamilyProfileKind::Guest;
    let mut sheet = FamilyPersonSheet::of(person_of(context, &raw, &overview, profile));
    sheet.rights = rights_of(profile, &editing);
    sheet.ages = ages;
    sheet.libraries = libraries
        .filter(|_| editing.libraries)
        .map(|libraries| parental_library_rows(&libraries.available, libraries.allowed.as_deref()));
    sheet.pin = (guest && actions.pin).then_some(profile.has_pin == Some(true));
    // Mêmes droits que son code (`setGuestPhoto`).
    sheet.can_dress = guest && actions.pin && context.capabilities.server_has("family.guestPhotos");
    sheet.can_remove = actions.remove;
    sheet.more_elsewhere = if editing.any { true } else { summary.edit_elsewhere };
    sheet.summary = summary
        .lines
        .into_iter()
        .filter(|line| !edited.contains(&line.kind))
        .collect();
    Ok(Some(sheet))
}

/// Le palier choisi : seule la note change, ce qui est réglé ailleurs (non classés, étiquettes,
/// horaires) repart tel quel.
pub(super) async fn set_age(context: &CoreContext, user_id: &str, key: &str) -> Result<(), Refusal> {
    let missing = Refusal("family.not_found");
    let (_, overview) = overview_of(context).await?.ok_or(missing)?;
    let profile = find(&overview, user_id).ok_or(Refusal("family.not_found"))?;
    let options = parental_options(context).await?;
    let choice = parental_age_choices(&options.parental_ratings)
        .into_iter()
        .find(|choice| choice.key() == key)
        .ok_or(Refusal("family.invalid_input"))?;
    let body: Value = json!(with_parental_age(&wanted(profile), &choice));
    let route = if profile.kind == FamilyProfileKind::Guest {
        "setGuestParental"
    } else {
        "setMemberParental"
    };
    call_route(context, route, &[("userId", user_id)], &[], Some(&body)).await?;
    Ok(())
}
