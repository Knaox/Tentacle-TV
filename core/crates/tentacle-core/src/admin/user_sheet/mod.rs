//! ADMIN › UTILISATEURS › FICHE D'UN COMPTE — ses droits tels que sa
//! politique Jellyfin les tient (`/api/admin/users/:id/rights`, serveur qui
//! déclare `admin.userRights`), résumés par rubrique, et l'écriture d'un
//! correctif : rien n'est gardé par Tentacle, la fiche montre l'état RELU.
//! Pendant de `UserRightsPanel.tsx` et `useRightsWriter.ts` (gelés).

pub mod family_group;
pub mod octave_group;
pub mod summary;
#[cfg(test)]
mod tests;
mod types;

use serde_json::{Map, Value};

use crate::accounts::user_rights::{USER_RIGHTS_GROUPS, UserRightsOptions, normalize_jellyfin_id};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::text::encode_uri_component;
use summary::{group_summary, locked_for_self, needs_confirmation, rating_name, refusal_key};
pub use types::{NamedLibrary, RatingChoice, RightsGroupView, RightsRefusal, RightsWrite, UserSheetView};

const OPTIONS_PATH: &str = "/api/admin/users/rights/options";

/// Une route d'administration, réponse et refus lus tous deux en JSON.
pub(crate) async fn exchange(
    context: &CoreContext,
    method: HttpMethod,
    path: &str,
    body: Option<&Value>,
) -> Result<(u16, Value), Refusal> {
    let server = context.tentacle()?;
    let mut request = server.request(method, path, &[]);
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|_| Refusal("network_error"))?;
    let value = response.json::<Value>().unwrap_or(Value::Null);
    Ok((response.status, value))
}

fn rights_path(user_id: &str) -> String {
    format!("/api/admin/users/{}/rights", encode_uri_component(user_id))
}

fn is_self(context: &CoreContext, user_id: &str) -> bool {
    context
        .session
        .user_id()
        .is_some_and(|me| normalize_jellyfin_id(&me) == normalize_jellyfin_id(user_id))
}

fn refusal_of(status: u16, body: &Value) -> RightsRefusal {
    let code = body.get("error").and_then(Value::as_str).filter(|_| status >= 400);
    let fields: Vec<String> = body
        .get("fields")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    RightsRefusal {
        key: refusal_key(code, &fields),
        fields,
    }
}

/// Habille des droits relus avec ce que Jellyfin propose ; `context` : les rubriques que le serveur sait tenir.
fn build_sheet(context: &CoreContext, rights: Value, options: Option<&UserRightsOptions>, me: bool) -> UserSheetView {
    let has = |capability: &str| context.capabilities.server_has(capability);
    let ratings = options.map(|o| o.parental_ratings.as_slice()).unwrap_or_default();
    let score = rights.get("maxParentalRating").and_then(Value::as_f64);
    let sub = rights.get("maxParentalSubRating").and_then(Value::as_f64);
    let current = rating_name(ratings, score, sub);
    let library_count = options.map_or(0, |o| o.libraries.len());
    let groups = USER_RIGHTS_GROUPS
        .iter()
        .map(|group| RightsGroupView {
            id: group,
            summary: group_summary(group, &rights, library_count, current.as_deref()),
        })
        .collect();
    let mut choices: Vec<RatingChoice> = Vec::new();
    for rating in ratings {
        match choices
            .iter_mut()
            .find(|c| c.score == rating.score && c.sub_score == rating.sub_score)
        {
            Some(choice) if !choice.label.split('/').any(|name| name == rating.name) => {
                choice.label = format!("{}/{}", choice.label, rating.name);
            }
            Some(_) => {}
            None => choices.push(RatingChoice {
                score: rating.score,
                sub_score: rating.sub_score,
                label: rating.name.clone(),
            }),
        }
    }
    choices.sort_by(|a, b| {
        a.score
            .total_cmp(&b.score)
            .then(a.sub_score.unwrap_or(-1.0).total_cmp(&b.sub_score.unwrap_or(-1.0)))
    });
    let locked = ["isAdministrator", "isDisabled"]
        .into_iter()
        .filter(|field| locked_for_self(field, me, &rights))
        .collect();
    UserSheetView {
        load_refusal: None,
        options_failed: options.is_none(),
        groups,
        libraries: options
            .map(|o| {
                o.libraries
                    .iter()
                    .map(|l| NamedLibrary {
                        id: l.id.clone(),
                        name: l.name.clone(),
                        collection_type: l.collection_type.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        ratings: choices,
        unrated_types: options.map(|o| o.unrated_item_types.clone()).unwrap_or_default(),
        known_tags: options.map(|o| o.known_tags.clone()).unwrap_or_default(),
        locked,
        is_self: me,
        supported: true,
        family_rights: has("family.creationRights"),
        guest_requests_admin: has("family.guestRequestsAdmin"),
        octave_rights: has("octave.rights"),
        schedule_never: rights
            .get("accessSchedules")
            .and_then(|list| {
                serde_json::from_value::<Vec<crate::family::parental::AccessScheduleDto>>(list.clone()).ok()
            })
            .is_some_and(|list| summary::is_never_schedule(&list)),
        rights: Some(rights),
    }
}

async fn read_options(context: &CoreContext) -> Option<UserRightsOptions> {
    match exchange(context, HttpMethod::Get, OPTIONS_PATH, None).await {
        Ok((200..=299, value)) => serde_json::from_value(value).ok(),
        _ => None,
    }
}

fn unreadable(key: String, me: bool) -> UserSheetView {
    UserSheetView {
        rights: None,
        load_refusal: Some(key),
        options_failed: false,
        groups: Vec::new(),
        libraries: Vec::new(),
        ratings: Vec::new(),
        unrated_types: Vec::new(),
        known_tags: Vec::new(),
        locked: Vec::new(),
        is_self: me,
        supported: true,
        family_rights: false,
        guest_requests_admin: false,
        octave_rights: false,
        schedule_never: false,
    }
}

/// `admin.userSheet` — les droits d'un compte, relus.
pub async fn read_user_sheet(context: &CoreContext, user_id: &str) -> Result<UserSheetView, Refusal> {
    let me = is_self(context, user_id);
    if !context.capabilities.server_has("admin.userRights") {
        return Ok(UserSheetView {
            supported: false,
            ..unreadable(String::new(), me)
        });
    }
    let (status, body) = exchange(context, HttpMethod::Get, &rights_path(user_id), None).await?;
    let Some(rights) = body.get("rights").cloned().filter(|_| (200..300).contains(&status)) else {
        let key = if body.get("error").is_some() {
            refusal_of(status, &body).key
        } else {
            "loadError".to_owned()
        };
        return Ok(unreadable(key, me));
    };
    let options = read_options(context).await;
    Ok(build_sheet(context, rights, options.as_ref(), me))
}

/// `admin.userRightsWrite` — un correctif ; d'abord la confirmation s'il engage.
pub async fn write_user_rights(
    context: &CoreContext,
    user_id: &str,
    patch: &Map<String, Value>,
    confirmed: bool,
) -> Result<RightsWrite, Refusal> {
    if !confirmed && let Some((field, _)) = patch.iter().find(|(field, next)| needs_confirmation(field, next)) {
        return Ok(RightsWrite {
            confirm: Some(field.clone()),
            refusal: None,
            sheet: None,
        });
    }
    let body = Value::Object(patch.clone());
    let (status, answer) = exchange(context, HttpMethod::Patch, &rights_path(user_id), Some(&body)).await?;
    let me = is_self(context, user_id);
    match answer.get("rights").cloned().filter(|_| (200..300).contains(&status)) {
        Some(rights) => {
            let options = read_options(context).await;
            Ok(RightsWrite {
                confirm: None,
                refusal: None,
                sheet: Some(build_sheet(context, rights, options.as_ref(), me)),
            })
        }
        None => {
            let mut refusal = refusal_of(status, &answer);
            if refusal.fields.is_empty() {
                refusal.fields = patch.keys().cloned().collect();
            }
            Ok(RightsWrite {
                confirm: None,
                refusal: Some(refusal),
                sheet: None,
            })
        }
    }
}
