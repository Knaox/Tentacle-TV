//! Le diagnostic des bandes-annonces de CE serveur (`discovery/trailers` › `trailerReadiness`) : lu par le
//! moteur, mis en mots par lui. Diagnostic inconnu, serveur trop ancien ou sans serveur : rien, l'aide dit
//! « pas vérifié » plutôt que de deviner.
use tentacle_client::{
    Client, DiscoveryAnswer, DiscoveryIntent, DiscoveryTrailersAnswer, DiscoveryTrailersIntent, TrailerReadinessSummary,
};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::t;

/// Le diagnostic du serveur, décrit ; `None` : rien à dire.
pub(super) async fn read(client: Client) -> Result<Option<TrailerReadinessSummary>, Refused> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerReadiness {});
    match client.ask(intent).await? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerReadiness(summary)) => Ok(summary),
        _ => Err(Refused::internal()),
    }
}

/// Ce que le diagnostic dit d'une vérification.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Verdict {
    /// Pas de diagnostic : rien n'est affirmé.
    Unknown,
    Good,
    /// Ce qui ne va pas, en toutes lettres.
    Bad(String),
}

/// La part des titres qui ont une bande-annonce, quand elle est trop faible (« few-trailers »).
pub(super) fn few(summary: &TrailerReadinessSummary) -> Option<i64> {
    let reason = summary.reasons.iter().find(|reason| reason.key == FEW)?;
    reason.values.as_ref()?["percent"]
        .as_f64()
        .map(|percent| percent as i64)
}

const FEW: &str = "reasonFewTrailers";

/// Les titres ont-ils une bande-annonce ?
pub(super) fn titles(summary: Option<&TrailerReadinessSummary>) -> Verdict {
    let Some(summary) = summary else {
        return Verdict::Unknown;
    };
    match few(summary) {
        Some(percent) => Verdict::Bad(t!("trailerHelp:reasonFewTrailers", percent = percent)),
        None => Verdict::Good,
    }
}

/// Le serveur sait-il les trouver ? (L'extension TMDb et les médiathèques de Jellyfin.)
pub(super) fn server(summary: Option<&TrailerReadinessSummary>) -> Verdict {
    let Some(summary) = summary else {
        return Verdict::Unknown;
    };
    let wrong: Vec<String> = summary
        .reasons
        .iter()
        .filter(|reason| reason.key != FEW)
        .map(|reason| t!(&format!("trailerHelp:{}", reason.key)))
        .collect();
    if !wrong.is_empty() {
        Verdict::Bad(wrong.join(" "))
    } else if summary.state == "ready" || few(summary).is_some() {
        Verdict::Good
    } else {
        // Mal réglé sans dire quoi : la phrase du moteur.
        Verdict::Bad(t!(&format!("trailerHelp:{}", summary.message_key)))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn summary(state: &str, reasons: Value) -> TrailerReadinessSummary {
        serde_json::from_value(json!({ "state": state, "messageKey": "statusMisconfigured", "reasons": reasons }))
            .expect("le diagnostic")
    }

    #[test]
    fn nothing_is_claimed_without_a_diagnosis() {
        assert_eq!((titles(None), server(None)), (Verdict::Unknown, Verdict::Unknown));
    }

    #[test]
    fn each_reason_goes_to_its_own_check() {
        let ready = summary("ready", json!([]));
        assert_eq!(
            (titles(Some(&ready)), server(Some(&ready))),
            (Verdict::Good, Verdict::Good)
        );
        let few_only = summary(
            "misconfigured",
            json!([{ "reason": "few-trailers", "key": "reasonFewTrailers", "values": { "percent": 12 } }]),
        );
        assert!(matches!(titles(Some(&few_only)), Verdict::Bad(said) if said.contains("12")));
        assert_eq!(server(Some(&few_only)), Verdict::Good);
        let plugin = summary(
            "misconfigured",
            json!([{ "reason": "tmdb-plugin-disabled", "key": "reasonTmdbPluginDisabled" }]),
        );
        assert_eq!(titles(Some(&plugin)), Verdict::Good);
        assert!(matches!(server(Some(&plugin)), Verdict::Bad(_)));
    }
}
