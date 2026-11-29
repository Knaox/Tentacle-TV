//! QUELLE IMAGE une carte montre : la vignette 16:9, l'affiche 2:3, le logo.
//! Portage à l'identique de `packages/shared/src/utils/cardImage.ts` et
//! `logoImage.ts`. Le cœur dit l'item et le type d'image ; l'adresse (taille,
//! qualité, densité d'écran) reste à la plateforme.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResolvedCardImage {
    /// L'item qui porte l'image (le titre, sa série, son parent).
    pub id: String,
    /// « Primary » ou « Backdrop ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub r#type: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tag: Option<String>,
}

fn image(id: &str, r#type: &'static str, tag: Option<&str>) -> ResolvedCardImage {
    ResolvedCardImage {
        id: id.to_owned(),
        r#type,
        tag: tag.map(str::to_owned),
    }
}

/// Un texte non vide (ce que JavaScript tient pour vrai).
fn filled(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|text| !text.is_empty())
}

fn primary_tag(item: &MediaItem) -> Option<&str> {
    filled(item.image_tags.as_ref().and_then(|tags| tags.get("Primary")))
}

/// L'affiche du titre lui-même : avec son étiquette ; sans étiquette CONNUE
/// (`ImageTags` dit, sans `Primary`) : aucune ; `ImageTags` absent : on tente.
fn own_primary(item: &MediaItem) -> Option<ResolvedCardImage> {
    match (primary_tag(item), &item.image_tags) {
        (Some(tag), _) => Some(image(&item.id, "Primary", Some(tag))),
        (None, Some(_)) => None,
        (None, None) => Some(image(&item.id, "Primary", None)),
    }
}

fn series_primary(item: &MediaItem, series_id: &str) -> ResolvedCardImage {
    image(series_id, "Primary", filled(item.series_primary_image_tag.as_ref()))
}

/// La vignette 16:9 : un épisode montre son image, sinon son fond, celui de
/// son parent, l'affiche de sa série ; les autres leur fond, sinon leur affiche.
pub fn resolve_banner_image(item: &MediaItem) -> Option<ResolvedCardImage> {
    let backdrop_tag = filled(item.backdrop_image_tags.as_ref().and_then(|tags| tags.first()));
    if item.r#type != "Episode" {
        return match backdrop_tag {
            Some(tag) => Some(image(&item.id, "Backdrop", Some(tag))),
            None => own_primary(item),
        };
    }
    if let Some(tag) = primary_tag(item) {
        return Some(image(&item.id, "Primary", Some(tag)));
    }
    if let Some(tag) = backdrop_tag {
        return Some(image(&item.id, "Backdrop", Some(tag)));
    }
    if let Some(tag) = filled(item.parent_backdrop_image_tags.as_ref().and_then(|tags| tags.first())) {
        let id = item
            .parent_backdrop_item_id
            .as_deref()
            .or(item.series_id.as_deref())
            .unwrap_or(&item.id);
        return Some(image(id, "Backdrop", Some(tag)));
    }
    match filled(item.series_id.as_ref()) {
        Some(series_id) => Some(series_primary(item, series_id)),
        None => own_primary(item),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PosterImageMode {
    #[default]
    Auto,
    /// Un épisode montre l'affiche de sa SÉRIE.
    Series,
}

/// L'affiche 2:3.
pub fn resolve_poster_image(item: &MediaItem, mode: PosterImageMode) -> Option<ResolvedCardImage> {
    if item.r#type == "Episode" {
        let series_id = filled(item.series_id.as_ref());
        if let (PosterImageMode::Series, Some(series_id)) = (mode, series_id) {
            return Some(series_primary(item, series_id));
        }
        if let Some(tag) = primary_tag(item) {
            return Some(image(&item.id, "Primary", Some(tag)));
        }
        if let Some(series_id) = series_id {
            return Some(series_primary(item, series_id));
        }
    }
    own_primary(item)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResolvedLogoImage {
    pub id: String,
    pub tag: String,
}

/// Le logo d'un titre : le sien, sinon celui dont il hérite (sa série).
pub fn resolve_logo_image(item: &MediaItem) -> Option<ResolvedLogoImage> {
    let logo = |id: &str, tag: &str| ResolvedLogoImage {
        id: id.to_owned(),
        tag: tag.to_owned(),
    };
    if let Some(own) = filled(item.image_tags.as_ref().and_then(|tags| tags.get("Logo"))) {
        return Some(logo(&item.id, own));
    }
    match (
        filled(item.parent_logo_item_id.as_ref()),
        filled(item.parent_logo_image_tag.as_ref()),
    ) {
        (Some(id), Some(tag)) => Some(logo(id, tag)),
        _ => None,
    }
}
