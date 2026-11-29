//! Les intentions de l'assistant qui PARLENT au serveur : ouvrir la session
//! (réseau local ou code), reprendre, choisir le Jellyfin, la clé TMDB, finir —
//! chacune met à jour l'état de l'assistant et rend sa vue ; les autres appels
//! (sonder, parcourir, créer les bibliothèques…) passent par `call`, liste FERMÉE.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::api::{SetupCall, call, simple_call};
use super::door_account::{AccountGesture, account};
use super::door_session::{apply, enter, link, open, patch, server_url, set_link, view};
use super::view::WizardView;
use super::wizard::WizardAction;
use crate::context::CoreContext;
use crate::door::Refusal;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum SetupServerIntent {
    /// Où tourne le serveur, avant toute session (`GET /host`) : `codeRequired`…
    #[serde(rename = "host", rename_all = "camelCase")]
    Host {
        #[serde(default)]
        server_url: Option<String>,
    },
    /// Sans code, depuis le réseau local ; refus `code_required` ou `setup_in_progress`.
    #[serde(rename = "openLocal", rename_all = "camelCase")]
    OpenLocal {
        #[serde(default)]
        server_url: Option<String>,
        #[serde(default)]
        language: Option<String>,
    },
    /// Avec le code d'installation.
    #[serde(rename = "openCode", rename_all = "camelCase")]
    OpenCode {
        token: String,
        #[serde(default)]
        server_url: Option<String>,
        #[serde(default)]
        language: Option<String>,
    },
    /// Relit le contexte de la session ouverte et reprend où en est le serveur.
    #[serde(rename = "resume")]
    Resume {
        #[serde(default)]
        language: Option<String>,
    },
    /// Le Jellyfin choisi : le serveur en tire le parcours.
    #[serde(rename = "select")]
    Select {
        url: String,
        #[serde(default)]
        language: Option<String>,
    },
    /// La clé TMDB (`{ apiKey }`) ou « plus tard » (`{ later: true }`).
    #[serde(rename = "tmdb")]
    Tmdb {
        #[ts(type = "unknown")]
        body: Value,
        #[serde(default)]
        language: Option<String>,
    },
    /// Finir l'installation : le compte, et la session de l'administrateur.
    #[serde(rename = "complete")]
    Complete {
        #[ts(type = "unknown")]
        body: Value,
        #[serde(default)]
        language: Option<String>,
    },
    /// L'installation : passages, bibliothèques ou réglages cochés, puis la session.
    #[serde(rename = "apply")]
    Apply {
        #[serde(default)]
        language: Option<String>,
    },
    /// Le compte : `connect` (Jellyfin configuré), `initialize` (neuf), `verify`.
    #[serde(rename = "account")]
    Account {
        gesture: String,
        username: String,
        password: String,
        #[serde(default)]
        language: Option<String>,
    },
    /// Un appel sans effet sur l'état (`probe`, `discover`, `browse`…).
    #[serde(rename = "call")]
    Call {
        name: String,
        #[serde(default)]
        #[ts(type = "unknown")]
        body: Option<Value>,
        /// `browse` : le dossier à lister.
        #[serde(default)]
        path: Option<String>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum SetupServerAnswer {
    #[serde(rename = "host")]
    Host(#[ts(type = "unknown")] Value),
    #[serde(rename = "openLocal")]
    OpenLocal(WizardView),
    #[serde(rename = "openCode")]
    OpenCode(WizardView),
    #[serde(rename = "resume")]
    Resume(WizardView),
    #[serde(rename = "select")]
    Select(WizardView),
    #[serde(rename = "tmdb")]
    Tmdb(WizardView),
    #[serde(rename = "complete")]
    Complete(WizardView),
    #[serde(rename = "account")]
    Account(WizardView),
    #[serde(rename = "apply")]
    Apply(WizardView),
    #[serde(rename = "call")]
    Call(#[ts(type = "unknown")] Value),
}

pub async fn handle(context: &CoreContext, intent: SetupServerIntent) -> Result<SetupServerAnswer, Refusal> {
    use SetupServerAnswer as A;
    Ok(match intent {
        SetupServerIntent::Host { server_url: url } => {
            set_link(context, |link| link.server_url = server_url(url));
            A::Host(
                call(
                    context,
                    &link(context),
                    SetupCall {
                        with_session: false,
                        ..SetupCall::get("/host")
                    },
                )
                .await?,
            )
        }
        SetupServerIntent::OpenLocal {
            server_url: url,
            language,
        } => {
            set_link(context, |link| link.server_url = server_url(url));
            open(context, "/session/local", None, "local").await?;
            A::OpenLocal(view(context, language.as_deref()))
        }
        SetupServerIntent::OpenCode {
            token,
            server_url: url,
            language,
        } => {
            set_link(context, |link| link.server_url = server_url(url));
            open(context, "/session", Some(json!({ "token": token })), "code").await?;
            A::OpenCode(view(context, language.as_deref()))
        }
        SetupServerIntent::Resume { language } => {
            let known = link(context);
            if known.session.is_none() {
                return Err(Refusal("session_required"));
            }
            if let Err(refusal) = enter(context, known.via != Some("local")).await {
                // Expirée : on repart du début.
                set_link(context, |link| link.session = None);
                return Err(refusal);
            }
            A::Resume(view(context, language.as_deref()))
        }
        SetupServerIntent::Select { url, language } => {
            let body = json!({ "url": url });
            let server = call(
                context,
                &link(context),
                SetupCall::post("/jellyfin/select", Some(&body)),
            )
            .await?;
            apply(context, WizardAction::Choose { context: server });
            A::Select(view(context, language.as_deref()))
        }
        SetupServerIntent::Tmdb { body, language } => {
            let server = call(context, &link(context), SetupCall::post("/tmdb", Some(&body))).await?;
            patch(context, json!({ "context": server }));
            A::Tmdb(view(context, language.as_deref()))
        }
        SetupServerIntent::Complete { body, language } => {
            let request = SetupCall {
                with_credentials: true,
                ..SetupCall::post("/complete", Some(&body))
            };
            let session = call(context, &link(context), request).await?;
            set_link(context, |link| link.session = None);
            patch(context, json!({ "session": session }));
            A::Complete(view(context, language.as_deref()))
        }
        SetupServerIntent::Apply { language } => {
            super::apply::apply(context).await?;
            A::Apply(view(context, language.as_deref()))
        }
        SetupServerIntent::Account {
            gesture,
            username,
            password,
            language,
        } => {
            let gesture = match gesture.as_str() {
                "connect" => AccountGesture::Connect,
                "initialize" => AccountGesture::Initialize,
                "verify" => AccountGesture::Verify,
                _ => return Err(Refusal("invalid_input")),
            };
            account(context, gesture, username, password).await?;
            A::Account(view(context, language.as_deref()))
        }
        SetupServerIntent::Call { name, body, path } => {
            let (method, route) = simple_call(&name).ok_or(Refusal("invalid_input"))?;
            let query: Vec<(&str, &str)> = path
                .as_deref()
                .filter(|p| !p.is_empty())
                .map(|p| vec![("path", p)])
                .unwrap_or_default();
            let request = SetupCall {
                method,
                query: &query,
                body: body.as_ref(),
                ..SetupCall::get(route)
            };
            A::Call(call(context, &link(context), request).await?)
        }
    })
}
