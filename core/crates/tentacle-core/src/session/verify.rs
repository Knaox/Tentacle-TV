//! EST-CE UN SERVEUR TENTACLE ? — portage de `serverConnection.ts` (shared) :
//! l'adresse tapée est nettoyée, et `/api/health` dit si un serveur Tentacle
//! y répond.
//!
//! - avec un protocole (`http://`, `https://`) : seul celui-là est essayé ;
//! - sans : HTTPS d'abord (5 s), puis HTTP (10 s) ;
//! - l'adresse rendue est celle qui marche, avec son protocole.
//!
//! La « cause » du modèle commun des erreurs (`classifyProblem`) n'est pas
//! rendue ici : elle appartient au domaine qui porte ce modèle.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::host::{HttpRequest, TransportError};
use crate::text::js_trim;

/// Ce que rend la vérification — les champs de `ServerCheckResult`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ServerCheck {
    pub success: bool,
    /// L'adresse validée, avec le bon protocole.
    pub url: String,
    /// La clé i18n de l'erreur (sans espace de noms).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub error_key: Option<crate::wire::FixedStr>,
    /// Le statut HTTP, pour `serverHttpError`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub error_status: Option<String>,
}

/// `trimTrailingSlashes`.
fn trim_trailing_slashes(value: &str) -> &str {
    value.trim_end_matches('/')
}

/// Retire les ports par défaut (`:443` en HTTPS, `:80` en HTTP) — les deux
/// `replace` de `stripDefaultPorts` : après l'hôte, et suivi d'une frontière
/// de mot.
fn strip_default_ports(url: &str) -> String {
    for (scheme, port) in [("https://", ":443"), ("http://", ":80")] {
        let Some(rest) = url.strip_prefix(scheme) else {
            continue;
        };
        // `[^/:]+` : l'hôte, jusqu'au premier `/` ou `:`.
        let host_end = rest.find(['/', ':']).unwrap_or(rest.len());
        let (host, after) = rest.split_at(host_end);
        if host.is_empty() {
            continue;
        }
        if let Some(tail) = after.strip_prefix(port) {
            // `\b` : le port doit finir là (pas `:4430`, ni `:443x`).
            let boundary = tail
                .chars()
                .next()
                .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
            if boundary {
                return format!("{scheme}{host}{tail}");
            }
        }
    }
    url.to_owned()
}

/// `normalizeServerUrl` : blancs retirés, barres finales retirées, ports par
/// défaut retirés. N'ajoute PAS de protocole.
pub fn normalize_server_url(raw: &str) -> String {
    strip_default_ports(trim_trailing_slashes(js_trim(raw)))
}

/// Ce qu'une tentative a vu.
struct Attempt {
    ok: bool,
    status: Option<u16>,
    timed_out: bool,
}

/// `tryHealth` : `GET <base>/api/health`, et la réponse doit être NOTRE santé
/// (`{"status":"ok"}`) — une page qui répond 200 n'est pas un serveur Tentacle.
async fn try_health(context: &CoreContext, base_url: &str, timeout_ms: u32) -> Attempt {
    let request = HttpRequest::get(format!("{base_url}/api/health"))
        .header("Accept", "application/json")
        .timeout(timeout_ms);
    match context.host.http.send(request).await {
        Ok(response) if response.is_success() => Attempt {
            ok: response
                .json::<Value>()
                .is_some_and(|body| body.get("status").and_then(Value::as_str) == Some("ok")),
            status: Some(response.status),
            timed_out: false,
        },
        Ok(response) => Attempt {
            ok: false,
            status: Some(response.status),
            timed_out: false,
        },
        Err(error) => Attempt {
            ok: false,
            status: None,
            timed_out: error == TransportError::Timeout,
        },
    }
}

/// `classifyError`.
fn failure(url: String, status: Option<u16>, timed_out: bool) -> ServerCheck {
    let (error_key, error_status) = match status {
        _ if timed_out => ("connectionTimeout", None),
        Some(404) => ("apiNotFound", None),
        Some(status) if status >= 400 => ("serverHttpError", Some(status.to_string())),
        _ => ("cannotReachServer", None),
    };
    ServerCheck {
        success: false,
        url,
        error_key: Some(error_key),
        error_status,
    }
}

fn success(url: String) -> ServerCheck {
    ServerCheck {
        success: true,
        url,
        error_key: None,
        error_status: None,
    }
}

/// `verifyServer`.
pub async fn verify_server(context: &CoreContext, raw_url: &str) -> ServerCheck {
    let trimmed = trim_trailing_slashes(js_trim(raw_url));
    if trimmed.is_empty() {
        return ServerCheck {
            success: false,
            url: String::new(),
            error_key: Some("invalidUrl"),
            error_status: None,
        };
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        let normalized = strip_default_ports(trimmed);
        let attempt = try_health(context, &normalized, 10_000).await;
        return if attempt.ok {
            success(normalized)
        } else {
            failure(normalized, attempt.status, attempt.timed_out)
        };
    }
    // Pas de protocole : HTTPS d'abord, HTTP ensuite.
    let https_url = strip_default_ports(&format!("https://{trimmed}"));
    let https = try_health(context, &https_url, 5_000).await;
    if https.ok {
        return success(https_url);
    }
    let http_url = strip_default_ports(&format!("http://{trimmed}"));
    let http = try_health(context, &http_url, 10_000).await;
    if http.ok {
        return success(http_url);
    }
    // Les deux ont échoué : l'erreur la plus utile — ce qu'a vu le HTTP d'abord.
    failure(
        http_url,
        http.status.or(https.status),
        http.timed_out && https.timed_out,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parity;

    #[test]
    fn default_ports_and_trailing_slashes_are_removed() {
        assert_eq!(
            normalize_server_url(" https://tentacle.test:443/ "),
            "https://tentacle.test"
        );
        assert_eq!(
            normalize_server_url("http://192.168.1.10:80/base"),
            "http://192.168.1.10/base"
        );
        assert_eq!(
            normalize_server_url("https://tentacle.test:4430"),
            "https://tentacle.test:4430"
        );
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<String, String>("session/normalize_server_url.cases.json");
        assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
        for case in cases {
            assert_eq!(normalize_server_url(&case.input), case.expected, "{}", case.name);
        }
    }
}
