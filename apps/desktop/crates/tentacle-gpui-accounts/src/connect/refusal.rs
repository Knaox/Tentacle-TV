//! Un refus du moteur, en mots. Des listes FERMÉES de codes : un code inconnu dit l'échec
//! générique, jamais un message brut.
use tentacle_client::Identified;
use tentacle_gpui_kit::t;

/// Un refus de la connexion (espace `auth`).
pub fn login_refusal_text(code: &str) -> String {
    match code {
        "invalid_credentials" => t!("auth:invalidCredentials"),
        "account_refused" => t!("auth:directAccountRefused"),
        "quick_connect_disabled" => t!("auth:quickConnectDisabled"),
        "invalid_url" => t!("auth:invalidUrl"),
        "rate_limited" => t!("errors:loginRateLimited"),
        "jellyfin_unavailable" | "jellyfin_unreadable" | "timeout" | "unreachable" => t!("auth:jellyfinUnavailable"),
        // Le serveur Tentacle muet, ou en erreur : la cause et son aide, comme le web
        // (`problemFromError`, contexte `signIn`) — jamais un « Connexion échouée » sec.
        "server_unavailable" => problem("errors:reasonServerUnreachable", "errors:hintServerUnreachable"),
        "server_error" | "server_unreadable" => problem("errors:reasonServerError", "errors:hintServerError"),
        _ => t!("auth:loginFailed"),
    }
}

/// La cause et son aide (`describeProblem` du web : `errors:reason…` puis `errors:hint…`).
fn problem(reason: &str, hint: &str) -> String {
    format!("{} {}", t!(reason), t!(hint))
}

/// Pourquoi l'adresse tapée n'a rien donné. Là où la connexion directe existe, une adresse muette
/// n'est pas forcément un serveur Tentacle : les mots restent neutres.
pub fn address_failure_text(found: &Identified) -> String {
    if let Some(trouble) = &found.jellyfin_problem {
        if trouble.cause == "jellyfin_too_old" {
            let version = trouble.version.clone().unwrap_or_else(|| "?".to_owned());
            return t!("pairing:directTooOld", version = version, min = found.min_version);
        }
        if trouble.cause == "jellyfin_starting" {
            return t!("pairing:directStarting");
        }
    }
    match (found.cause, found.direct_offered) {
        (Some("certificate"), _) => problem("errors:reasonCertificate", "errors:hintCertificate"),
        (Some("serverError"), _) => t!(
            "auth:serverHttpError",
            status = found.tentacle_error_status.clone().unwrap_or_default()
        ),
        (Some("serverTimeout"), false) => problem("errors:reasonServerTimeout", "errors:hintServerTimeout"),
        (Some("notTentacle"), false) => problem("errors:reasonNotTentacle", "errors:hintNotTentacle"),
        (Some("serverUnreachable"), false) => problem("errors:reasonServerUnreachable", "errors:hintServerUnreachable"),
        (Some("serverTimeout" | "serverUnreachable"), true) => t!("auth:cannotReachServer"),
        _ => t!("auth:serverNotFoundRetry"),
    }
}

/// Un refus de l'inscription (`RegisterRefusalCode` du serveur).
pub fn register_refusal_text(code: &str) -> String {
    match code {
        "invite_invalid"
        | "invite_exhausted"
        | "invite_expired"
        | "username_taken"
        | "username_invalid"
        | "jellyfin_unconfigured"
        | "rate_limited" => t!(&format!("auth:registerRefusal.{code}")),
        _ => t!("auth:registrationFailed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_is_said_in_words_and_an_unknown_code_stays_generic() {
        assert_eq!(login_refusal_text("invalid_credentials"), t!("auth:invalidCredentials"));
        // Un serveur muet dit sa cause ET son aide.
        assert!(login_refusal_text("server_unavailable").starts_with(&t!("errors:reasonServerUnreachable")));
        assert_eq!(login_refusal_text("un_code_inconnu"), t!("auth:loginFailed"));
        assert_eq!(
            register_refusal_text("username_taken"),
            t!("auth:registerRefusal.username_taken")
        );
        assert_eq!(register_refusal_text("autre"), t!("auth:registrationFailed"));
    }
}
