//! AVANT LA CONNEXION, avec un serveur Tentacle — « Mot de passe oublié ? » et
//! « Créer un compte » de l'écran de connexion (`pages/Login.tsx`,
//! `pages/Register.tsx` de l'ancien web) : deux routes publiques du serveur,
//! `POST /api/auth/password-reset-request` et `POST /api/auth/register`.
//!
//! Le serveur visé : celui qu'on donne, sinon celui de l'app (le bureau le garde,
//! le web est servi par lui). Un refus est un code d'une liste FERMÉE — jamais le
//! message brut du serveur.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HttpMethod, HttpRequest};
use crate::net::{build_url, normalize_base_url};

/// La clé où dort l'adresse du serveur Tentacle (`session/store.rs`).
const KEY_SERVER_URL: &str = "tentacle_server_url";

/// Les refus de l'inscription que le serveur nomme (`RegisterRefusalCode`) — liste FERMÉE.
pub const REGISTER_REFUSALS: [&str; 7] = [
    "invite_invalid",
    "invite_exhausted",
    "invite_expired",
    "jellyfin_unconfigured",
    "username_taken",
    "username_invalid",
    "account_creation_failed",
];

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SignupIntent {
    /// « Mot de passe oublié ? » : l'administrateur est prévenu (le serveur répond
    /// toujours de même, que le compte existe ou non).
    PasswordResetRequest {
        #[serde(default)]
        server_url: Option<String>,
        username: String,
    },
    /// « Créer un compte » avec une clé d'invitation.
    Register {
        #[serde(default)]
        server_url: Option<String>,
        invite_key: String,
        username: String,
        password: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum SignupAnswer {
    /// La demande est partie.
    PasswordResetRequest,
    /// Le compte existe : on se connecte ensuite.
    Register,
}

/// L'adresse du serveur : celle qu'on donne, sinon celle de l'app.
async fn server_url_of(context: &CoreContext, given: Option<&str>) -> Result<String, Refusal> {
    if let Some(url) = given.map(normalize_base_url).filter(|url| !url.is_empty()) {
        return Ok(url.to_owned());
    }
    let stored = context
        .services
        .store
        .get(KEY_SERVER_URL)
        .await
        .map_err(|error| Refusal(error.code()))?
        .filter(|url| !url.is_empty());
    stored
        .or_else(|| context.session.settings().web_server_url)
        .ok_or(Refusal("no_server_url"))
}

/// Le refus de l'inscription, lu dans la réponse du serveur ; inconnu : l'échec générique.
pub fn register_refusal(status: u16, body: &[u8]) -> &'static str {
    let code = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|value| value.get("code").and_then(Value::as_str).map(str::to_owned));
    if let Some(known) = code.and_then(|code| REGISTER_REFUSALS.into_iter().find(|known| *known == code)) {
        return known;
    }
    match status {
        429 => "rate_limited",
        400 => "register_invalid",
        _ => "account_creation_failed",
    }
}

async fn post(context: &CoreContext, server_url: &str, path: &str, body: &Value) -> Result<(u16, Vec<u8>), Refusal> {
    let none: [(&str, &str); 0] = [];
    let request = HttpRequest::new(HttpMethod::Post, build_url(server_url, path, &none))
        .json(body)
        .timeout(context.net.request_timeout_ms());
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    Ok((response.status, response.body))
}

pub async fn handle_signup(context: &CoreContext, intent: SignupIntent) -> Result<SignupAnswer, Refusal> {
    match intent {
        SignupIntent::PasswordResetRequest { server_url, username } => {
            let server = server_url_of(context, server_url.as_deref()).await?;
            let username = username.trim();
            if username.is_empty() {
                return Err(Refusal("username_missing"));
            }
            let (status, _) = post(
                context,
                &server,
                "/api/auth/password-reset-request",
                &json!({ "username": username }),
            )
            .await?;
            // Le serveur répond de même à tout nom (rien ne se devine) : seul un refus du débit se dit.
            if status == 429 {
                return Err(Refusal("rate_limited"));
            }
            Ok(SignupAnswer::PasswordResetRequest)
        }
        SignupIntent::Register {
            server_url,
            invite_key,
            username,
            password,
        } => {
            let server = server_url_of(context, server_url.as_deref()).await?;
            let body = json!({ "inviteKey": invite_key.trim(), "username": username.trim(), "password": password });
            let (status, body) = post(context, &server, "/api/auth/register", &body).await?;
            if (200..300).contains(&status) {
                return Ok(SignupAnswer::Register);
            }
            Err(Refusal(register_refusal(status, &body)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::register_refusal;

    #[test]
    fn un_refus_de_l_inscription_est_un_code_de_la_liste() {
        assert_eq!(
            register_refusal(400, br#"{"message":"x","code":"invite_expired"}"#),
            "invite_expired"
        );
        assert_eq!(register_refusal(409, br#"{"code":"username_taken"}"#), "username_taken");
        // Un code inconnu, ou pas de JSON : jamais le message du serveur.
        assert_eq!(register_refusal(500, br#"{"code":"autre"}"#), "account_creation_failed");
        assert_eq!(register_refusal(429, b"trop"), "rate_limited");
        assert_eq!(register_refusal(400, b"{}"), "register_invalid");
    }
}
