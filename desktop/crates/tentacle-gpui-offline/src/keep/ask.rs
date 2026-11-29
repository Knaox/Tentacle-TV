//! Ce que la feuille DEMANDE au moteur : le plan (ce que garder coûterait, ce qu'on peut choisir),
//! puis la mise en file. Le moteur lit le titre, bâtit le lot, refuse faute de place.
use tentacle_client::{
    Client, OfflineAnswer, OfflineIntent, OfflineTitleAnswer, OfflineTitleIntent, OfflineTitleKept, OfflineTitlePlan,
    Refused,
};

async fn title(client: &Client, intent: OfflineTitleIntent) -> Result<OfflineTitleAnswer, Refused> {
    match client.ask(OfflineIntent::Title(Box::new(intent))).await? {
        OfflineAnswer::Title(answer) => Ok(*answer),
        _ => Err(Refused::internal()),
    }
}

/// Les choix d'un garder : la variante (`original`, `light`), la qualité de l'Allégé, la suppression.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choices {
    pub light: bool,
    pub preset: Option<String>,
    /// Supprimer après visionnage : le délai en minutes (0 = aussitôt) ; `None` : jamais.
    pub delete_after: Option<i64>,
}

impl Choices {
    fn variant(&self) -> String {
        if self.light { "light" } else { "original" }.to_owned()
    }
}

/// `offline.keepTitlePlan`.
pub async fn plan(
    client: Client,
    item_id: String,
    choices: Choices,
    lang: String,
) -> Result<OfflineTitlePlan, Refused> {
    let intent = OfflineTitleIntent::KeepTitlePlan {
        item_id,
        variant: choices.variant(),
        preset: choices.preset.clone().filter(|_| choices.light),
        lang: Some(lang),
    };
    match title(&client, intent).await? {
        OfflineTitleAnswer::KeepTitlePlan(plan) => Ok(plan),
        _ => Err(Refused::internal()),
    }
}

/// `offline.keepTitle` : le lot part en file, ou il est refusé faute de place (`accepted: false`).
pub async fn keep(
    client: Client,
    item_id: String,
    choices: Choices,
    free_bytes: i64,
    lang: String,
) -> Result<OfflineTitleKept, Refused> {
    let intent = OfflineTitleIntent::KeepTitle {
        item_id,
        variant: choices.variant(),
        preset: choices.preset.clone().filter(|_| choices.light),
        free_bytes,
        auto_delete_after_watch: choices.delete_after.is_some(),
        auto_delete_delay_minutes: choices.delete_after,
        audio_stream_index: None,
        lang: Some(lang),
    };
    match title(&client, intent).await? {
        OfflineTitleAnswer::KeepTitle(kept) => Ok(kept),
        _ => Err(Refused::internal()),
    }
}
