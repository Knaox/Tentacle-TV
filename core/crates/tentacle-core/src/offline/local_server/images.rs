//! Les IMAGES gardées, par leur adresse `file://` : la disposition de la photo d'un titre
//! (`meta/<itemId>/{primary.jpg, backdrop.jpg, logo.png, series-primary.jpg}` — le décor et le logo
//! d'un épisode sont ceux de SA SÉRIE) et les photos des personnes (`meta/people/<id>.jpg`).
//! Une image que l'appareil ne garde pas n'a pas d'adresse : jamais une adresse du serveur hors ligne.

use super::items::Local;
use crate::offline::engine::paths::safe_join;

/// Le fichier (relatif au volume) de l'image `kind` de `owner`, s'il est sur le disque.
pub fn image_file(local: &Local, owner: &str, kind: &str) -> Option<String> {
    let exists = |rel: String| {
        safe_join(&local.volume, &rel)
            .ok()
            .filter(|target| local.volume.files.exists(target))
    };
    let kind = kind.to_ascii_lowercase();
    // Une personne : sa photo, partagée entre les titres.
    if kind == "primary"
        && let Some(found) = exists(format!("meta/people/{owner}.jpg"))
    {
        return Some(found);
    }
    // Le titre gardé lui-même.
    if local.find(owner).is_some() {
        let name = match kind.as_str() {
            "primary" | "thumb" => "primary.jpg",
            "backdrop" | "art" | "banner" => "backdrop.jpg",
            "logo" => "logo.png",
            _ => return None,
        };
        return exists(format!("meta/{owner}/{name}")).or_else(|| {
            (kind == "thumb")
                .then(|| exists(format!("meta/{owner}/backdrop.jpg")))
                .flatten()
        });
    }
    // Une série ou une saison d'épisodes gardés : les images de la série, photographiées avec eux.
    let names: &[&str] = match kind.as_str() {
        "primary" => &["series-primary.jpg"],
        "backdrop" | "art" | "banner" | "thumb" => &["backdrop.jpg"],
        "logo" => &["logo.png"],
        _ => return None,
    };
    local
        .kept
        .iter()
        .filter(|kept| kept.series_id.as_deref() == Some(owner) || kept.season_id.as_deref() == Some(owner))
        .find_map(|kept| {
            names
                .iter()
                .find_map(|name| exists(format!("meta/{}/{name}", kept.item_id)))
        })
}

/// L'adresse `file://` d'un chemin du disque (`%`, espaces, `#`, `?` échappés : le pendant du
/// décodage du chargeur d'images du bureau).
pub fn file_url(path: &str) -> String {
    // Un téléphone donne son dossier en `file://…`, déjà échappé : l'adresse est faite.
    if path.starts_with("file://") {
        return path.to_owned();
    }
    let text = path.replace('\\', "/");
    let mut out = String::from("file://");
    if !text.starts_with('/') {
        out.push('/');
    }
    for ch in text.chars() {
        match ch {
            '%' => out.push_str("%25"),
            ' ' => out.push_str("%20"),
            '#' => out.push_str("%23"),
            '?' => out.push_str("%3F"),
            other => out.push(other),
        }
    }
    out
}

/// `/Items/<id>/Images/<Type>[/<index>]` → `(id, Type)`.
pub fn image_path_parts(path: &str) -> Option<(&str, &str)> {
    let mut parts = path.trim_start_matches('/').split('/');
    let (items, id, images, kind) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    (items.eq_ignore_ascii_case("items") && images.eq_ignore_ascii_case("images")).then_some((id, kind))
}
