//! LA PAGE DE RECHERCHE d'un téléphone, composée : le meilleur résultat, une section par type, les onglets, ce qu'on peut
//! chercher d'une pression. Tout y est en tuiles. PUR, d'après ce que `found` a trouvé.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::found::{GROUP_LIMIT, PersonFound, SearchFound};
use super::omnibox_lines::OmniboxLine;
use super::queries::queries;
use super::text::normalize_search;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::remote::card_model::CardModel;
use crate::library::wall::tile::{TitleTile, tiles};

/// Les épisodes que « Tout » montre.
const EPISODES_SHOWN: usize = 6;

/// Un onglet de la page, et une section de « Tout ».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SearchTab {
    #[default]
    All,
    Movies,
    Series,
    People,
    Collections,
    Episodes,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchTabCount {
    pub tab: SearchTab,
    pub count: Option<f64>,
}

/// Une section : ses titres (ou ses personnes), et si son onglet en montre davantage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchSection {
    pub tab: SearchTab,
    pub count: Option<f64>,
    pub more: bool,
    pub tiles: Vec<TitleTile>,
    pub people: Vec<PersonFound>,
}

/// Le meilleur résultat, tel qu'il se montre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchTop {
    pub line: OmniboxLine,
    pub tile: Option<TitleTile>,
    pub person: Option<PersonFound>,
}

/// La page telle qu'un téléphone la dessine : tout y est composé, en tuiles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchScreen {
    pub query: String,
    /// La bibliothèque n'a rien ; `correction` : la bonne orthographe à proposer.
    pub empty: bool,
    pub ready: bool,
    pub partial: bool,
    pub correction: Option<String>,
    /// Ce qu'on peut chercher d'une pression, d'après la frappe.
    pub queries: Vec<String>,
    /// Sous « Tout » seulement.
    pub top: Option<SearchTop>,
    pub sections: Vec<SearchSection>,
    pub facets: Vec<OmniboxLine>,
    /// Les onglets qui ont quelque chose, « Tout » d'abord.
    pub tabs: Vec<SearchTabCount>,
}

/// Ce qu'on peut chercher d'une pression, d'après ce que la réponse a trouvé. PUR.
fn offered(found: &SearchFound) -> Vec<String> {
    let titles = found.movies.iter().chain(&found.series);
    let titles: Vec<&str> = titles.map(|card| card.item.name.as_str()).collect();
    let collections: Vec<&str> = found.collections.iter().map(|card| card.item.name.as_str()).collect();
    let people: Vec<&str> = found.people.iter().map(|person| person.name.as_str()).collect();
    let lead = found.top.as_ref().map(|line| line.title.as_str());
    queries(&found.query, lead, &titles, &collections, &people)
}

/// Compose la page d'un onglet. Sous « Tout », une section ne répète pas le meilleur résultat : elle ne paraît que
/// si elle a un titre DE PLUS. PUR.
pub fn screen(found: SearchFound, tab: SearchTab, sizes: CardImageSizes) -> SearchScreen {
    let bare = CardImageSizes {
        banner_height: 0,
        ..sizes
    };
    let all = tab == SearchTab::All;
    let empty = found.is_empty();
    let top_id = found.top_card.as_ref().map(|card| card.item.id.clone()).filter(|_| all);
    let [movies, series, collections, people] = found.totals;
    let group = |tab: SearchTab, cards: &[CardModel], count: Option<f64>, sizes: CardImageSizes, most: usize| {
        let mut shown = tiles(cards, sizes);
        shown.retain(|tile| Some(&tile.id) != top_id.as_ref());
        shown.truncate(if all { most } else { usize::MAX });
        SearchSection {
            tab,
            more: all && count.map_or(cards.len() > shown.len(), |count| count > GROUP_LIMIT as f64),
            count,
            tiles: shown,
            people: Vec::new(),
        }
    };
    let beside = found.people.iter().skip(usize::from(all && found.top_is_person));
    let of_people = SearchSection {
        tab: SearchTab::People,
        count: people,
        more: false,
        tiles: Vec::new(),
        people: beside.cloned().collect(),
    };
    let every = usize::MAX;
    let sections = [
        group(SearchTab::Movies, &found.movies, movies, bare, every),
        group(SearchTab::Series, &found.series, series, bare, every),
        of_people,
        group(SearchTab::Collections, &found.collections, collections, bare, every),
        group(SearchTab::Episodes, &found.episodes, None, sizes, EPISODES_SHOWN),
    ];
    let has = |tab: SearchTab| match tab {
        SearchTab::All => true,
        SearchTab::Movies => !found.movies.is_empty(),
        SearchTab::Series => !found.series.is_empty(),
        SearchTab::People => !found.people.is_empty(),
        SearchTab::Collections => !found.collections.is_empty(),
        SearchTab::Episodes => !found.episodes.is_empty(),
    };
    let tabs: Vec<SearchTabCount> = [
        (SearchTab::All, None),
        (SearchTab::Movies, movies),
        (SearchTab::Series, series),
        (SearchTab::Episodes, None),
        (SearchTab::Collections, collections),
        (SearchTab::People, people),
    ]
    .into_iter()
    .filter(|(tab, _)| has(*tab))
    .map(|(tab, count)| SearchTabCount { tab, count })
    .collect();
    let offered = offered(&found);
    let top_tile = found
        .top_card
        .as_ref()
        .and_then(|card| tiles(std::slice::from_ref(card), bare).pop());
    let top_person = found.people.first().filter(|_| found.top_is_person).cloned();
    // Une correction qui ne change rien une fois pliée n'en est pas une.
    let correction = found
        .correction
        .filter(|other| normalize_search(other) != normalize_search(&found.query));
    SearchScreen {
        query: found.query,
        empty,
        ready: found.ready,
        partial: found.partial,
        correction,
        queries: offered,
        top: found.top.filter(|_| all).map(|line| SearchTop {
            line,
            tile: top_tile,
            person: top_person,
        }),
        sections: (sections.into_iter())
            .filter(|section| all || section.tab == tab)
            .filter(|section| !section.tiles.is_empty() || !section.people.is_empty())
            .collect(),
        facets: if all { found.facets } else { Vec::new() },
        tabs: if tabs.len() > 2 { tabs } else { Vec::new() },
    }
}
