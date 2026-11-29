//! LA BANNIÈRE de l'accueil (le héros) — quels titres elle montre, avec quelle
//! image, et quels modes le réglage offre. Portage à l'identique de
//! `packages/shared/src/hero/{heroImage,heroPick,heroModes}.ts` — hors
//! `topRecoHeroItems`, qui lit la page des recommandations (axe découverte).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;

/// Une image possible pour la bannière d'un titre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HeroImageRef {
    /// L'item qui porte l'image.
    pub id: String,
    /// « Backdrop », « Thumb » ou « Primary ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub r#type: crate::wire::FixedStr,
    pub tag: String,
}

fn filled(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|text| !text.is_empty())
}

/// Le premier élément d'une liste, s'il n'est pas vide (`firstTag` rend le
/// premier tel quel ; vide, il ne vaut rien pour les tests qui suivent).
fn first_tag(tags: Option<&Vec<String>>) -> Option<&str> {
    filled(tags.and_then(|tags| tags.first()))
}

/// Les images possibles, de la meilleure à la moins bonne : le fond (celui
/// du parent d'abord pour un épisode), la vignette, l'affiche, celle de la série.
pub fn hero_image_candidates(item: &MediaItem) -> Vec<HeroImageRef> {
    let image = |id: &str, r#type, tag: &str| HeroImageRef {
        id: id.to_owned(),
        r#type,
        tag: tag.to_owned(),
    };
    let episode = item.r#type == "Episode";
    let parent_id = item
        .parent_backdrop_item_id
        .as_deref()
        .or(if episode { item.series_id.as_deref() } else { None })
        .filter(|id| !id.is_empty());
    let parent = match (first_tag(item.parent_backdrop_image_tags.as_ref()), parent_id) {
        (Some(tag), Some(id)) => Some(image(id, "Backdrop", tag)),
        _ => None,
    };
    let own = first_tag(item.backdrop_image_tags.as_ref()).map(|tag| image(&item.id, "Backdrop", tag));
    let mut out = Vec::new();
    if episode {
        out.extend(parent);
        out.extend(own);
    } else {
        out.extend(own);
        out.extend(parent.filter(|parent| parent.id != item.id));
    }
    let tag_of = |name: &str| filled(item.image_tags.as_ref().and_then(|tags| tags.get(name)));
    if let Some(thumb) = tag_of("Thumb") {
        out.push(image(&item.id, "Thumb", thumb));
    }
    if let Some(primary) = tag_of("Primary") {
        out.push(image(&item.id, "Primary", primary));
    }
    if episode
        && let (Some(series_id), Some(tag)) = (
            filled(item.series_id.as_ref()),
            filled(item.series_primary_image_tag.as_ref()),
        )
    {
        out.push(image(series_id, "Primary", tag));
    }
    out
}

pub fn has_hero_image(item: &MediaItem) -> bool {
    !hero_image_candidates(item).is_empty()
}

/// La clé d'une image (pour retenir celles qui n'ont pas chargé).
pub fn hero_image_key(image: &HeroImageRef) -> String {
    format!("{}/{}", image.id, image.r#type)
}

/// La meilleure image qui n'a pas ÉCHOUÉ ; `None` : plus aucune.
pub fn hero_image_for(item: &MediaItem, failed: &[String]) -> Option<HeroImageRef> {
    hero_image_candidates(item)
        .into_iter()
        .find(|image| !failed.contains(&hero_image_key(image)))
}

pub const HERO_MODES: [&str; 6] = ["resume", "random", "reco", "recoMovies", "recoSeries", "fixed"];
pub const HERO_RECO_KINDS_CAPABILITY: &str = "home.heroRecoKinds";
pub const HERO_MEDIA_MAX: usize = 5;

pub fn is_hero_mode(value: &str) -> bool {
    HERO_MODES.contains(&value)
}

/// Le genre de recommandations d'un mode : « all », « movie », « tv » ;
/// `None` : le mode ne lit pas les recommandations.
pub fn reco_hero_kind_of(mode: Option<&str>) -> Option<&'static str> {
    match mode? {
        "reco" => Some("all"),
        "recoMovies" => Some("movie"),
        "recoSeries" => Some("tv"),
        _ => None,
    }
}

/// Les modes que le réglage offre : « films » et « séries » seulement si le
/// serveur les déclare — ou si l'un d'eux est déjà le mode choisi.
pub fn hero_modes_offered(capabilities: &[String], current: Option<&str>) -> Vec<&'static str> {
    let kinds = capabilities.iter().any(|name| name == HERO_RECO_KINDS_CAPABILITY);
    HERO_MODES
        .into_iter()
        .filter(|mode| kinds || !matches!(*mode, "recoMovies" | "recoSeries") || Some(*mode) == current)
        .collect()
}

/// Les clés i18n d'un mode (espace `homeSettings`) : son libellé, son aide.
/// Un mode inconnu se dit comme « resume ».
pub fn hero_mode_copy_keys(mode: &str) -> (String, String) {
    let label = match mode {
        "random" => "heroRandom",
        "reco" => "heroReco",
        "recoMovies" => "heroRecoMovies",
        "recoSeries" => "heroRecoSeries",
        "fixed" => "heroFixed",
        _ => "heroResume",
    };
    (format!("homeSettings:{label}"), format!("homeSettings:{label}Hint"))
}

/// Ce que la bannière reçoit ; `None` : la requête n'a pas encore répondu.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct HeroMediaInputs {
    pub resume: Option<Vec<MediaItem>>,
    pub featured: Option<Vec<MediaItem>>,
    /// Le titre épinglé ; `null` avec `fixedLoaded` : il n'existe plus.
    pub fixed: Option<MediaItem>,
    /// La requête du titre épinglé a répondu.
    pub fixed_loaded: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HeroMediaPick {
    pub items: Vec<MediaItem>,
    /// On ne sait pas encore : rien à montrer, mais rien à conclure non plus.
    pub pending: bool,
}

fn with_image(items: Option<&Vec<MediaItem>>) -> Option<Vec<MediaItem>> {
    items.map(|items| items.iter().filter(|item| has_hero_image(item)).cloned().collect())
}

fn picked(mut items: Vec<MediaItem>, max: usize) -> HeroMediaPick {
    items.truncate(max);
    HeroMediaPick { items, pending: false }
}

const PENDING: HeroMediaPick = HeroMediaPick {
    items: Vec::new(),
    pending: true,
};

/// Le repli de tous les modes : « Reprendre », sinon les titres mis en avant.
fn fallback(inputs: &HeroMediaInputs, max: usize) -> HeroMediaPick {
    let Some(resume) = with_image(inputs.resume.as_ref()) else {
        return PENDING;
    };
    if !resume.is_empty() {
        return picked(resume, max);
    }
    match with_image(inputs.featured.as_ref()) {
        Some(featured) => picked(featured, max),
        None => PENDING,
    }
}

/// Les titres de la bannière pour un mode qui se lit dans la bibliothèque
/// (`fixed`, `random`, et le repli des autres).
pub fn pick_hero_media(mode: &str, inputs: &HeroMediaInputs, max: usize) -> HeroMediaPick {
    match mode {
        "fixed" => match &inputs.fixed {
            Some(fixed) if has_hero_image(fixed) => picked(vec![fixed.clone()], max.max(1)),
            None if !inputs.fixed_loaded => PENDING,
            _ => fallback(inputs, max),
        },
        "random" => match with_image(inputs.featured.as_ref()) {
            None => PENDING,
            Some(featured) if !featured.is_empty() => picked(featured, max),
            Some(_) => fallback(inputs, max),
        },
        _ => fallback(inputs, max),
    }
}
