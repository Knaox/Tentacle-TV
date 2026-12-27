//! MA LISTE et MES FAVORIS en tuiles : ce que leur page montre (`remote::user_list_view`), et le tri par les goûts du
//! compte, que le serveur note (« 94 % pour vous »).
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::row::{WallRow, left, minutes, row};
use super::sort::{self, WallSort};
use super::tile::{TitleTile, length, tiles};
use crate::context::CoreContext;
use crate::discovery::features::TITLE_MATCHES;
use crate::discovery::reco_titles::reco_titles;
use crate::door::Refusal;
use crate::library::absent::merge::PresenceCounts;
use crate::library::account::watchlist::{WatchlistSummary, watch_remaining};
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::browse::BrowseState;
use crate::library::collection::favorites::FavoritesGroupLabel;
use crate::library::collection::filter::CollectionGenre;
use crate::library::collection::tiles::FavoritesTiles;
use crate::library::detail::images::PosterImageMode;
use crate::library::remote::account::UserList;
use crate::library::remote::card_model::{CardOptions, CardResumeFrame};
use crate::library::remote::fetch::Remote;
use crate::library::remote::home_resume::known_frame;
use crate::library::remote::platform_filter::PlatformOption;
use crate::library::remote::user_list_view::{UserListShape, user_list_page};
use crate::library::search::search_labels::SearchText;

/// Un groupe de Mes favoris : son titre, et les clés de ses tuiles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallGroup {
    pub key: String,
    pub label: FavoritesGroupLabel,
    pub keys: Vec<String>,
}

/// Un titre commencé, et ce qu'il en reste.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallResume {
    pub tile: TitleTile,
    pub left: Option<SearchText>,
    /// L'instant où l'on s'est arrêté, quand l'accueil en a lu les planches.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub frame: Option<CardResumeFrame>,
}

/// La page d'une liste.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WallList {
    /// Les titres retenus, dans l'ordre du tri.
    pub tiles: Vec<TitleTile>,
    /// Où en est chacun, dans le même ordre (Ma liste).
    pub rows: Vec<WallRow>,
    /// Combien chacun correspond aux goûts du compte, dans le même ordre ; vide : la liste n'est pas rangée ainsi.
    pub matches: Vec<Option<f64>>,
    pub groups: Vec<WallGroup>,
    /// Les titres de la liste entière, avant filtre.
    pub total: usize,
    pub genres: Vec<CollectionGenre>,
    /// Le bilan de Mes favoris : à reprendre, pas encore vus.
    pub counts: FavoritesTiles,
    pub summary: WatchlistSummary,
    /// Les étapes de ce que la barre retient.
    pub stages: WatchlistSummary,
    /// « Reprendre » : les titres commencés, le dernier regardé en tête.
    pub resume: Vec<WallResume>,
    pub platforms: Vec<PlatformOption>,
    /// La durée cumulée des films de la liste entière (« 8 h 57 ») ; `null` : aucun.
    pub time: Option<String>,
    pub presence: PresenceCounts,
    pub sorts: Vec<WallSort>,
}

/// L'ordre du tri : le plus proche de ses goûts d'abord (ou l'inverse) ; un titre sans note, toujours après. PUR.
pub fn match_ranks(notes: &[Option<f64>], descending: bool) -> Vec<usize> {
    let mut ranks: Vec<usize> = (0..notes.len()).collect();
    ranks.sort_by(|a, b| match (notes[*a], notes[*b]) {
        (Some(a), Some(b)) if descending => b.total_cmp(&a),
        (Some(a), Some(b)) => a.total_cmp(&b),
        (a, b) => b.is_some().cmp(&a.is_some()),
    });
    ranks
}

fn reordered<T: Clone>(all: &[T], ranks: &[usize]) -> Vec<T> {
    ranks.iter().filter_map(|rank| all.get(*rank).cloned()).collect()
}

/// Ce que le serveur pense de chaque titre de la liste. Une panne : il n'a rien dit, l'ordre d'office reste.
async fn matches_of(context: &CoreContext, tiles: &[TitleTile]) -> Vec<Option<f64>> {
    let mut titles: Vec<String> = tiles.iter().map(|tile| tile.target.clone()).collect();
    titles.sort_unstable();
    titles.dedup();
    let told = reco_titles(context, &titles).await.unwrap_or_default();
    let known: HashMap<String, f64> = (told.titles.into_iter())
        .filter_map(|title| Some((title.title, title.match_percent?)))
        .collect();
    tiles.iter().map(|tile| known.get(&tile.target).copied()).collect()
}

pub async fn list(
    context: &CoreContext,
    list: UserList,
    state: &BrowseState,
    shape: UserListShape<'_>,
    sizes: CardImageSizes,
) -> Result<WallList, Refusal> {
    let remote = Remote::open(context)?;
    let options = CardOptions {
        image_sizes: Some(sizes),
        poster_mode: PosterImageMode::Series,
        ..CardOptions::default()
    };
    let page = user_list_page(context, &remote, list, &sort::wire(state), shape, options).await?;
    // Les lignes de Ma liste n'ont que des affiches ; les deux tuiles de Mes favoris montrent un décor.
    let shown = CardImageSizes {
        banner_height: if list == UserList::Watchlist {
            0
        } else {
            sizes.banner_height
        },
        ..sizes
    };
    let mut tiled = tiles(&page.cards, shown);
    let longest = page.cards.iter().map(|card| minutes(&card.item)).fold(1.0, f64::max);
    let mut rows: Vec<WallRow> = (page.cards.iter().zip(&page.rows))
        .map(|(card, facts)| row(&card.item, facts, longest))
        .collect();
    let mut matches = Vec::new();
    if list == UserList::Watchlist && sort::by_match(state) {
        let notes = matches_of(context, &tiled).await;
        let ranks = match_ranks(&notes, state.sort_order != "Ascending");
        (tiled, rows) = (reordered(&tiled, &ranks), reordered(&rows, &ranks));
        matches = reordered(&notes, &ranks);
    }
    let noted = list == UserList::Watchlist && context.capabilities.provider_of(&TITLE_MATCHES, context).is_some();
    let group = |group: crate::library::remote::user_list_groups::UserListGroup| WallGroup {
        keys: group.cards.into_iter().map(|card| card.key).collect(),
        key: group.key,
        label: group.label,
    };
    Ok(WallList {
        tiles: tiled,
        rows,
        matches,
        groups: page.groups.into_iter().map(group).collect(),
        total: page.total,
        genres: page.genres,
        counts: page.tiles,
        summary: page.summary,
        stages: page.stages,
        resume: (tiles(&page.resume, sizes).into_iter().zip(&page.resume))
            .map(|(tile, card)| WallResume {
                tile,
                left: watch_remaining(&card.item).as_ref().map(left),
                frame: known_frame(&remote, &card.item),
            })
            .collect(),
        platforms: page.platforms,
        time: length((page.movie_minutes * 600_000_000.0) as i64),
        presence: page.presence,
        sorts: sort::list_sorts(noted),
    })
}

#[cfg(test)]
mod tests {
    use super::match_ranks;

    #[test]
    fn the_closest_to_your_taste_comes_first_and_the_unknown_last() {
        let notes = [Some(40.0), None, Some(94.0), Some(71.0), None];
        assert_eq!(match_ranks(&notes, true), [2, 3, 0, 1, 4]);
        let reversed = match_ranks(&notes, false);
        assert_eq!(reversed, [0, 3, 2, 1, 4], "à l'envers, l'inconnu reste après");
    }
}
