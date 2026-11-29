//! L'ADRESSE d'une image de carte — `buildImageUrl` de l'api-client
//! (`jellyfin/urlBuilder.ts`) : `…/Items/<id>/Images/<type>?maxHeight=…&quality=…&tag=…`,
//! par la route de la session (Jellyfin en direct, ou le relais du serveur ;
//! jamais de jeton dans l'adresse : Jellyfin sert ses images sans lui).
//!
//! La taille est demandée en pixels RÉELS (la plateforme a déjà compté la
//! densité de son écran) : l'écran dit la hauteur à laquelle il dessine.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::JellyfinClient;
use crate::library::detail::images::{ResolvedCardImage, ResolvedLogoImage};

/// Les tailles que l'écran demande (hauteurs en pixels réels).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardImageSizes {
    pub poster_height: u32,
    pub banner_height: u32,
    pub logo_height: u32,
    /// 1 à 100 ; `null` : celle de Jellyfin.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub quality: Option<u32>,
}

/// La boîte demandée à Jellyfin : une largeur ou une hauteur maximales (0 : pas de borne).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageBox {
    pub width: u32,
    pub height: u32,
}

impl ImageBox {
    pub const fn height(height: u32) -> Self {
        Self { width: 0, height }
    }

    pub const fn width(width: u32) -> Self {
        Self { width, height: 0 }
    }
}

/// `…/Items/<id>/Images/<kind>?maxWidth=…&maxHeight=…&quality=…&tag=…`, dans cet ordre.
pub fn image_url_boxed(
    jellyfin: &JellyfinClient,
    id: &str,
    kind: &str,
    size: ImageBox,
    quality: Option<u32>,
    tag: Option<&str>,
) -> String {
    let (width, height) = (size.width.to_string(), size.height.to_string());
    let quality = quality.map(|quality| quality.to_string());
    let mut query: Vec<(&str, &str)> = Vec::new();
    if size.width > 0 {
        query.push(("maxWidth", &width));
    }
    if size.height > 0 {
        query.push(("maxHeight", &height));
    }
    if let Some(quality) = quality.as_deref() {
        query.push(("quality", quality));
    }
    if let Some(tag) = tag.filter(|tag| !tag.is_empty()) {
        query.push(("tag", tag));
    }
    jellyfin.url(&format!("/Items/{id}/Images/{kind}"), &query)
}

pub fn card_image_url(
    jellyfin: &JellyfinClient,
    image: &ResolvedCardImage,
    height: u32,
    quality: Option<u32>,
) -> String {
    let size = ImageBox::height(height);
    image_url_boxed(jellyfin, &image.id, image.r#type, size, quality, image.tag.as_deref())
}

pub fn logo_image_url(
    jellyfin: &JellyfinClient,
    logo: &ResolvedLogoImage,
    height: u32,
    quality: Option<u32>,
) -> String {
    image_url_boxed(
        jellyfin,
        &logo.id,
        "Logo",
        ImageBox::height(height),
        quality,
        Some(&logo.tag),
    )
}

/// La largeur de la source du HALO d'une bannière (`HALO_SOURCE_WIDTH` de `HeroAmbilight.tsx`) :
/// dérisoire exprès — agrandie une quinzaine de fois, l'image n'est plus qu'un champ de couleurs,
/// le flou n'a plus qu'à finir le lissage — et sa qualité.
pub const HALO_SOURCE_WIDTH: u32 = 128;
pub const HALO_QUALITY: u32 = 70;

/// La source du halo : l'image donnée, réduite à `HALO_SOURCE_WIDTH` de large.
pub fn halo_image_url(jellyfin: &JellyfinClient, id: &str, kind: &str, tag: Option<&str>) -> String {
    image_url_boxed(
        jellyfin,
        id,
        kind,
        ImageBox::width(HALO_SOURCE_WIDTH),
        Some(HALO_QUALITY),
        tag,
    )
}
