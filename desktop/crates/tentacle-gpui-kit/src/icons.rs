//! LA porte des icônes, pour tous les axes : `shell::icon(Icon::Heart, px(20.0), couleur)`.
//!
//! AJOUTER UNE ICÔNE = POSER SON FICHIER dans `assets/icons/` — `build.rs` en
//! fait une variante de `Icon` (`heart-fill.svg` → `Icon::HeartFill`,
//! `caret_down-bold.svg` → `Icon::CaretDownBold`, `-regular` tombe). Les
//! icônes du web sont celles de Phosphor, cadre 256, graisses `regular`,
//! `fill` et `bold` : `node tools/phosphor_icons.mjs <defs> assets/icons
//! Heart:fill …` les extrait telles quelles. Un SVG à soi (cadre et tracés
//! quelconques) se pose de la même façon.
//!
//! GPUI dessine un `svg()` en MASQUE teinté par la couleur donnée — comme
//! `fill="currentColor"` sur le web : une seule couleur par icône. Une image
//! en couleurs (le logo) passe par `img()` : `shell::logo`.

use std::borrow::Cow;

use anyhow::Result;
use gpui::{
    App, AssetSource, Entity, Global, ImageSource, Img, Pixels, Resource, RetainAllImageCache, Rgba, SharedString, Svg,
    img, prelude::*, svg,
};

// `Icon`, `Icon::path` et la table `ASSETS` — écrits par `build.rs`.
include!(concat!(env!("OUT_DIR"), "/icons.rs"));

/// La source des actifs de l'application (`Application::with_assets`).
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(ASSETS
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ASSETS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}

/// Une icône de `size` points de côté, à la couleur donnée.
pub fn icon(which: Icon, size: Pixels, color: Rgba) -> Svg {
    svg().path(which.path()).size(size).flex_none().text_color(color)
}

/// Le logo du poulpe, en couleurs.
pub fn logo(size: Pixels) -> Img {
    img(ImageSource::Resource(Resource::Embedded(
        Icon::TentacleLogo.path().into(),
    )))
    .size(size)
    .flex_none()
}

struct MascotCache(Entity<RetainAllImageCache>);

impl Global for MascotCache {}

/// La mascotte EN COULEURS dans une PAGE (`TentacleSvg` du web), de `size` points de côté. Le
/// cache d'images des pages (les affiches) refuse une image embarquée : la mascotte passe par un
/// cache à elle, qui ne garde qu'elle. (Dans la barre du haut, hors page : `logo` suffit.)
pub fn mascot(size: Pixels, cx: &mut App) -> Img {
    if !cx.has_global::<MascotCache>() {
        let cache = RetainAllImageCache::new(cx);
        cx.set_global(MascotCache(cache));
    }
    logo(size).image_cache(&cx.global::<MascotCache>().0)
}
