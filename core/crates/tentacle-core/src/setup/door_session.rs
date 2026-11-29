//! La SESSION de l'assistant auprès du serveur : l'ouvrir (réseau local ou
//! code), relire le contexte et reprendre où en est le serveur ; et les petits
//! gestes communs des intentions (`door_server`) sur l'état en mémoire.

use serde_json::{Value, json};

use super::api::{SetupCall, SetupLink, call, read_context};
use super::model::{ContextRead, resume_step};
use super::view::{WizardView, wizard_view};
use super::wizard::{WizardAction, WizardPatch, WizardState, wizard_reduce};
use super::{current, keep};
use crate::context::CoreContext;
use crate::door::Refusal;

pub(super) fn link(context: &CoreContext) -> SetupLink {
    context.read_state(|memory: &super::SetupMemory| memory.link.clone())
}

pub(super) fn set_link(context: &CoreContext, change: impl FnOnce(&mut SetupLink)) {
    context.with_state(|memory: &mut super::SetupMemory| change(&mut memory.link));
}

pub(super) fn apply(context: &CoreContext, action: WizardAction) -> WizardState {
    let next = wizard_reduce(&current(context), action);
    keep(context, next.clone());
    next
}

pub(super) fn patch(context: &CoreContext, data: Value) {
    if let Ok(data) = serde_json::from_value::<WizardPatch>(data) {
        apply(context, WizardAction::Patch { data: Box::new(data) });
    }
}

pub(super) fn view(context: &CoreContext, language: Option<&str>) -> WizardView {
    wizard_view(&current(context), language.unwrap_or("en"))
}

/// La session ouverte : relire le contexte, puis l'écran où reprendre.
pub(super) async fn enter(context: &CoreContext, needs_code: bool) -> Result<(), Refusal> {
    let server = read_context(context, &link(context)).await?;
    let step = ContextRead::parse(&server).map(|read| resume_step(&read, false));
    patch(context, json!({ "needsCode": needs_code }));
    if let Some(step) = step {
        apply(context, WizardAction::Enter { context: server, step });
    }
    Ok(())
}

pub(super) async fn open(
    context: &CoreContext,
    path: &str,
    body: Option<Value>,
    via: &'static str,
) -> Result<(), Refusal> {
    let known = link(context);
    let answer = call(
        context,
        &known,
        SetupCall {
            with_session: false,
            ..SetupCall::post(path, body.as_ref())
        },
    );
    let session = match answer.await {
        Ok(reply) => reply.get("session").and_then(Value::as_str).map(str::to_owned),
        Err(Refusal(code)) => {
            // Le code est à donner : l'écran du code entre dans le parcours.
            if matches!(code, "code_required" | "setup_in_progress") {
                patch(context, json!({ "needsCode": true, "codeReason": code }));
            }
            return Err(Refusal(code));
        }
    };
    let session = session.ok_or(Refusal("internal"))?;
    set_link(context, |link| {
        link.session = Some(session);
        link.via = Some(via);
    });
    enter(context, via == "code").await
}

pub(super) fn server_url(raw: Option<String>) -> String {
    raw.map(|url| url.trim().trim_end_matches('/').to_owned())
        .unwrap_or_default()
}
