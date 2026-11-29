//! MES FAVORIS REGROUPÉS (« Regrouper : Aucun · Type · Visionnage · Genre · Décennie ») — la règle
//! `group_favorites` posée sur les cartes déjà habillées de la page : chaque groupe a sa clé, son
//! titre (`favorites_group_label`) et ses cartes, dans l'ordre du tri.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::card_model::CardModel;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::collection::favorites::{
    FavoritesGroupLabel, FavoritesGroupMode, favorites_group_label, group_favorites,
};

/// Un groupe de la page : son titre et ses cartes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserListGroup {
    pub key: String,
    pub label: FavoritesGroupLabel,
    pub cards: Vec<CardModel>,
}

/// Les groupes des titres montrés ; aucun quand rien ne regroupe (« Aucun »). `cards` suit l'ordre
/// de `items` (le même tri), une carte par titre.
pub async fn user_list_groups(
    context: &CoreContext,
    items: &[MediaItem],
    cards: &[CardModel],
    mode: FavoritesGroupMode,
) -> Result<Vec<UserListGroup>, Refusal> {
    if mode == FavoritesGroupMode::None {
        return Ok(Vec::new());
    }
    let card_of = |item: &MediaItem| cards.iter().find(|card| card.item.id == item.id).cloned();
    Ok(group_favorites(context, items, mode)
        .await?
        .into_iter()
        .map(|group| UserListGroup {
            key: group.key.clone(),
            label: favorites_group_label(&group),
            cards: group.items.iter().filter_map(card_of).collect(),
        })
        .collect())
}
