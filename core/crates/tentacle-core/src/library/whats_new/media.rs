//! LES VRAIES IMAGES des scènes (`sceneMedia.ts` de l'ancien web, J-4) : les affiches que
//! l'accueil a déjà lues (à la une, reprises, déjà vus), dédoublonnées, et le décor du premier
//! titre à la une. Les adresses viennent d'ici, jamais d'un écran ; mêmes recettes que les cartes
//! (affiche 450 de haut, décor 1280 de large) — ce que l'accueil a montré sort du cache d'images.
//! Une lecture qui échoue n'est qu'une source de moins : les scènes retombent sur leurs aplats.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::{ImageBox, card_image_url, image_url_boxed, logo_image_url};
use crate::library::detail::images::{PosterImageMode, resolve_logo_image, resolve_poster_image};
use crate::library::remote::fetch::Remote;
use crate::library::remote::home;

/// Hauteur d'une affiche de scène (en pixels réels), largeur d'un décor.
const POSTER_HEIGHT: u32 = 450;
const BACKDROP_WIDTH: u32 = 1280;
const LOGO_HEIGHT: u32 = 160;
/// Au-delà, une scène n'en montre pas plus.
const POSTERS_MAX: usize = 16;

/// Une vraie affiche de la bibliothèque.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WhatsNewScenePoster")]
pub struct ScenePoster {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub rating: Option<f64>,
    pub url: String,
    /// 0..100 : la reprise en cours.
    pub progress: Option<f64>,
    /// Son décor (16:9), s'il en a un.
    pub backdrop_url: Option<String>,
}

/// Ce que les scènes montrent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WhatsNewSceneMedia")]
pub struct SceneMedia {
    pub posters: Vec<ScenePoster>,
    /// Le décor du premier titre à la une, son titre et son logo.
    pub backdrop_url: Option<String>,
    pub backdrop_title: Option<String>,
    pub logo_url: Option<String>,
}

fn backdrop_of(remote: &Remote, item: &MediaItem) -> Option<String> {
    let tag = item.backdrop_image_tags.as_ref()?.first()?;
    let size = ImageBox::width(BACKDROP_WIDTH);
    Some(image_url_boxed(
        &remote.jellyfin,
        &item.id,
        "Backdrop",
        size,
        Some(80),
        Some(tag),
    ))
}

fn poster_of(remote: &Remote, item: &MediaItem) -> Option<ScenePoster> {
    let image = resolve_poster_image(item, PosterImageMode::Series)?;
    Some(ScenePoster {
        id: item.id.clone(),
        title: item.series_name.clone().unwrap_or_else(|| item.name.clone()),
        year: item.production_year,
        rating: item.community_rating,
        url: card_image_url(&remote.jellyfin, &image, POSTER_HEIGHT, Some(90)),
        progress: item.user_data.as_ref().and_then(|data| data.played_percentage),
        backdrop_url: backdrop_of(remote, item),
    })
}

/// Les affiches, sans doublon, dans l'ordre des sources ; le décor du premier titre à la une.
pub fn compose(remote: &Remote, sources: &[Vec<MediaItem>]) -> SceneMedia {
    // Sans doublon de TITRE ni d'IMAGE : les épisodes d'une série prennent l'affiche de la série.
    let mut seen = BTreeSet::new();
    let mut posters = Vec::new();
    for item in sources.iter().flatten() {
        if posters.len() >= POSTERS_MAX || !seen.insert(item.id.clone()) {
            continue;
        }
        if let Some(poster) = poster_of(remote, item).filter(|poster| seen.insert(poster.url.clone())) {
            posters.push(poster);
        }
    }
    let hero = sources.first().and_then(|featured| featured.first());
    SceneMedia {
        posters,
        backdrop_url: hero.and_then(|item| backdrop_of(remote, item)),
        backdrop_title: hero.map(|item| item.name.clone()),
        logo_url: hero
            .and_then(resolve_logo_image)
            .map(|logo| logo_image_url(&remote.jellyfin, &logo, LOGO_HEIGHT, Some(90))),
    }
}

/// Les images des scènes ; sans session, rien (les scènes ont leurs aplats).
pub async fn scene_media(context: &CoreContext) -> SceneMedia {
    let Ok(remote) = Remote::open(context) else {
        return SceneMedia::default();
    };
    let (featured, resume, watched) = (
        home::featured(&remote).await.unwrap_or_default(),
        home::resume(&remote).await.unwrap_or_default(),
        home::watched(&remote).await.unwrap_or_default(),
    );
    compose(&remote, &[featured, resume, watched])
}
