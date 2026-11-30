//! Ce que les pages du hors ligne DEMANDENT au moteur : les titres gardés du compte de l'appareil,
//! la place qu'ils prennent, et les gestes (pause, reprise, retrait). Le moteur tient la file, les
//! fichiers et les relances (`ui/crates/tentacle-screens-lecture/src/offline/engine.rs`, repris).
use tentacle_client::{
    Client, OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent, OfflineListEntry, Refused,
};

async fn engine(client: &Client, intent: OfflineEngineIntent) -> Result<OfflineEngineAnswer, Refused> {
    match client.ask(OfflineIntent::Engine(Box::new(intent))).await? {
        OfflineAnswer::Engine(answer) => Ok(*answer),
        _ => Err(Refused::internal()),
    }
}

/// Ce que la page montre : les titres gardés, et les octets qu'ils occupent.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    pub entries: Vec<OfflineListEntry>,
    pub used_bytes: Option<i64>,
}

/// `List` puis `DiskUsage` (le moteur pas ouvert ici : une liste vide).
pub async fn kept(client: Client) -> Result<Kept, Refused> {
    let entries = match engine(&client, OfflineEngineIntent::List).await? {
        OfflineEngineAnswer::List(entries) => entries,
        _ => return Err(Refused::internal()),
    };
    let used_bytes = match engine(&client, OfflineEngineIntent::DiskUsage).await {
        Ok(OfflineEngineAnswer::DiskUsage(bytes)) => Some(bytes),
        _ => None,
    };
    Ok(Kept { entries, used_bytes })
}

/// Un geste sur un fichier gardé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Pause,
    Resume,
    Cancel,
    Remove,
}

/// « Supprimer après visionnage » d'un fichier gardé (`None` : jamais).
pub async fn set_auto_delete(client: Client, file_id: i64, delay_minutes: Option<i64>) {
    let intent = OfflineEngineIntent::SetAutoDelete {
        file_id,
        enabled: delay_minutes.is_some(),
        delay_minutes,
    };
    let _ = engine(&client, intent).await;
}

pub async fn gesture(client: Client, file_id: i64, gesture: Gesture) {
    let intent = match gesture {
        Gesture::Pause => OfflineEngineIntent::Pause { file_id },
        Gesture::Resume => OfflineEngineIntent::Resume { file_id },
        Gesture::Cancel => OfflineEngineIntent::Cancel { file_id },
        Gesture::Remove => OfflineEngineIntent::Remove { file_id },
    };
    let _ = engine(&client, intent).await;
}
