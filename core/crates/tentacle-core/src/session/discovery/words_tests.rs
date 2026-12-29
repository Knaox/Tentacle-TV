//! Les mots de l'entrée : ceux que disait le mobile (`entryWords.test.ts`, `signInProblemCause`).

use super::super::identify::{AddressKind, JellyfinProblem};
use super::*;

fn keys(words: &[Words]) -> Vec<&str> {
    words.iter().map(|word| word.key.as_str()).collect()
}

fn refused(code: &str, place: Place) -> FailureWords {
    let failure = Failure {
        code: Some(code.to_owned()),
        ..Failure::default()
    };
    failure_words(&failure, place)
}

fn answered(status: u16, account: Option<&'static str>) -> ProblemCause {
    let refusal = account.map(|code| AccountConnectRefusalBody {
        message: String::new(),
        code,
        max_sessions: Some(2.0),
    });
    let failure = Failure {
        code: None,
        status: Some(status),
        refusal,
    };
    failure_words(&failure, Place::Server).problem.unwrap().cause
}

#[test]
fn a_server_that_refuses_names_the_account_then_its_status() {
    assert_eq!(answered(403, Some("account_disabled")), ProblemCause::AccountDisabled);
    assert_eq!(
        answered(403, Some("account_locked_out")),
        ProblemCause::AccountLockedOut
    );
    assert_eq!(
        answered(403, Some("account_outside_schedule")),
        ProblemCause::AccountOutsideSchedule
    );
    assert_eq!(
        answered(403, Some("account_max_sessions")),
        ProblemCause::AccountMaxSessions
    );
    assert_eq!(answered(401, None), ProblemCause::WrongCredentials);
    assert_eq!(answered(400, None), ProblemCause::WrongCredentials);
    assert_eq!(answered(429, None), ProblemCause::TooManyAttempts);
}

#[test]
fn a_direct_sign_in_speaks_of_jellyfin_and_a_wrong_password_as_elsewhere() {
    let said = |code| keys(&refused(code, Place::Jellyfin).lines).join(" ");
    assert_eq!(said("account_refused"), "auth:directAccountRefused");
    for code in ["unreachable", "timeout", "jellyfin_unavailable"] {
        assert_eq!(said(code), "auth:jellyfinUnavailable");
    }
    let wrong = refused("invalid_credentials", Place::Jellyfin);
    assert_eq!(wrong.problem.unwrap().cause, ProblemCause::WrongCredentials);
}

#[test]
fn a_registration_says_what_the_server_names_then_the_failure_then_the_outage() {
    let said = |code| refused(code, Place::Register);
    assert_eq!(
        keys(&said("username_taken").lines),
        ["auth:registerRefusal.username_taken"]
    );
    assert_eq!(keys(&said("rate_limited").lines), ["auth:registerRefusal.rate_limited"]);
    assert_eq!(keys(&said("register_invalid").lines), ["auth:signUpRefused"]);
    assert_eq!(keys(&said("account_creation_failed").lines), ["auth:signUpFailed"]);
    assert_eq!(
        said("unreachable").problem.unwrap().cause,
        ProblemCause::ServerUnreachable
    );
}

fn nothing(cause: &'static str) -> Identified {
    Identified {
        kind: AddressKind::Unknown,
        url: None,
        jellyfin: None,
        tentacle_error_key: None,
        tentacle_error_status: None,
        jellyfin_problem: None,
        cause: Some(cause),
        tried: Vec::new(),
        min_version: "10.10.0".to_owned(),
        direct_offered: true,
        words: Vec::new(),
    }
}

#[test]
fn an_address_that_gave_nothing_says_why() {
    let problem = |cause: &str, version: Option<&str>| {
        address_words(&Identified {
            jellyfin_problem: Some(JellyfinProblem {
                cause: cause.to_owned(),
                version: version.map(str::to_owned),
            }),
            ..nothing("serverUnreachable")
        })
    };
    let old = problem("jellyfin_too_old", Some("10.9.11"));
    assert_eq!(keys(&old), ["pairing:directTooOld"]);
    assert_eq!(
        (&old[0].values["version"], &old[0].values["min"]),
        (&Value::from("10.9.11"), &Value::from("10.10.0"))
    );
    assert_eq!(keys(&problem("jellyfin_starting", None)), ["pairing:directStarting"]);
    assert_eq!(
        keys(&address_words(&nothing("serverUnreachable"))),
        ["auth:cannotReachServer"]
    );
    assert_eq!(
        keys(&address_words(&nothing("notTentacle"))),
        ["auth:serverNotFoundRetry"]
    );
    // Un certificat refusé se dit dans les deux cas : c'est ce que l'administrateur doit corriger.
    assert_eq!(
        address_words(&nothing("certificate"))[0].key,
        "errors:reasonCertificate"
    );
    let server_only = Identified {
        direct_offered: false,
        ..nothing("notTentacle")
    };
    assert_eq!(address_words(&server_only)[0].key, "errors:reasonNotTentacle");
}
