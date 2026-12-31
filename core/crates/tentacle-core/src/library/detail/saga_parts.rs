//! LES VOLETS D'UNE SAGA tels qu'une rangée d'affiches les montre : ceux de la bibliothèque et ceux qui manquent, chacun à sa
//! place, avec sa petite ligne.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::build::played;
use super::{SagaCue, SagaView};
use crate::context::CoreContext;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::remote::card_model::CardOptions;
use crate::library::remote::cards::build_cards;
use crate::library::remote::fetch::Remote;
use crate::library::search::search_labels::SearchText;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SagaPart {
    pub key: String,
    pub title: String,
    #[ts(type = "number | null")]
    pub year: Option<i64>,
    pub poster: Option<String>,
    pub seen: bool,
    /// Celui dont c'est la fiche.
    pub current: bool,
    /// « À suivre », sinon « Volet 2 », « 1999 ».
    pub note: Vec<SearchText>,
    /// Dans la bibliothèque : son identifiant. Sinon `titleKey`, s'il peut se demander.
    pub id: Option<String>,
    pub title_key: Option<String>,
}

fn note(cue: Option<SagaCue>, position: Option<u32>, year: Option<i64>) -> Vec<SearchText> {
    let key = match cue {
        Some(SagaCue::Current) => "titleMobile:sagaCurrent",
        Some(SagaCue::Resume) => "media:sagaResume",
        Some(SagaCue::UpNext) => "media:sagaUpNext",
        None => {
            let place = position.map(|at| SearchText::key("titleMobile:sagaPart", &[("position", at.to_string())]));
            return place
                .into_iter()
                .chain(year.map(|year| SearchText::text(year.to_string())))
                .collect();
        }
    };
    vec![SearchText::key(key, &[])]
}

/// `posters` : ceux de `saga.entries`, dans le même ordre. PUR.
pub(super) fn parts_of(saga: &SagaView, posters: Vec<Option<String>>) -> Vec<SagaPart> {
    let mut posters = posters.into_iter();
    let mut parts: Vec<SagaPart> = (saga.entries.iter())
        .map(|entry| {
            let year = entry.item.production_year.map(i64::from);
            SagaPart {
                key: entry.item.id.clone(),
                title: entry.item.name.clone(),
                year,
                poster: posters.next().flatten(),
                seen: played(&entry.item),
                current: entry.cue == Some(SagaCue::Current),
                note: note(entry.cue, entry.position, year),
                id: Some(entry.item.id.clone()),
                title_key: None,
            }
        })
        .collect();
    // `absent` suit l'ordre de la saga entière : chacun se glisse à sa place.
    for absent in &saga.absent {
        #[allow(clippy::cast_possible_truncation)]
        let year = absent.item.year.map(|year| year as i64);
        let part = SagaPart {
            key: absent.key.clone(),
            title: absent.item.title.clone(),
            year,
            poster: absent.item.image_url.clone(),
            seen: false,
            current: false,
            note: note(absent.cue, absent.position, year),
            id: None,
            title_key: absent.item.tmdb_id.map(|id| format!("movie:{id}")),
        };
        parts.insert((absent.at as usize).min(parts.len()), part);
    }
    parts
}

/// « 8 films », « 2 vus ». PUR.
pub(super) fn count_of(saga: &SagaView) -> Vec<SearchText> {
    let films = (saga.part_count).unwrap_or((saga.entries.len() + saga.absent.len()) as u32);
    let mut count = vec![SearchText::key("media:sagaFilms", &[("count", films.to_string())])];
    if saga.watched > 0 {
        count.push(SearchText::key(
            "media:sagaWatched",
            &[("count", saga.watched.to_string())],
        ));
    }
    count
}

/// Pose sur la saga ses volets prêts à dessiner.
pub(super) async fn dress(context: &CoreContext, remote: &Remote, saga: &mut SagaView, sizes: CardImageSizes) {
    let items = saga.entries.iter().map(|entry| entry.item.clone()).collect();
    let options = CardOptions {
        image_sizes: Some(sizes),
        ..CardOptions::default()
    };
    let cards = build_cards(context, remote, items, options).await;
    saga.parts = parts_of(saga, cards.into_iter().map(|card| card.poster_url).collect());
    saga.count = count_of(saga);
}
