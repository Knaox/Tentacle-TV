//! Le message d'une PAGE qui n'a pas pu s'afficher, tiré du REFUS de la porte — le pendant de
//! `usePageProblemModel` (`problemFromError(error, { target: "relayed", context: "page" })`) : le
//! code qui traverse la porte (`jellyfin_not_found`, `unreachable`, `timeout`…) dit le statut ou la
//! nature de l'échec ; la chaîne commune (`classify_problem`, `describe_problem`) en tire la cause,
//! le titre, la raison et les gestes. Une fiche dont le titre a disparu dit donc « Ce titre n'est
//! plus dans la bibliothèque », jamais un code brut.

use super::describe::{DescribeProblemInput, describe_problem};
use super::details::problem_details;
use super::raw::{ProblemFacts, RawProblem};
use super::types::{ProblemAvailability, ProblemContext, ProblemModel};
use crate::playback::recovery::{PlaybackFailureKind as Kind, PlaybackFailureTarget as Target};

/// L'échec brut que dit un code de refus de la porte (cible : une route relayée par le serveur,
/// ou Jellyfin en direct — la classification tranche d'après le statut).
pub fn raw_of_refusal(code: &str) -> RawProblem {
    let (status, kind) = match code {
        "jellyfin_not_found" | "not_found" => (Some(404.0), None),
        "jellyfin_unauthorized" | "no_session" | "unauthorized" => (Some(401.0), None),
        "jellyfin_forbidden" | "forbidden" => (Some(403.0), None),
        "jellyfin_unavailable" => (Some(503.0), None),
        "jellyfin_error" | "server_error" => (Some(500.0), None),
        "unreachable" | "transport" | "socket_closed" => (None, Some(Kind::Network)),
        "timeout" => (None, Some(Kind::Timeout)),
        "tls" => (None, Some(Kind::Tls)),
        _ => (None, None),
    };
    RawProblem {
        status,
        kind,
        message: Some(code.to_owned()),
        target: Some(Target::Relayed),
        ..RawProblem::default()
    }
}

/// Le message de la page : sa cause, ses gestes (`availability` : ce qui a un sens ici), et les
/// détails repliés (le statut, le code).
pub fn page_problem_of_refusal(code: &str, availability: ProblemAvailability) -> ProblemModel {
    let raw = raw_of_refusal(code);
    let cause = super::classify::classify_problem(&raw);
    let details = problem_details(&ProblemFacts {
        status: raw.status,
        message: raw.message.clone(),
        ..ProblemFacts::default()
    });
    describe_problem(&DescribeProblemInput {
        cause,
        context: ProblemContext::Page,
        availability: Some(availability),
        details: Some(details),
        values: None,
        presentation: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::problems::ProblemCause;

    fn page(code: &str) -> ProblemModel {
        page_problem_of_refusal(
            code,
            ProblemAvailability {
                can_go_back: Some(true),
                ..ProblemAvailability::default()
            },
        )
    }

    #[test]
    fn a_title_gone_says_so_on_the_page() {
        let model = page("jellyfin_not_found");
        assert_eq!(model.cause, ProblemCause::ItemNotFound);
        assert_eq!(model.title_key, "errors:titlePage");
        assert_eq!(model.reason_key, "errors:reasonItemNotFound");
    }

    #[test]
    fn the_server_silent_or_slow_is_not_a_missing_title() {
        assert_eq!(page("unreachable").cause, ProblemCause::ServerUnreachable);
        assert_eq!(page("timeout").cause, ProblemCause::ServerTimeout);
        assert_eq!(page("jellyfin_unavailable").cause, ProblemCause::JellyfinUnreachable);
        assert_eq!(page("jellyfin_unauthorized").cause, ProblemCause::SessionExpired);
    }

    #[test]
    fn the_raw_code_stays_in_the_details_only() {
        let model = page("jellyfin_not_found");
        assert!(!model.reason_key.contains("jellyfin_not_found"));
        assert!(!model.details.is_empty());
    }
}
