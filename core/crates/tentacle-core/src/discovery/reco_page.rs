//! La PAGE « Pour vous » telle qu'elle se sert — le contrat de
//! `GET /api/reco/page` (`packages/shared/src/reco/recoPageTypes.ts`), dans ce
//! que le calcul EN DIRECT en remplit. Avec un serveur Tentacle, la page du
//! serveur est relayée telle quelle (aucun champ lu, aucun perdu) ; en direct,
//! le cœur écrit cette même forme : les clients ne voient pas la différence.
//!
//! Les noms des champs et les valeurs des listes fermées (`kind`, `signal`,
//! clés de rangées) traversent le réseau aujourd'hui : ils ne se renomment pas.

use serde::{Deserialize, Serialize};

/// La clé de la rangée du mélange, et son titre « à la une ».
pub const ROW_FOR_YOU: &str = "forYou";
/// La rangée des titres les mieux notés que le compte n'a pas vus.
pub const ROW_BEST_OF_LIBRARY: &str = "bestOfLibrary";
/// Le préfixe d'une rangée « Parce que vous avez aimé … » (suivi de la clé du titre aimé).
pub const ROW_BECAUSE_PREFIX: &str = "becauseYouLiked:";
/// Le préfixe d'une rangée « Avec {acteur} » (suivi de la clé de la personne aimée).
pub const ROW_WITH_ACTOR_PREFIX: &str = "withActor:";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecoState {
    /// Rien n'a encore été vu ni aimé : pas de goût à suivre.
    Cold,
    Ready,
}

/// Ce qui rend un titre cher : aimé (cœur), ou seulement regardé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecoSignal {
    Loved,
    Watched,
}

/// Un titre cité (« Parce que tu as adoré … ») : clé canonique « tv:1920 ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoTitleRef {
    pub key: String,
    pub title: String,
}

/// POURQUOI ce titre — des faits que le client met en mots. Le calcul direct
/// n'en connaît que deux : proche d'un titre du compte, salué par le public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RecoWhy {
    SimilarTo {
        titles: Vec<RecoTitleRef>,
        signal: RecoSignal,
    },
    Acclaimed {
        rating: f64,
    },
}

/// La raison HISTORIQUE, lue par les clients d'avant `why`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoReason {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    pub seed_title: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoRowItem {
    pub key: String,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub media_type: crate::wire::FixedStr,
    pub tmdb_id: i64,
    pub title: String,
    pub year: Option<i32>,
    /// Toujours `null` en direct : l'affiche est celle de Jellyfin (`jellyfinItemId`).
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub jellyfin_item_id: Option<String>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub source: crate::wire::FixedStr,
    pub score: f64,
    pub vote_average: Option<f64>,
    pub reasons: Vec<RecoReason>,
    pub why: Vec<RecoWhy>,
    /// La correspondance (« % pour vous », 50 à 95) d'un titre que le goût a classé ; absente sinon.
    #[serde(default, rename = "match", skip_serializing_if = "Option::is_none")]
    pub r#match: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoPageRow {
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed_title: Option<String>,
    pub items: Vec<RecoRowItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoFeatured {
    pub item: RecoRowItem,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub row_key: crate::wire::FixedStr,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoPage {
    pub state: RecoState,
    pub signal_count: usize,
    pub generating: bool,
    pub refining: bool,
    pub exploring: bool,
    pub generated_at: Option<String>,
    pub pool_generated_at: Option<String>,
    /// Vrai en direct : le moteur n'a besoin d'aucune clé — ses métadonnées
    /// sont celles de la bibliothèque. (Faux, les clients disent « pas activé ».)
    pub tmdb_configured: bool,
    pub personalized: bool,
    /// Le filtre de plateformes : sans objet en direct (`null`).
    pub filter: Option<()>,
    pub rows: Vec<RecoPageRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured: Option<RecoFeatured>,
}
