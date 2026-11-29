//! Sondes de la TRANCHE VERTICALE — de quoi mesurer la porte, pas une
//! fonction de l'application. À retirer quand une vraie rangée passe par là.

mod cards;
mod host;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use cards::{ProbeCard, probe_cards};
pub use host::{PlatformProbe, SocketProbe, TimerProbe, probe_platform, probe_socket, probe_timer};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::storage::StorageProbe;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum ProbeIntent {
    /// Une liste de cartes de la taille d'une vraie rangée : ce que coûte un aller-retour.
    #[serde(rename = "cards")]
    Cards { count: u32 },
    /// Écrire puis relire une valeur dans la base locale.
    #[serde(rename = "storage")]
    Storage { key: String, value: String },
    /// Attendre `delayMs` sur la minuterie de l'hôte, une répétition au quart
    /// du délai tournant à côté : ce que l'habit sait du temps qui passe.
    #[serde(rename = "timer", rename_all = "camelCase")]
    Timer { delay_ms: u32 },
    /// Ouvrir une socket, y envoyer `text`, attendre ce qui revient, fermer.
    #[serde(rename = "socket")]
    Socket { url: String, text: String },
    /// Les services de la plateforme : écrire puis relire une clé du stockage
    /// de l'app, éprouver le coffre, lire l'identité, tirer un identifiant.
    #[serde(rename = "platform")]
    Platform { key: String, value: String },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum ProbeAnswer {
    #[serde(rename = "cards")]
    Cards(Vec<ProbeCard>),
    #[serde(rename = "storage")]
    Storage(StorageProbe),
    #[serde(rename = "timer")]
    Timer(TimerProbe),
    #[serde(rename = "socket")]
    Socket(SocketProbe),
    #[serde(rename = "platform")]
    Platform(PlatformProbe),
}

pub async fn handle(context: &CoreContext, intent: ProbeIntent) -> Result<ProbeAnswer, Refusal> {
    match intent {
        ProbeIntent::Cards { count } => Ok(ProbeAnswer::Cards(probe_cards(count.min(5_000)))),
        ProbeIntent::Storage { key, value } => context
            .storage
            .probe(&key, &value)
            .map(ProbeAnswer::Storage)
            .map_err(|error| Refusal(error.code())),
        ProbeIntent::Timer { delay_ms } => Ok(ProbeAnswer::Timer(probe_timer(context, delay_ms.min(5_000)).await)),
        ProbeIntent::Socket { url, text } => probe_socket(context, url, text).await.map(ProbeAnswer::Socket),
        ProbeIntent::Platform { key, value } => probe_platform(context, key, value).await.map(ProbeAnswer::Platform),
    }
}
