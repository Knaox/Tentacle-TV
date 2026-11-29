//! DES CARTES DÉJÀ CALCULÉES — ce qu'une rangée affiche à CHAQUE rendu, rendu
//! une fois par le cœur au lieu d'une règle rappelée par carte : marqueurs
//! (note, Ma liste, favori, vu), images, avancement, qualité, légende. Le
//! pendant de `useCardMarkers`, `useSeriesRatings`, `useSeriesListMembership`
//! et `pendingUserData` (api-client), dont l'état vivait dans le cache du
//! client et vit ici dans la case du domaine.
//!
//! - Ma liste et le favori d'un épisode se lisent au niveau de sa SÉRIE : le
//!   cœur garde les deux listes de séries (une minute) ;
//! - un épisode et une saison montrent la note de leur série : le cœur lit
//!   les notes qui manquent en une requête, et les garde (dix minutes) ;
//! - un geste EN VOL (favori, vu, Ma liste) se voit tout de suite : il est
//!   posé sur le titre tant que Jellyfin n'a pas répondu.
//!
//! La note PERSONNELLE n'y est pas encore : elle vit sur le serveur Tentacle.

use std::collections::BTreeMap;

use super::account::{UserList, series_ids};
use super::fetch::{Remote, join_all};
use crate::context::CoreContext;
use crate::jellyfin::models::{MediaItem, UserItemData};
use crate::library::cards::rows::row_item_keys;
use crate::library::detail::ratings::{CardRatingScope, card_rating_for, missing_series_rating_ids};

use super::card_model::{CardFacts, card_model};
pub use super::card_model::{CardModel, CardOptions};

const LISTS_FRESH_MS: i64 = 60_000;
const RATINGS_FRESH_MS: i64 = 10 * 60_000;

/// Ce que le domaine retient pour dessiner des cartes.
#[derive(Default)]
pub struct CardsState {
    /// Les séries de Ma liste / des favoris, et l'heure de leur lecture.
    lists: [Option<(i64, Vec<String>)>; 2],
    /// La note de chaque série lue (`None` : elle n'en a pas), et l'heure.
    series_ratings: BTreeMap<String, (i64, Option<f64>)>,
    /// Les gestes en vol : jeton, titre, ce que le geste change.
    pending: Vec<(u64, String, UserItemData)>,
    next_token: u64,
}

fn list_slot(list: UserList) -> usize {
    match list {
        UserList::Watchlist => 0,
        UserList::Favorites => 1,
    }
}

/// Pose un geste en vol sur un titre ; rend le jeton qui le retirera.
pub fn hold_pending(context: &CoreContext, item_id: &str, patch: UserItemData) -> u64 {
    context.with_state(|cards: &mut CardsState| {
        cards.next_token += 1;
        cards.pending.push((cards.next_token, item_id.to_owned(), patch));
        cards.next_token
    })
}

pub fn release_pending(context: &CoreContext, token: u64) {
    context.with_state(|cards: &mut CardsState| cards.pending.retain(|(held, _, _)| *held != token));
}

/// Les listes de séries ne valent plus : une écriture ou un évènement du compte est passé.
pub fn forget_lists(context: &CoreContext) {
    context.with_state(|cards: &mut CardsState| cards.lists = [None, None]);
}

/// Ce que les gestes en vol changent d'un titre, le dernier geste l'emportant.
fn pending_for(pending: &[(u64, String, UserItemData)], item_id: &str) -> Option<UserItemData> {
    let mut merged: Option<UserItemData> = None;
    for (_, _, patch) in pending.iter().filter(|(_, held, _)| held == item_id) {
        merged = Some(overlay(merged.unwrap_or_default(), patch));
    }
    merged
}

/// `{ ...base, ...patch }` : ce que `patch` dit l'emporte.
fn overlay(base: UserItemData, patch: &UserItemData) -> UserItemData {
    UserItemData {
        playback_position_ticks: patch.playback_position_ticks.or(base.playback_position_ticks),
        play_count: patch.play_count.or(base.play_count),
        is_favorite: patch.is_favorite.or(base.is_favorite),
        played: patch.played.or(base.played),
        likes: patch.likes.or(base.likes),
        played_percentage: patch.played_percentage.or(base.played_percentage),
        unplayed_item_count: patch.unplayed_item_count.or(base.unplayed_item_count),
        last_played_date: patch.last_played_date.clone().or(base.last_played_date),
    }
}

/// La série au niveau de laquelle Ma liste et le favori d'un titre se lisent.
fn series_state_id(item: &MediaItem) -> Option<&str> {
    match item.r#type.as_str() {
        "Episode" => item.series_id.as_deref().filter(|id| !id.is_empty()),
        "Series" => Some(item.id.as_str()).filter(|id| !id.is_empty()),
        _ => None,
    }
}

/// Lit ce qui manque pour marquer ces titres : les deux listes de séries (si
/// un titre en dépend) et les notes des séries inconnues. Un échec ne casse
/// rien : la carte répond alors d'elle-même.
async fn refresh(context: &CoreContext, remote: &Remote, items: &[MediaItem], scope: CardRatingScope) {
    let now = context.now_ms();
    let known = context.read_state(|cards: &CardsState| {
        cards
            .series_ratings
            .iter()
            .filter(|(_, (at, _))| now - at < RATINGS_FRESH_MS)
            .map(|(id, (_, rating))| (id.clone(), rating.unwrap_or(0.0)))
            .collect::<BTreeMap<String, f64>>()
    });
    if items.iter().any(|item| series_state_id(item).is_some()) {
        warm_lists(context, remote).await;
    }
    // Une série lue sans note vaut 0 dans `known` : elle ne « manque » plus.
    let mut missing: Vec<String> = missing_series_rating_ids(items, scope, Some(&known))
        .into_iter()
        .filter(|id| !known.contains_key(id))
        .collect();
    missing.sort();
    if missing.is_empty() {
        return;
    }
    let (ids, limit) = (missing.join(","), missing.len().to_string());
    let query = [
        ("Ids", ids.as_str()),
        ("Limit", limit.as_str()),
        ("EnableImages", "false"),
        ("EnableUserData", "false"),
        ("EnableTotalRecordCount", "false"),
    ];
    if let Ok(series) = remote.items(&remote.user_path("Items"), &query).await {
        context.with_state(|cards: &mut CardsState| {
            for id in &missing {
                let rating = series
                    .iter()
                    .find(|item| item.id == *id)
                    .and_then(|item| item.community_rating);
                cards
                    .series_ratings
                    .insert(id.clone(), (now, rating.filter(|rating| *rating > 0.0)));
            }
        });
    }
}

/// Les deux listes de séries (Ma liste, favoris), relues si elles ont vieilli. L'accueil les lit
/// DE FRONT avec ses sources (D-32) : sa bannière et ses rangées les attendaient ensuite, en série.
pub async fn warm_lists(context: &CoreContext, remote: &Remote) {
    let now = context.now_ms();
    let stale_lists: Vec<UserList> = context.read_state(|cards: &CardsState| {
        [UserList::Watchlist, UserList::Favorites]
            .into_iter()
            .filter(|list| {
                !cards.lists[list_slot(*list)]
                    .as_ref()
                    .is_some_and(|(at, _)| now - at < LISTS_FRESH_MS)
            })
            .collect()
    });
    if stale_lists.is_empty() {
        return;
    }
    let read = join_all(
        stale_lists
            .iter()
            .map(|list| Box::pin(series_ids(remote, *list)) as std::pin::Pin<Box<dyn Future<Output = _> + '_>>)
            .collect(),
    )
    .await;
    context.with_state(|cards: &mut CardsState| {
        for (list, ids) in stale_lists.iter().zip(read) {
            if let Ok(ids) = ids {
                cards.lists[list_slot(*list)] = Some((now, ids));
            }
        }
    });
}

/// Les cartes d'une liste de titres, prêtes à dessiner.
pub async fn build_cards(
    context: &CoreContext,
    remote: &Remote,
    items: Vec<MediaItem>,
    options: CardOptions,
) -> Vec<CardModel> {
    refresh(context, remote, &items, options.rating_scope).await;
    let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
    let keys = row_item_keys(&ids);
    context.read_state(|cards: &CardsState| {
        let ratings: BTreeMap<String, f64> = cards
            .series_ratings
            .iter()
            .filter_map(|(id, (_, rating))| rating.map(|rating| (id.clone(), rating)))
            .collect();
        let in_list = |list: UserList, series: &str| {
            cards.lists[list_slot(list)]
                .as_ref()
                .map(|(_, ids)| ids.iter().any(|id| id == series))
        };
        items
            .iter()
            .zip(keys)
            .map(|(item, key)| {
                let series = series_state_id(item);
                let series_pending = series.and_then(|id| pending_for(&cards.pending, id));
                let shown = match pending_for(&cards.pending, &item.id) {
                    Some(patch) => MediaItem {
                        user_data: Some(overlay(item.user_data.clone().unwrap_or_default(), &patch)),
                        ..item.clone()
                    },
                    None => item.clone(),
                };
                card_model(
                    CardFacts {
                        key,
                        item,
                        shown,
                        community_rating: card_rating_for(item, options.rating_scope, Some(&ratings)).rating,
                        in_watchlist: series_pending
                            .as_ref()
                            .and_then(|pending| pending.likes)
                            .or_else(|| series.and_then(|id| in_list(UserList::Watchlist, id))),
                        is_favorite: series_pending
                            .as_ref()
                            .and_then(|pending| pending.is_favorite)
                            .or_else(|| series.and_then(|id| in_list(UserList::Favorites, id))),
                    },
                    &options,
                    &remote.jellyfin,
                )
            })
            .collect()
    })
}
