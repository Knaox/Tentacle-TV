//! LA GALERIE de « Voir les images » (`utils/detailStage.ts` → `detailGallery`,
//! `DetailImageViewer.tsx` → `fullUrl`, `thumbUrl`) : les images de la fiche dans l'ordre de parcours
//! — un épisode commence par SA vignette puis les décors de sa série ; film, série, saison,
//! collection : les décors d'abord, puis l'affiche ; douze au plus. Chaque image a son adresse en
//! pleine définition (un décor en 2560 de large, une affiche en 1800 de haut) et sa vignette (120 de
//! haut).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::library::remote::fetch::Remote;

/// `DETAIL_GALLERY_MAX`.
pub const GALLERY_MAX: usize = 12;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheImage")]
pub struct FicheImage {
    /// `backdrop`, `poster` ou `still` (le mot de l'en-tête : `media:imageKind…`).
    pub kind: String,
    pub url: String,
    pub thumb_url: String,
    /// Largeur sur hauteur attendue (la place réservée avant le décodage).
    pub aspect: f64,
}

/// `DetailImageRef` : une image de Jellyfin, avant son adresse.
#[derive(Clone, Debug, PartialEq)]
pub struct GalleryRef {
    pub item_id: String,
    pub image_type: &'static str,
    pub index: usize,
    pub kind: &'static str,
    pub tag: Option<String>,
    pub aspect: f64,
}

fn backdrops(item_id: &str, tags: &[String]) -> Vec<GalleryRef> {
    tags.iter()
        .enumerate()
        .map(|(index, tag)| GalleryRef {
            item_id: item_id.to_owned(),
            image_type: "Backdrop",
            index,
            kind: "backdrop",
            tag: Some(tag.clone()),
            aspect: 16.0 / 9.0,
        })
        .collect()
}

/// `detailGallery(item)`.
pub fn gallery_refs(item: &MediaItem) -> Vec<GalleryRef> {
    let own = item.backdrop_image_tags.clone().unwrap_or_default();
    let parent = item.parent_backdrop_image_tags.clone().unwrap_or_default();
    let parent_id = item.parent_backdrop_item_id.clone().or_else(|| item.series_id.clone());
    let decor = if !own.is_empty() {
        backdrops(&item.id, &own)
    } else {
        match parent_id {
            Some(parent_id) if !parent.is_empty() => backdrops(&parent_id, &parent),
            _ => Vec::new(),
        }
    };
    let episode = item.r#type == "Episode";
    let primary: Vec<GalleryRef> = item
        .image_tags
        .as_ref()
        .and_then(|tags| tags.get("Primary"))
        .map(|tag| GalleryRef {
            item_id: item.id.clone(),
            image_type: "Primary",
            index: 0,
            kind: if episode { "still" } else { "poster" },
            tag: Some(tag.clone()),
            aspect: if episode { 16.0 / 9.0 } else { 2.0 / 3.0 },
        })
        .into_iter()
        .collect();
    let ordered = if episode {
        [primary, decor].concat()
    } else {
        [decor, primary].concat()
    };
    ordered.into_iter().take(GALLERY_MAX).collect()
}

fn address(remote: &Remote, image: &GalleryRef, size: (&str, &str), quality: &str) -> String {
    let index = image.index.to_string();
    let mut query = vec![size, ("quality", quality), ("index", index.as_str())];
    if let Some(tag) = image.tag.as_deref().filter(|tag| !tag.is_empty()) {
        query.push(("tag", tag));
    }
    remote.jellyfin.url(
        &format!("/Items/{}/Images/{}/{}", image.item_id, image.image_type, image.index),
        &query,
    )
}

/// La galerie avec ses adresses.
pub fn fiche_gallery(remote: &Remote, item: &MediaItem) -> Vec<FicheImage> {
    gallery_refs(item)
        .iter()
        .map(|image| FicheImage {
            kind: image.kind.to_owned(),
            url: if image.aspect >= 1.0 {
                address(remote, image, ("width", "2560"), "92")
            } else {
                address(remote, image, ("height", "1800"), "92")
            },
            thumb_url: address(remote, image, ("height", "120"), "80"),
            aspect: image.aspect,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("un titre")
    }

    #[test]
    fn un_film_ses_decors_puis_son_affiche() {
        let film = item(json!({ "Id": "f", "Name": "n", "Type": "Movie",
            "ImageTags": { "Primary": "p" }, "BackdropImageTags": ["b0", "b1"] }));
        let refs = gallery_refs(&film);
        let kinds: Vec<_> = refs.iter().map(|image| (image.kind, image.index)).collect();
        assert_eq!(kinds, vec![("backdrop", 0), ("backdrop", 1), ("poster", 0)]);
    }

    #[test]
    fn un_episode_sa_vignette_puis_les_decors_de_sa_serie() {
        let episode = item(json!({ "Id": "e", "Name": "n", "Type": "Episode", "SeriesId": "s",
            "ImageTags": { "Primary": "p" }, "ParentBackdropImageTags": ["b0"] }));
        let refs = gallery_refs(&episode);
        assert_eq!(refs[0].kind, "still");
        assert_eq!((refs[1].item_id.as_str(), refs[1].kind), ("s", "backdrop"));
    }

    #[test]
    fn douze_au_plus() {
        let tags: Vec<String> = (0..20).map(|n| format!("b{n}")).collect();
        let film = item(json!({ "Id": "f", "Name": "n", "Type": "Movie", "BackdropImageTags": tags }));
        assert_eq!(gallery_refs(&film).len(), GALLERY_MAX);
    }
}
