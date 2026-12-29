//! UNE PAGE D'EXTENSION QUI NE S'AFFICHE PAS : l'extension n'est plus là, sa page a planté, ou son code n'est pas venu.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::classify::classify_problem;
use super::describe::{DescribeProblemInput, describe_problem};
use super::details::problem_details;
use super::raw::{ProblemFacts, RawProblem};
use super::types::{ProblemAvailability, ProblemCause, ProblemContext, ProblemModel};
use crate::playback::recovery::PlaybackFailureTarget;

/// Ce qui est arrivé à la page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ExtensionTrouble {
    /// Elle n'est plus active : réessayer ne la ramène pas.
    Missing,
    /// Sa page a planté ; `detail` : son message brut.
    Crashed { detail: String },
    /// Son code n'a pas pu être lu ; `message` : l'erreur brute.
    Unloaded { message: String },
}

pub fn extension_problem(trouble: ExtensionTrouble, can_go_back: bool) -> ProblemModel {
    let can_retry = trouble != ExtensionTrouble::Missing;
    let (cause, message) = match trouble {
        ExtensionTrouble::Missing => (ProblemCause::ExtensionMissing, None),
        ExtensionTrouble::Crashed { detail } => (ProblemCause::Unknown, Some(detail)),
        ExtensionTrouble::Unloaded { message } => {
            let raw = RawProblem {
                message: Some(message),
                target: Some(PlaybackFailureTarget::Extension),
                ..RawProblem::default()
            };
            (classify_problem(&raw), None)
        }
    };
    let details = problem_details(&ProblemFacts {
        message,
        ..ProblemFacts::default()
    });
    describe_problem(&DescribeProblemInput {
        cause,
        context: ProblemContext::Extension,
        availability: Some(ProblemAvailability {
            can_retry: Some(can_retry),
            can_go_back: Some(can_go_back),
            ..ProblemAvailability::default()
        }),
        details: Some(details),
        values: None,
        presentation: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::problems::ProblemActionKey;

    #[test]
    fn a_page_that_will_not_show_says_why_and_what_can_be_done() {
        let offers = |model: &ProblemModel| model.actions.iter().map(|action| action.key).collect::<Vec<_>>();
        let gone = extension_problem(ExtensionTrouble::Missing, true);
        assert_eq!(gone.cause, ProblemCause::ExtensionMissing);
        assert!(!offers(&gone).contains(&ProblemActionKey::Retry));

        let detail = "TypeError: x?token=abc".to_owned();
        let crashed = extension_problem(ExtensionTrouble::Crashed { detail }, true);
        assert_eq!(crashed.context, ProblemContext::Extension);
        assert!(offers(&crashed).contains(&ProblemActionKey::Retry));
        let details = format!("{:?}", crashed.details);
        assert!(details.contains("TypeError") && !details.contains("abc"), "{details}");

        let message = "Network request failed".to_owned();
        let unloaded = extension_problem(ExtensionTrouble::Unloaded { message }, false);
        assert_eq!(unloaded.cause, ProblemCause::ServerUnreachable);
        assert!(!offers(&unloaded).contains(&ProblemActionKey::Back));
    }
}
