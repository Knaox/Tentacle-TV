//! Les gestes du COMPTE de l'assistant : se connecter à un Jellyfin déjà
//! configuré (`connect`), créer l'administrateur d'un Jellyfin neuf
//! (`initialize`), revérifier le compte après un rechargement (`verify`).
//!
//! Le cœur compose le corps (l'adresse du Jellyfin choisi, la langue et le
//! pays retenus, la culture d'interface de Jellyfin), garde les identifiants
//! en MÉMOIRE (jamais stockés, jamais rendus), relit le contexte et avance :
//! l'écran n'envoie que ce que l'administrateur a tapé.

use serde_json::{Value, json};

use super::api::{SetupCall, call, read_context};
use super::model::ui_culture_of;
use super::wizard::{WizardAction, WizardPatch, wizard_reduce};
use super::{SetupMemory, current, keep};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Le geste : `connect`, `initialize` ou `verify`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountGesture {
    Connect,
    Initialize,
    Verify,
}

fn body(context: &CoreContext, gesture: AccountGesture, username: &str, password: &str) -> Result<Value, Refusal> {
    let state = current(context);
    let url = state
        .data
        .context
        .as_ref()
        .and_then(|c| c.pointer("/flow/selection/url"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(match gesture {
        AccountGesture::Verify => json!({ "username": username, "password": password }),
        AccountGesture::Connect => {
            json!({ "url": url.ok_or(Refusal("step_refused"))?, "username": username, "password": password })
        }
        AccountGesture::Initialize => {
            let locale = &state.data.locale;
            json!({
                "url": url.ok_or(Refusal("step_refused"))?, "username": username, "password": password,
                "uiCulture": ui_culture_of(&locale.language),
                "metadataCountry": locale.country, "metadataLanguage": locale.language,
            })
        }
    })
}

fn apply(context: &CoreContext, action: WizardAction) {
    let next = wizard_reduce(&current(context), action);
    keep(context, next);
}

/// Mène le geste, puis : identifiants en mémoire, contexte relu, écran suivant.
pub async fn account(
    context: &CoreContext,
    gesture: AccountGesture,
    username: String,
    password: String,
) -> Result<(), Refusal> {
    let path = match gesture {
        AccountGesture::Connect => "/jellyfin/connect",
        AccountGesture::Initialize => "/jellyfin/initialize",
        AccountGesture::Verify => "/jellyfin/verify",
    };
    let body = body(context, gesture, &username, &password)?;
    let link = context.read_state(|memory: &SetupMemory| memory.link.clone());
    call(context, &link, SetupCall::post(path, Some(&body))).await?;
    let server = read_context(context, &link).await?;
    let patch = json!({ "credentials": { "username": username, "password": password }, "context": server });
    let patch: WizardPatch = serde_json::from_value(patch).map_err(|_| Refusal("internal"))?;
    apply(context, WizardAction::Patch { data: Box::new(patch) });
    apply(context, WizardAction::Next);
    Ok(())
}
