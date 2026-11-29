//! Ce que le catalogue de l'appareil MONTRE — `useOfflineHome` de la référence : les titres gardés
//! COMPLETS, rangés par le moteur (`groupEntries` : films et séries ; `highlights` : « Reprendre »,
//! « Épisode suivant » — la bannière locale n'est pas faite), et les images gardées à côté (`meta/<id>/…`).
use std::path::PathBuf;

use tentacle_client::{
    Client, OfflineAnswer, OfflineCatalogAnswer, OfflineCatalogEntry, OfflineCatalogIntent, OfflineHighlight,
    OfflineIntent, OfflineListEntry, OfflineSeriesGroup, OfflineStatus, Refused,
};
use tentacle_gpui_kit::images::file_url;

use crate::driver;

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    /// Les titres complets (la page vide se décide là).
    pub complete: usize,
    pub resume: Vec<OfflineCatalogEntry>,
    pub next_up: Vec<OfflineCatalogEntry>,
    pub movies: Vec<OfflineCatalogEntry>,
    pub series: Vec<OfflineSeriesGroup>,
}

async fn catalog(client: &Client, intent: OfflineCatalogIntent) -> Result<OfflineCatalogAnswer, Refused> {
    match client.ask(OfflineIntent::Catalog(Box::new(intent))).await? {
        OfflineAnswer::Catalog(answer) => Ok(*answer),
        _ => Err(Refused::internal()),
    }
}

/// Une ligne du moteur, telle que le catalogue la lit (les mêmes champs, `camelCase`).
fn as_catalog(entry: &OfflineListEntry) -> Option<OfflineCatalogEntry> {
    serde_json::to_value(entry)
        .ok()
        .and_then(|value| serde_json::from_value(value).ok())
}

async fn highlights(
    client: &Client,
    entries: &[OfflineCatalogEntry],
    pick: OfflineHighlight,
    max: f64,
) -> Vec<OfflineCatalogEntry> {
    let intent = OfflineCatalogIntent::Highlights {
        entries: entries.to_vec(),
        pick,
        max,
    };
    match catalog(client, intent).await {
        Ok(OfflineCatalogAnswer::Highlights(found)) => found,
        _ => Vec::new(),
    }
}

/// Le catalogue de l'appareil (`useOfflineHome`, sans recherche ni filtre).
pub async fn load(client: Client) -> Result<Catalog, Refused> {
    let kept = crate::ask::kept(client.clone()).await?;
    let complete: Vec<OfflineCatalogEntry> = kept
        .entries
        .iter()
        .filter(|entry| entry.file.status == OfflineStatus::Complete)
        .filter_map(as_catalog)
        .collect();
    let grouped = match catalog(
        &client,
        OfflineCatalogIntent::GroupEntries {
            entries: complete.clone(),
        },
    )
    .await?
    {
        OfflineCatalogAnswer::GroupEntries(grouped) => *grouped,
        _ => return Err(Refused::internal()),
    };
    Ok(Catalog {
        complete: complete.len(),
        resume: highlights(&client, &complete, OfflineHighlight::Resume, 12.0).await,
        next_up: highlights(&client, &complete, OfflineHighlight::NextUp, 12.0).await,
        movies: grouped.groups.movies,
        series: grouped.series,
    })
}

/// La première image gardée de ce titre parmi `names`, en adresse `file://` pour `ImageBox`.
pub fn art(item_id: &str, names: &[&str]) -> Option<String> {
    let root: PathBuf = driver::disk::media_root()?;
    names
        .iter()
        .map(|name| root.join("meta").join(item_id).join(name))
        .find(|path| path.is_file())
        .map(|path| file_url(&path))
}

/// L'affiche 2:3 d'un film ; d'une série, celle de la série (`series-primary.jpg`).
pub fn poster(item_id: &str) -> Option<String> {
    art(item_id, &["primary.jpg"])
}

pub fn series_poster(item_id: &str) -> Option<String> {
    art(item_id, &["series-primary.jpg", "primary.jpg"])
}

/// L'image 16:9 d'une vignette (`EPISODE_ART` / `MOVIE_ART`).
pub fn still(entry: &OfflineCatalogEntry) -> Option<String> {
    if entry.kind.as_deref() == Some("Episode") {
        art(&entry.item_id, &["primary.jpg", "backdrop.jpg"])
    } else {
        art(&entry.item_id, &["backdrop.jpg", "primary.jpg"])
    }
}

/// La part vue d'un titre entamé (0 → 1), `None` s'il n'est pas commencé.
pub fn progress(entry: &OfflineCatalogEntry) -> Option<f32> {
    let total = entry.runtime_ticks.filter(|ticks| *ticks > 0.0)?;
    (entry.position_ticks > 0.0 && !entry.played).then(|| (entry.position_ticks / total).clamp(0.0, 1.0) as f32)
}
