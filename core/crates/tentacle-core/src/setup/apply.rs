//! L'INSTALLATION proprement dite (`ApplyScreen.tsx`, `applySegments.ts`).
//!
//! Jellyfin NEUF : la détection des passages (greffons, redémarrage compris —
//! AVANT les bibliothèques, pour qu'aucun scan ne soit coupé), les
//! bibliothèques, la session. Jellyfin DÉJÀ configuré : SEULEMENT ce qui a été
//! coché (passages, puis réglages), aucune bibliothèque (sauf s'il n'en avait
//! aucune et qu'on en a prévu : elles d'abord), puis la session. Une étape qui
//! échoue se relance seule au geste suivant, sans refaire ce qui a réussi ;
//! les passages et les réglages ne bloquent jamais.
//!
//! Les identifiants viennent de la mémoire du cœur : l'écran ne les redonne
//! pas ; une fois la session ouverte, ils sont oubliés.

use serde_json::{Value, json};

use super::api::{SetupCall, call};
use super::model::creates_libraries;
use super::wizard::{WizardAction, WizardPatch, WizardState, wizard_reduce};
use super::{SetupMemory, current, keep};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::device_seed;

const POLL_MS: u64 = 1_500;
/// Au-delà, on n'attend plus : le serveur finit seul, l'administration le montrera.
const GIVE_UP_MS: i64 = 5 * 60_000;

fn patch(context: &CoreContext, value: Value) {
    if let Ok(data) = serde_json::from_value::<WizardPatch>(value) {
        keep(
            context,
            wizard_reduce(&current(context), WizardAction::Patch { data: Box::new(data) }),
        );
    }
}

fn link(context: &CoreContext) -> super::api::SetupLink {
    context.read_state(|memory: &SetupMemory| memory.link.clone())
}

fn finished(run: &Value) -> bool {
    run.get("running") != Some(&Value::Bool(true)) && run.get("finishedAt").is_some_and(|at| !at.is_null())
}

/// La détection des passages : lancée, puis suivie jusqu'au bout. Un échec rend `null`.
async fn run_segments(context: &CoreContext) -> Value {
    let Ok(mut run) = call(context, &link(context), SetupCall::post("/jellyfin/segments", None)).await else {
        return Value::Null;
    };
    let started = context.now_ms();
    while run.is_object() && !finished(&run) && context.now_ms() - started < GIVE_UP_MS {
        context.timers.wait(POLL_MS).await;
        // Jellyfin redémarre : une sonde ratée n'est pas un échec, on relit.
        if let Ok(next) = call(context, &link(context), SetupCall::get("/jellyfin/segments")).await
            && next.is_object()
        {
            run = next;
        }
    }
    if run.is_object() && run.get("running") != Some(&Value::Bool(true)) {
        run
    } else {
        Value::Null
    }
}

fn path_is_configured(state: &WizardState) -> bool {
    state.data.context_read().and_then(|c| c.path()) == Some(super::flow::SetupPath::Configured)
}

/// Mène l'installation jusqu'à la session, puis passe à l'écran suivant.
pub async fn apply(context: &CoreContext) -> Result<(), Refusal> {
    let state = current(context);
    let joined = path_is_configured(&state);
    let with_libraries =
        creates_libraries(state.data.context_read().as_ref()) && (!joined || !state.data.plans.is_empty());
    let want_segments = !joined || state.data.advice.as_ref().is_some_and(|a| a.segments);
    if want_segments && state.data.segments.is_none() {
        let run = run_segments(context).await;
        patch(context, json!({ "segments": run }));
    }
    let data = current(context).data;
    let locale = data.locale.clone();
    if with_libraries && data.outcomes.is_none() {
        let outcomes = if data.plans.is_empty() {
            json!([])
        } else {
            let body = json!({ "libraries": data.plans, "metadataLanguage": locale.language, "metadataCountry": locale.country });
            call(
                context,
                &link(context),
                SetupCall::post("/jellyfin/libraries", Some(&body)),
            )
            .await?
        };
        patch(context, json!({ "outcomes": outcomes }));
    }
    if joined && data.advice_outcomes.is_none() {
        let actions = data.advice.as_ref().map(|a| a.actions.clone()).unwrap_or_default();
        let outcomes = if actions.is_empty() {
            json!([])
        } else {
            let body = json!({ "actions": actions, "language": locale.language, "country": locale.country });
            call(
                context,
                &link(context),
                SetupCall::post("/jellyfin/recommended", Some(&body)),
            )
            .await?
        };
        patch(context, json!({ "adviceOutcomes": outcomes }));
    }
    let data = current(context).data;
    let credentials = data.credentials.clone().ok_or(Refusal("jf_bad_credentials"))?;
    let device = context.services.device().await.map_err(|_| Refusal("internal"))?;
    let device_id = device_seed(context).await.map_err(|_| Refusal("internal"))?;
    let mut body = json!({
        "username": credentials.username, "password": credentials.password,
        "deviceId": device_id, "client": device.client_name, "device": device.device_name,
    });
    if !data.client_url.is_empty() {
        body["jellyfinClientUrl"] = json!(data.client_url);
    }
    let request = SetupCall {
        with_credentials: true,
        ..SetupCall::post("/complete", Some(&body))
    };
    let session = call(context, &link(context), request).await?;
    context.with_state(|memory: &mut SetupMemory| memory.link.session = None);
    patch(context, json!({ "session": session, "credentials": null }));
    keep(context, wizard_reduce(&current(context), WizardAction::Next));
    Ok(())
}
