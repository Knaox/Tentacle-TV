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
    /// La bannière : le titre à reprendre, sinon le dernier gardé — lue sur le disque au chargement.
    pub hero: Option<super::billboard::Hero>,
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
pub fn as_catalog(entry: &OfflineListEntry) -> Option<OfflineCatalogEntry> {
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
    let resume = highlights(&client, &complete, OfflineHighlight::Resume, 12.0).await;
    // Le dernier gardé (`created_at`) : la bannière d'un appareil sans reprise.
    let latest = complete
        .iter()
        .max_by(|a, b| a.created_at.total_cmp(&b.created_at))
        .cloned();
    let hero = match (resume.first(), latest) {
        (Some(entry), _) => Some(super::billboard::Hero::of(entry.clone(), "downloads:heroResume")),
        (None, Some(entry)) => Some(super::billboard::Hero::of(entry, "downloads:heroLatest")),
        (None, None) => None,
    };
    Ok(Catalog {
        complete: complete.len(),
        hero,
        resume,
        next_up: highlights(&client, &complete, OfflineHighlight::NextUp, 12.0).await,
        movies: grouped.groups.movies,
        series: grouped.series,
    })
}

/// `item.json` gardé à côté du média (le `MediaItem` de Jellyfin au moment du transfert).
pub fn item_json(item_id: &str) -> Option<serde_json::Value> {
    let path = driver::disk::media_root()?.join("meta").join(item_id).join("item.json");
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// La photo de ce titre est-elle finie ? Sa fiche s'écrit d'abord, ses images dans les secondes qui suivent.
pub fn photographed(item_id: &str) -> bool {
    const TAKEN: std::time::Duration = std::time::Duration::from_secs(6);
    (driver::disk::media_root())
        .map(|root| root.join("meta").join(item_id).join("item.json"))
        .and_then(|path| std::fs::metadata(path).ok()?.modified().ok()?.elapsed().ok())
        .is_some_and(|age| age > TAKEN)
}

/// Un épisode ? (le moteur dit `episode`, Jellyfin `Episode`).
pub fn is_episode(entry: &OfflineCatalogEntry) -> bool {
    entry
        .kind
        .as_deref()
        .is_some_and(|kind| kind.eq_ignore_ascii_case("episode"))
}

/// La FICHE d'un titre gardé (I-9) : la même qu'en ligne, `/media/…`, que le moteur sert depuis ce que
/// l'appareil garde — un film, ou la SÉRIE d'un épisode.
pub fn detail_route(entry: &OfflineCatalogEntry) -> String {
    match entry.series_id.as_deref().filter(|_| is_episode(entry)) {
        Some(series_id) => format!("/media/{series_id}"),
        None => format!("/media/{}", entry.item_id),
    }
}

/// La fiche d'une série gardée ; sans identifiant de série, la page des épisodes gardés d'avant.
pub fn series_route(group: &OfflineSeriesGroup) -> String {
    match group.series_id.as_deref() {
        Some(series_id) => format!("/media/{series_id}"),
        None => format!("/offline/series/{}", super::parts::urlencode(&group.key)),
    }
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
    if is_episode(entry) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: &str, series: Option<&str>) -> OfflineCatalogEntry {
        serde_json::from_value(serde_json::json!({
            "itemId": "i", "status": "complete", "kind": kind, "title": "T", "seriesName": series,
            "seriesId": series.map(|_| "s"), "seasonId": null, "indexNumber": null,
            "parentIndexNumber": null, "runtimeTicks": null, "played": false, "positionTicks": 0,
            "createdAt": 0, "lastPlayedAt": null
        }))
        .expect("une entrée")
    }

    #[test]
    fn la_fiche_d_un_film_ou_de_la_serie_d_un_episode() {
        assert_eq!(detail_route(&entry("movie", None)), "/media/i");
        assert_eq!(detail_route(&entry("episode", Some("B"))), "/media/s");
        // Jellyfin écrit `Episode`, le moteur `episode` : les deux sont des épisodes.
        assert!(is_episode(&entry("Episode", Some("B"))));
        assert!(!is_episode(&entry("movie", None)));
    }
}
