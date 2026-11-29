//! LA TV EN MODE SERVEUR — domaine de la porte `tvServer`. La TV jumelée à un
//! serveur Tentacle n'a que son JETON D'APPAREIL (une ligne `paired_devices`,
//! qui n'expire pas) : elle passe par le serveur pour tout.
//!
//! - `pairPassword` : le jumelage par identifiant et mot de passe — le chemin
//!   des relecteurs des boutiques et de qui n'a pas de téléphone sous la main
//!   (`password`). Le jumelage par CODE est `session/pairStart`.
//!
//! Pas encore porté (la suite) : les verdicts propres de la TV au
//! rafraîchissement (`refreshAction` de tv-core) et le déjumelage avec son
//! journal (`unpairJournal`, `revocationDrain`).

mod password;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::state::SessionView;
use crate::context::CoreContext;
use crate::door::Refusal;

pub use password::pair_with_password;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum TvServerIntent {
    /// Jumeler la TV par l'identifiant et le mot de passe d'un compte du
    /// serveur. `serverUrl` absent : l'adresse déjà retenue par l'app.
    #[serde(rename = "pairPassword", rename_all = "camelCase")]
    PairPassword {
        #[serde(default)]
        server_url: Option<String>,
        username: String,
        password: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum TvServerAnswer {
    /// La TV est jumelée : la session (mode serveur) est ouverte et rangée.
    #[serde(rename = "pairPassword")]
    PairPassword(SessionView),
}

pub async fn handle(context: &CoreContext, intent: TvServerIntent) -> Result<TvServerAnswer, Refusal> {
    match intent {
        TvServerIntent::PairPassword {
            server_url,
            username,
            password,
        } => pair_with_password(context, server_url.as_deref(), &username, &password)
            .await
            .map(TvServerAnswer::PairPassword),
    }
}
