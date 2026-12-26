//! LES ENVOIS : la route du contrat avec un serveur, la famille gardée chez Jellyfin sans lui.

use serde_json::{Value, json};

use super::super::contract::FamilyMemberRights;
use super::super::direct::DirectFamilyIntent;
use super::super::iso_date::js_date_parse;
use super::super::parental_libraries::{ParentalLibrariesToggle, toggle_parental_library};
use super::super::profile_refusal::ProfileRefusal;
use super::super::protocol::{FamilyErrorBody, family_error_key};
use super::super::server::call_route;
use super::{
    FamilyGuestlistEntry, FamilyParentalChoices, FamilyProfileLibraries, FamilyRefusalWords, FamilyRight,
    REFUSAL_LAST_LIBRARY, REFUSAL_NOT_HERE,
};
use crate::accounts::ask_direct;
use crate::accounts::direct::DirectAccountsIntent;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

/// Les précisions du dernier refus : la porte n'en porte que le code.
#[derive(Default)]
struct LastRefusal(FamilyRefusalWords);

pub(in crate::family) fn note_refusal(context: &CoreContext, error: &FamilyErrorBody) {
    let until = error.retry_at.as_deref().or(error.locked_until.as_deref());
    let words = FamilyRefusalWords {
        key: family_error_key(&error.code),
        attempts_left: error.attempts_left.map(|left| left.max(0.0) as i64),
        until_ms: until.and_then(js_date_parse),
    };
    context.with_state(|last: &mut LastRefusal| last.0 = words);
}

pub(super) fn on_device(context: &CoreContext) -> bool {
    context.session.mode() == Some(SessionMode::Direct)
}

pub(super) async fn send(
    context: &CoreContext,
    name: &str,
    user_id: Option<&str>,
    body: Value,
) -> Result<Value, Refusal> {
    let params: Vec<(&str, &str)> = user_id.map(|id| ("userId", id)).into_iter().collect();
    let body = Some(body).filter(|body| !body.is_null());
    call_route(context, name, &params, &[], body.as_ref()).await
}

pub(super) async fn direct(context: &CoreContext, intent: DirectFamilyIntent) -> Result<(), Refusal> {
    super::super::direct::handle_direct_family(context, intent)
        .await
        .map(|_| ())
}

fn read<T: serde::de::DeserializeOwned + Default>(value: Value) -> T {
    serde_json::from_value(value).unwrap_or_default()
}

pub(in crate::family) async fn parental_options(context: &CoreContext) -> Result<FamilyParentalChoices, Refusal> {
    send(context, "parentalOptions", None, Value::Null).await.map(read)
}

pub(in crate::family) async fn libraries_of(
    context: &CoreContext,
    user_id: &str,
) -> Result<FamilyProfileLibraries, Refusal> {
    send(context, "profileLibraries", Some(user_id), Value::Null)
        .await
        .map(read)
}

pub(super) async fn candidates(context: &CoreContext, query: &str) -> Result<Vec<FamilyGuestlistEntry>, Refusal> {
    let query = query.trim();
    let asked: Vec<(&str, &str)> = (!query.is_empty()).then_some(("q", query)).into_iter().collect();
    let found = call_route(context, "candidates", &[], &asked, None).await?;
    let entries = found.as_array().cloned().unwrap_or_default();
    Ok(entries
        .iter()
        .filter_map(|entry| {
            let text = |key: &str| entry.get(key).and_then(Value::as_str);
            let user_id = text("userId").filter(|id| !id.is_empty())?.to_owned();
            let view = super::super::client::candidate_view(text("status"));
            Some(FamilyGuestlistEntry {
                name: text("name").unwrap_or_default().to_owned(),
                photo_url: super::super::page::photo_url(context, &user_id, text("imageTag")),
                invitable: view.invitable,
                note_key: view.note_key,
                user_id,
            })
        })
        .collect())
}

/// Son code PIN sans serveur : celui du compte ouvert, gardé chez Jellyfin et sur l'appareil.
pub(super) async fn own_pin_on_device(
    context: &CoreContext,
    next: Option<String>,
    current: Option<String>,
) -> Result<(), Refusal> {
    let state = ask_direct(context, DirectAccountsIntent::DirectState).await?;
    let account = state.picker.profiles.iter().find(|profile| profile.current);
    let account = account.ok_or(Refusal("no_session"))?.account.clone();
    let state = ask_direct(context, DirectAccountsIntent::DirectSetPin { account, next, current }).await?;
    let Some(refusal) = state.refusal else { return Ok(()) };
    let (code, attempts_left, locked_until) = match refusal {
        ProfileRefusal::PinInvalid { attempts_left } => ("family.pin_invalid", Some(attempts_left), None),
        ProfileRefusal::PinRequired => ("family.pin_required", None, None),
        ProfileRefusal::Locked { until } => ("family.pin_locked", None, until),
        _ => ("family.pin_format", None, None),
    };
    note_refusal(
        context,
        &FamilyErrorBody {
            code: code.to_owned(),
            message: String::new(),
            attempts_left,
            locked_until,
            retry_at: None,
            status: None,
            revoked: None,
        },
    );
    Err(Refusal(code))
}

pub(super) async fn set_right(
    context: &CoreContext,
    user_id: &str,
    right: FamilyRight,
    on: bool,
) -> Result<(), Refusal> {
    if on_device(context) {
        let (parent, rights) = match right {
            FamilyRight::Parent => (Some(on), None),
            FamilyRight::CreateGuests => (None, Some(FamilyMemberRights { create_guests: on })),
            FamilyRight::RequestTitles => return Err(Refusal(REFUSAL_NOT_HERE)),
        };
        let user_id = user_id.to_owned();
        return direct(
            context,
            DirectFamilyIntent::DirectFamilySetMember {
                user_id,
                parent,
                rights,
            },
        )
        .await;
    }
    let (route, body) = match right {
        FamilyRight::CreateGuests => ("setMemberRights", json!({ "createGuests": on })),
        FamilyRight::RequestTitles => ("setGuestRights", json!({ "requestTitles": on })),
        FamilyRight::Parent => ("setMemberRole", json!({ "parent": on })),
    };
    send(context, route, Some(user_id), body).await.map(|_| ())
}

pub(super) async fn toggle_library(context: &CoreContext, user_id: &str, library_id: &str) -> Result<(), Refusal> {
    let now = libraries_of(context, user_id).await?;
    match toggle_parental_library(&now.available, now.allowed.as_deref(), library_id) {
        ParentalLibrariesToggle::Last => Err(Refusal(REFUSAL_LAST_LIBRARY)),
        ParentalLibrariesToggle::Set { allowed } => {
            let body = json!({ "allowed": allowed });
            send(context, "setProfileLibraries", Some(user_id), body)
                .await
                .map(|_| ())
        }
    }
}

pub(super) fn last_refusal(context: &CoreContext) -> FamilyRefusalWords {
    context.read_state(|last: &LastRefusal| last.0.clone())
}
