//! LES IMAGES d'un titre gardé, prises par l'HÔTE comme sous CEF (`offline/core/snapshot.cpp`,
//! `offline-core/src/core/snapshot.ts`) : une fois le média confié au pilote, l'affiche du titre, le
//! décor et le logo (ceux de la SÉRIE pour un épisode) et l'affiche de la série, rangés sous
//! `meta/<itemId>/` du dossier des médias — ce que lisent la vignette d'une ligne et, demain, la fiche
//! hors ligne. Au mieux : une image qui manque ne bloque rien. Les fiches JSON aussi (`item.json`,
//! `series.json`, `season.json`, champs de `snapshot.cpp`) : la fiche hors ligne les lit. Les
//! segments et le trickplay de la photo ne sont PAS repris ici (écrit au rapport).
use std::path::{Path, PathBuf};

/// Les champs de la fiche d'un titre (`kItemFields` : en lecture locale, elle remplace celle du serveur).
const ITEM_FIELDS: &str = "Overview,Genres,Taglines,MediaSources,MediaStreams,People,Studios,ProviderIds,Chapters,ParentId,Trickplay,RemoteTrailers,SeriesId,SeasonId,Status";
/// Ceux de la série et de la saison (`kParentFields`).
const PARENT_FIELDS: &str = "Overview,Genres,People,Studios,Taglines,ProviderIds";

/// Les octets d'une image au plus (`kMaxJsonBytes` de la référence : 8 Mio).
const MAX_BYTES: usize = 8 * 1024 * 1024;

/// L'identifiant du titre d'après le chemin du `.part` (`media/<itemId>/…`).
pub fn item_of(part_path: &str) -> Option<String> {
    let mut parts = part_path.split(['/', '\\']);
    parts.find(|part| *part == "media")?;
    parts.next().filter(|id| !id.is_empty()).map(str::to_owned)
}

/// La base des images d'après l'adresse du média : le relais Jellyfin du serveur quand le média vient
/// du serveur (`/api/downloads/…` → `/api/jellyfin`), sinon Jellyfin (jusqu'à `/Videos/` ou `/Items/`).
pub fn base_of(url: &str) -> Option<String> {
    if let Some(at) = url.find("/api/downloads/") {
        return Some(format!("{}/api/jellyfin", &url[..at]));
    }
    ["/Videos/", "/Items/", "/videos/"]
        .iter()
        .find_map(|cut| url.find(cut))
        .map(|at| url[..at].to_owned())
}

/// Ce qu'il faut prendre : (adresse, chemin relatif sous `meta/<id>/`).
pub fn plan(base: &str, item_id: &str, series_id: Option<&str>, season_id: Option<&str>) -> Vec<(String, String)> {
    let visual = series_id.unwrap_or(item_id);
    let mut wanted = vec![
        (
            format!("{base}/Items/{item_id}?fields={ITEM_FIELDS}"),
            "item.json".to_owned(),
        ),
        (
            format!("{base}/Items/{item_id}/Images/Primary?maxWidth=600&quality=90&format=Jpg"),
            "primary.jpg".to_owned(),
        ),
        (
            format!("{base}/Items/{visual}/Images/Backdrop?maxWidth=1280&quality=90&format=Jpg"),
            "backdrop.jpg".to_owned(),
        ),
        (
            format!("{base}/Items/{visual}/Images/Logo?maxWidth=800&format=Png"),
            "logo.png".to_owned(),
        ),
    ];
    for (parent, name) in [(series_id, "series.json"), (season_id, "season.json")] {
        if let Some(parent) = parent {
            wanted.push((format!("{base}/Items/{parent}?fields={PARENT_FIELDS}"), name.to_owned()));
        }
    }
    if let Some(series) = series_id {
        wanted.push((
            format!("{base}/Items/{series}/Images/Primary?maxWidth=600&quality=90&format=Jpg"),
            "series-primary.jpg".to_owned(),
        ));
    }
    wanted
}

/// Déjà pris (la fiche du titre est là, `snapshot_exists` du moteur) : rien à refaire.
pub fn taken(root: &Path, item_id: &str) -> bool {
    root.join("meta").join(item_id).join("item.json").exists()
}

/// Prend les images, au mieux. Les en-têtes sont ceux du média (le jeton y est, jamais ailleurs).
pub async fn take(
    http: reqwest::Client,
    headers: Vec<(String, String)>,
    root: PathBuf,
    item_id: String,
    wanted: Vec<(String, String)>,
) {
    let dir = root.join("meta").join(&item_id);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    for (url, name) in wanted {
        let mut request = http.get(&url);
        for (header, value) in &headers {
            request = request.header(header, value);
        }
        let Ok(response) = request.send().await else {
            continue;
        };
        if !response.status().is_success() {
            continue;
        }
        let Ok(bytes) = response.bytes().await else {
            continue;
        };
        if bytes.is_empty() || bytes.len() > MAX_BYTES {
            continue;
        }
        // Écrite à côté puis renommée : une vignette ne lit jamais une image à moitié écrite.
        let partial = dir.join(format!("{name}.part"));
        if std::fs::write(&partial, &bytes).is_ok() {
            let _ = std::fs::rename(&partial, dir.join(&name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_titre_et_la_base_se_lisent_dans_la_demande() {
        assert_eq!(item_of("media/abc/original-abc.mp4").as_deref(), Some("abc"));
        assert_eq!(item_of("/x/downloads/media/abc/f.mp4").as_deref(), Some("abc"));
        assert_eq!(item_of("other/abc.mp4"), None);
        assert_eq!(
            base_of("http://h:1/api/jellyfin/Videos/abc/stream?static=true").as_deref(),
            Some("http://h:1/api/jellyfin")
        );
        assert_eq!(
            base_of("http://h:1/api/downloads/original/abc").as_deref(),
            Some("http://h:1/api/jellyfin")
        );
    }

    #[test]
    fn un_episode_prend_le_decor_et_le_logo_de_sa_serie() {
        let wanted = plan("B", "ep", Some("se"), Some("sa"));
        assert!(wanted[0].0.starts_with("B/Items/ep?fields=Overview,"));
        assert!(wanted[1].0.starts_with("B/Items/ep/Images/Primary"));
        assert!(wanted[2].0.starts_with("B/Items/se/Images/Backdrop"));
        let names: Vec<_> = wanted.iter().map(|(_, name)| name.as_str()).collect();
        assert!(names.contains(&"series.json") && names.contains(&"season.json"));
        assert_eq!(wanted.len(), 7);
        assert_eq!(plan("B", "film", None, None).len(), 4);
    }
}
