//! Ce que la porte rend de la bannière de l'accueil et du regroupement des
//! « Derniers ajouts » (`library.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::hero::{
    HERO_MEDIA_MAX, HeroImageRef, HeroMediaInputs, HeroMediaPick, hero_image_candidates, hero_image_for,
    hero_mode_copy_keys, hero_modes_offered, is_hero_mode, pick_hero_media, reco_hero_kind_of,
};
use super::latest_plan::{LatestCard, assemble_latest_items, latest_card_ids, plan_latest_cards};
use crate::jellyfin::models::MediaItem;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum HeroIntent {
    /// Les titres de la bannière, d'après son mode et ce qui a répondu.
    #[serde(rename = "heroPick")]
    HeroPick {
        mode: String,
        #[serde(default)]
        inputs: Box<HeroMediaInputs>,
        #[ts(optional = nullable)]
        max: Option<usize>,
    },
    /// Les images possibles de titres, et la meilleure qui n'a pas échoué.
    #[serde(rename = "heroImages")]
    HeroImages {
        items: Vec<MediaItem>,
        #[serde(default)]
        failed: Vec<String>,
    },
    /// Les cartes des « Derniers ajouts », d'après les ajouts du plus récent
    /// au plus ancien (le regroupement que fait le serveur Tentacle).
    #[serde(rename = "latestPlan", rename_all = "camelCase")]
    LatestPlan {
        scanned: Vec<MediaItem>,
        cards: usize,
        #[ts(optional = nullable)]
        keep_empty_folders: Option<bool>,
    },
    /// Les cartes, une fois leurs titres lus.
    #[serde(rename = "latestAssemble")]
    LatestAssemble {
        plan: Vec<LatestCard>,
        details: Vec<MediaItem>,
    },
    /// Les modes que le réglage offre, et ce que dit le mode courant.
    #[serde(rename = "heroModes")]
    HeroModes {
        capabilities: Vec<String>,
        #[ts(optional = nullable)]
        current: Option<String>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HeroImages {
    pub candidates: Vec<HeroImageRef>,
    pub image: Option<HeroImageRef>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HeroModes {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub offered: Vec<&'static str>,
    /// Le mode courant est-il un mode connu ?
    pub known: bool,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub reco_kind: Option<crate::wire::FixedStr>,
    pub label_key: String,
    pub hint_key: String,
}

/// Le plan d'une rangée, et les titres à lire pour la dessiner.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LatestPlan {
    pub plan: Vec<LatestCard>,
    pub ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum HeroAnswer {
    #[serde(rename = "heroPick")]
    HeroPick(HeroMediaPick),
    #[serde(rename = "heroImages")]
    HeroImages(Vec<HeroImages>),
    #[serde(rename = "heroModes")]
    HeroModes(HeroModes),
    #[serde(rename = "latestPlan")]
    LatestPlan(LatestPlan),
    #[serde(rename = "latestAssemble")]
    LatestAssemble(Vec<MediaItem>),
}

pub fn handle(intent: HeroIntent) -> HeroAnswer {
    match intent {
        HeroIntent::HeroPick { mode, inputs, max } => {
            HeroAnswer::HeroPick(pick_hero_media(&mode, &inputs, max.unwrap_or(HERO_MEDIA_MAX)))
        }
        HeroIntent::HeroImages { items, failed } => HeroAnswer::HeroImages(
            items
                .iter()
                .map(|item| HeroImages {
                    candidates: hero_image_candidates(item),
                    image: hero_image_for(item, &failed),
                })
                .collect(),
        ),
        HeroIntent::LatestPlan {
            scanned,
            cards,
            keep_empty_folders,
        } => {
            let plan = plan_latest_cards(&scanned, cards, keep_empty_folders == Some(true));
            HeroAnswer::LatestPlan(LatestPlan {
                ids: latest_card_ids(&plan),
                plan,
            })
        }
        HeroIntent::LatestAssemble { plan, details } => {
            HeroAnswer::LatestAssemble(assemble_latest_items(&plan, &details))
        }
        HeroIntent::HeroModes { capabilities, current } => {
            let mode = current.as_deref().unwrap_or("");
            let (label_key, hint_key) = hero_mode_copy_keys(mode);
            HeroAnswer::HeroModes(HeroModes {
                offered: hero_modes_offered(&capabilities, current.as_deref()),
                known: is_hero_mode(mode),
                reco_kind: reco_hero_kind_of(current.as_deref()),
                label_key,
                hint_key,
            })
        }
    }
}
