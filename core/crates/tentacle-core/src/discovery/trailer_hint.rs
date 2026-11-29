//! « Vous ne voyez pas les bandes-annonces ? » sur la fiche (`useTrailerHint`, `help/trailerHint.ts`,
//! REC-3) : un film ou une série SANS AUCUNE bande-annonce, un serveur mal réglé
//! (`/api/trailers/readiness` → `misconfigured`), et un compte qui n'a pas masqué le rappel
//! (`trailerHelp`, préférence du COMPTE). Rien tant qu'on ne sait pas ; en direct, jamais (le
//! réglage des bandes-annonces est celui du serveur).

use serde_json::{Value, json};

use super::trailers::{TrailerReadinessSummary, describe_trailer_readiness, should_show_trailer_hint};
use crate::context::CoreContext;
use crate::session::SessionMode;

/// La route qui dit si le serveur sait servir des bandes-annonces.
const READINESS_PATH: &str = "/api/trailers/readiness";
/// Le rappel masquable (liste fermée `help/dismissibleHints.ts`).
pub const TRAILER_HINT: &str = "trailerHelp";

/// Ce que le serveur dit de ses bandes-annonces (`useTrailerReadiness`), décrit (`describeTrailerReadiness`)
/// — l'encadré « Sur ce serveur » du guide (besoin de `comptes`). En direct, ou illisible : `None`.
pub async fn trailer_readiness(context: &CoreContext) -> Option<TrailerReadinessSummary> {
    if context.session.mode() != Some(SessionMode::Server) {
        return None;
    }
    let readiness = context.tentacle().ok()?.get::<Value>(READINESS_PATH).await.ok()?;
    describe_trailer_readiness(&readiness)
}

/// Le rappel paraît-il sur la fiche de ce titre ? `trailer_visible` : la fiche a une bande-annonce.
pub async fn fiche_trailer_hint(context: &CoreContext, item_type: &str, trailer_visible: bool) -> bool {
    if trailer_visible || context.session.mode() != Some(SessionMode::Server) {
        return false;
    }
    let Ok(server) = context.tentacle() else {
        return false;
    };
    let Ok(readiness) = server.get::<Value>(READINESS_PATH).await else {
        return false;
    };
    let Ok(hints) = crate::accounts::account_hints(context).await else {
        return false;
    };
    let input = json!({
        "itemType": item_type,
        "trailerSettled": true,
        "trailerVisible": trailer_visible,
        "dismissed": hints.dismissed.contains(&TRAILER_HINT),
        "readiness": readiness,
    });
    should_show_trailer_hint(&input)
}
