//! CE QUI EST DÉJÀ LÀ, rangé : les films, puis chaque série avec ses épisodes ; ce qui est vu, ce qui pèse. PUR.
use std::cmp::Reverse;

use tentacle_client::{OfflineListEntry, OfflineStatus, kept_order};
use tentacle_core::offline::rules::catalog::pick_series_play_target;

use crate::catalog::data::as_catalog;
use crate::pages::words::size_of;

/// L'ordre des affiches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Name,
    /// Les plus gros d'abord : pour faire de la place.
    Size,
    /// Les derniers arrivés d'abord.
    Recent,
}

impl Sort {
    pub const ALL: [(Self, &'static str, &'static str); 3] = [
        (Self::Name, "name", "mueDownloads:sortName"),
        (Self::Recent, "recent", "mueDownloads:sortRecent"),
        (Self::Size, "size", "mueDownloads:sortSize"),
    ];

    pub fn code(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(sort, ..)| *sort == self)
            .map_or("name", |(_, code, _)| code)
    }

    pub fn parse(code: &str) -> Self {
        Self::ALL
            .iter()
            .find(|(_, known, _)| *known == code)
            .map_or(Self::Name, |(sort, ..)| *sort)
    }
}

/// Une série gardée.
#[derive(Clone, Debug, PartialEq)]
pub struct KeptSeries {
    pub key: String,
    pub name: String,
    pub series_id: Option<String>,
    /// Dans l'ordre : saison, numéro.
    pub episodes: Vec<OfflineListEntry>,
    pub size: i64,
    /// L'épisode à lire (règle du moteur : l'entamé, sinon le premier pas vu).
    pub next: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub films: Vec<OfflineListEntry>,
    pub series: Vec<KeptSeries>,
    /// Combien de titres entiers.
    pub ready: usize,
    /// Les déjà vus, et ce qu'ils pèsent.
    pub watched: Vec<i64>,
    pub watched_size: i64,
    pub to_come: i64,
}

pub fn of(entries: &[OfflineListEntry], sort: Sort) -> Model {
    let mut done: Vec<OfflineListEntry> = (entries.iter())
        .filter(|entry| entry.file.status == OfflineStatus::Complete)
        .cloned()
        .collect();
    done.sort_by(kept_order);
    let watched: Vec<&OfflineListEntry> = done.iter().filter(|entry| entry.played).collect();
    let mut model = Model {
        ready: done.len(),
        watched: watched.iter().map(|entry| entry.file.id).collect(),
        watched_size: watched.iter().map(|entry| size_of(entry)).sum(),
        to_come: crate::queue::outlook::to_come(entries),
        ..Model::default()
    };
    for entry in done {
        let Some(name) = entry.series_name.clone() else {
            model.films.push(entry);
            continue;
        };
        let key = entry.series_id.clone().unwrap_or_else(|| name.clone());
        match model.series.iter_mut().find(|series| series.key == key) {
            Some(series) => series.episodes.push(entry),
            None => model.series.push(KeptSeries {
                key,
                name,
                series_id: entry.series_id.clone(),
                episodes: vec![entry],
                size: 0,
                next: None,
            }),
        }
    }
    for series in &mut model.series {
        series.size = series.episodes.iter().map(size_of).sum();
        let episodes: Vec<_> = series.episodes.iter().filter_map(as_catalog).collect();
        series.next = pick_series_play_target(&episodes).map(|entry| entry.item_id);
    }
    let latest = |series: &KeptSeries| series.episodes.iter().map(|entry| entry.created_at).max();
    match sort {
        Sort::Name => {}
        Sort::Size => {
            model.films.sort_by_key(|entry| Reverse(size_of(entry)));
            model.series.sort_by_key(|series| Reverse(series.size));
        }
        Sort::Recent => {
            model.films.sort_by_key(|entry| Reverse(entry.created_at));
            model.series.sort_by_key(|series| Reverse(latest(series)));
        }
    }
    model
}

impl Model {
    /// Tous les fichiers montrés.
    pub fn every(&self) -> Vec<i64> {
        (self.films.iter())
            .chain(self.series.iter().flat_map(|series| series.episodes.iter()))
            .map(|entry| entry.file.id)
            .collect()
    }

    /// Ce que pèsent ces fichiers.
    pub fn weight(&self, files: &[f64]) -> i64 {
        (self.films.iter())
            .chain(self.series.iter().flat_map(|series| series.episodes.iter()))
            .filter(|entry| files.contains(&(entry.file.id as f64)))
            .map(size_of)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::tests::entry;
    use tentacle_client::OfflineStatus::{Complete, Downloading};

    fn sample() -> Vec<OfflineListEntry> {
        let mut seen = entry(1, Complete, (500, Some(500)), None);
        seen.played = true;
        vec![
            seen,
            entry(2, Complete, (900, Some(900)), None),
            entry(4, Complete, (100, Some(100)), Some(("Zone", 2))),
            entry(3, Complete, (100, Some(100)), Some(("Zone", 1))),
            entry(5, Downloading, (10, Some(70)), Some(("Zone", 3))),
        ]
    }

    #[test]
    fn films_and_series_are_put_away_and_only_whole_titles_count() {
        let model = of(&sample(), Sort::Name);
        assert_eq!((model.ready, model.films.len(), model.series.len()), (4, 2, 1));
        assert_eq!(
            (model.watched.as_slice(), model.watched_size, model.to_come),
            ([1].as_slice(), 500, 60)
        );
        let zone = &model.series[0];
        assert_eq!((zone.size, zone.next.as_deref()), (200, Some("i3")));
        assert_eq!(model.weight(&[1.0, 4.0]), 600);
        assert_eq!(model.every().len(), 4);
    }

    #[test]
    fn the_largest_and_the_latest_come_first() {
        let first = |sort| of(&sample(), sort).films[0].file.id;
        assert_eq!(first(Sort::Name), 1);
        assert_eq!(first(Sort::Size), 2);
        assert_eq!(first(Sort::Recent), 2);
        assert_eq!(Sort::parse(Sort::Size.code()), Sort::Size);
        assert_eq!(Sort::parse("autre"), Sort::Name);
    }
}
