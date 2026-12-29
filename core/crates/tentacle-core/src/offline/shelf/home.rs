//! L'ACCUEIL hors ligne, entier : ce qu'on reprend, ce qui suit, et tout ce que l'appareil garde, rangé par
//! œuvre (une série compte pour une). Seuls les titres entiers y sont : un transfert se suit ailleurs.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::art::OfflineArt;
use super::kept::as_catalog;
use super::words::{OfflinePhrase, handheld_line, left_to_watch};
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::rules::catalog::{
    KeptLine, OfflineCatalogEntry, OfflineResumeSnapshot, OfflineSeriesGroup, group_offline_entries,
    group_seasons_by_series, group_watch_state, kept_line, pick_hero_entries, pick_next_up_entries,
    pick_resume_entries_since, pick_series_play_target, remaining_ticks, series_group_matches, watch_state_of,
};
use crate::offline::rules::js_collate::js_locale_compare;
use crate::playback::tracking::minutes_to_go;

/// Au plus douze cartes dans une rangée : au-delà, la grille.
const ROW: f64 = 12.0;
const HEROES: f64 = 5.0;

/// Une carte de l'accueil : un film, un épisode, ou une série entière.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineHomeCard {
    pub key: String,
    /// Le titre dont la photo l'illustre.
    pub item_id: String,
    /// Ce que lit son bouton.
    pub play_item_id: String,
    /// La fiche où elle mène : le film, ou la série.
    pub detail_id: String,
    /// La clé locale de la série, quand Jellyfin n'en a pas donné l'identifiant.
    pub series_key: Option<String>,
    pub name: KeptLine,
    /// Une série entière : ses épisodes gardés ; 0 : un film ou un épisode.
    pub episodes: i64,
    pub watched: bool,
    /// La part vue, en pour cent ; `null` : pas entamé.
    pub percent: Option<f64>,
    /// Ce qui reste à voir, en minutes ; `null` : pas entamé, ou durée inconnue.
    pub minutes_left: Option<i64>,
    /// Le même, en mots : « encore 1 h 05 ».
    pub left: Option<OfflinePhrase>,
    /// Ses images, sur le disque.
    pub art: OfflineArt,
}

/// Une bibliothèque d'origine, pour filtrer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineHomeLibrary {
    pub id: String,
    /// Son nom Jellyfin ; `null` : une photo d'avant, l'app dit « Films » ou « Séries » d'après `films`.
    pub name: Option<String>,
    pub films: bool,
    /// Ses œuvres ici : une série compte pour une.
    pub works: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineHomeView {
    /// Ce qui fait la scène, le premier d'abord : les reprises, puis ce qui n'est pas vu.
    pub heroes: Vec<OfflineHomeCard>,
    pub resume: Vec<OfflineHomeCard>,
    pub next_up: Vec<OfflineHomeCard>,
    /// Tout, par ordre alphabétique : cherché, filtré.
    pub works: Vec<OfflineHomeCard>,
    pub libraries: Vec<OfflineHomeLibrary>,
    /// Combien de titres entiers, avant recherche et filtre ; 0 : la page vide.
    pub titles: i64,
}

/// Ce que l'écran demande à voir.
#[derive(Clone, Debug, Default)]
pub struct HomeAsk<'a> {
    pub search: &'a str,
    pub library_id: Option<&'a str>,
    pub lang: &'a str,
}

struct Shelf<'a> {
    entries: &'a [OfflineListEntry],
    lang: &'a str,
}

impl Shelf<'_> {
    fn line(&self, item_id: &str) -> KeptLine {
        let entry = self.entries.iter().find(|entry| entry.file.item_id == item_id);
        entry.map_or_else(
            || KeptLine {
                key: None,
                series: String::new(),
                season: 0,
                episode: 0,
                title: String::new(),
            },
            |entry| handheld_line(kept_line(entry, false)),
        )
    }

    fn card(&self, entry: &OfflineCatalogEntry) -> OfflineHomeCard {
        let watch = watch_state_of(entry);
        let left = remaining_ticks(entry);
        #[allow(clippy::cast_possible_truncation)]
        let minutes_left = watch
            .percent
            .and_then(|_| minutes_to_go(left, 0.0))
            .map(|minutes| minutes as i64);
        OfflineHomeCard {
            key: format!("item:{}", entry.item_id),
            item_id: entry.item_id.clone(),
            play_item_id: entry.item_id.clone(),
            detail_id: entry
                .series_id
                .clone()
                .filter(|_| entry.kind.as_deref() == Some("episode"))
                .unwrap_or_else(|| entry.item_id.clone()),
            series_key: None,
            name: self.line(&entry.item_id),
            episodes: 0,
            watched: watch.watched,
            percent: watch.percent,
            minutes_left,
            left: minutes_left.map(|minutes| left_to_watch(minutes, self.lang)),
            art: OfflineArt::default(),
        }
    }

    fn series(&self, group: &OfflineSeriesGroup) -> OfflineHomeCard {
        let episodes: Vec<OfflineCatalogEntry> = group
            .seasons
            .iter()
            .flat_map(|season| season.episodes.iter().cloned())
            .collect();
        let next = pick_series_play_target(&episodes);
        OfflineHomeCard {
            key: format!("series:{}", group.key),
            item_id: group.poster_item_id.clone(),
            play_item_id: next.map_or_else(|| group.poster_item_id.clone(), |entry| entry.item_id),
            detail_id: group.series_id.clone().unwrap_or_else(|| group.poster_item_id.clone()),
            series_key: Some(group.key.clone()),
            name: KeptLine {
                key: None,
                series: group.series_name.clone(),
                season: 0,
                episode: 0,
                title: group.series_name.clone(),
            },
            episodes: i64::try_from(episodes.len()).unwrap_or(i64::MAX),
            watched: group_watch_state(&episodes).watched,
            percent: None,
            minutes_left: None,
            left: None,
            art: OfflineArt::default(),
        }
    }
}

/// Une œuvre et sa bibliothèque.
struct Work {
    card: OfflineHomeCard,
    library: Option<(String, Option<String>)>,
    film: bool,
    found: bool,
}

fn library_of<'a>(entries: impl Iterator<Item = &'a OfflineListEntry>) -> Option<(String, Option<String>)> {
    let mut known = entries.filter_map(|entry| Some((entry.library_id.clone()?, entry.library_name.clone())));
    let first = known.next()?;
    // Une photo d'avant n'a pas le nom : un autre épisode l'a peut-être.
    let name = first
        .1
        .or_else(|| known.find_map(|(id, name)| name.filter(|_| id == first.0)));
    Some((first.0, name))
}

fn libraries(works: &[Work]) -> Vec<OfflineHomeLibrary> {
    let mut out: Vec<(OfflineHomeLibrary, i64)> = Vec::new();
    for work in works {
        let Some((id, name)) = &work.library else { continue };
        let place = out
            .iter()
            .position(|(library, _)| library.id == *id)
            .unwrap_or_else(|| {
                let library = OfflineHomeLibrary {
                    id: id.clone(),
                    name: None,
                    films: true,
                    works: 0,
                };
                out.push((library, 0));
                out.len() - 1
            });
        let (library, films) = &mut out[place];
        library.works += 1;
        *films += i64::from(work.film);
        library.name = library.name.take().or_else(|| name.clone());
    }
    let mut out: Vec<OfflineHomeLibrary> = out
        .into_iter()
        .map(|(library, films)| OfflineHomeLibrary {
            films: films * 2 > library.works,
            ..library
        })
        .collect();
    out.sort_by(|a, b| js_locale_compare(a.name.as_deref().unwrap_or(""), b.name.as_deref().unwrap_or("")));
    out
}

/// L'accueil, d'après les lignes de la base. `since` : ce que « Reprendre » montrait en ligne avant de couper.
pub fn view(
    entries: &[OfflineListEntry],
    since: Option<&OfflineResumeSnapshot>,
    ask: &HomeAsk<'_>,
    matches: &dyn Fn(&str, &str) -> bool,
) -> OfflineHomeView {
    let shelf = Shelf {
        entries,
        lang: ask.lang,
    };
    let complete: Vec<OfflineCatalogEntry> = entries
        .iter()
        .filter(|entry| entry.file.status == OfflineStatus::Complete)
        .filter_map(as_catalog)
        .collect();
    let groups = group_offline_entries(&complete);
    let library_for = |ids: &[&str]| {
        library_of(
            entries
                .iter()
                .filter(|entry| ids.contains(&entry.file.item_id.as_str())),
        )
    };
    let films = groups.movies.iter().map(|film| Work {
        card: shelf.card(film),
        library: library_for(&[film.item_id.as_str()]),
        film: true,
        found: ask.search.trim().is_empty() || matches(film.title.as_deref().unwrap_or(""), ask.search),
    });
    let series = group_seasons_by_series(&groups.seasons);
    let series = series.iter().map(|group| {
        let ids: Vec<&str> = group
            .seasons
            .iter()
            .flat_map(|season| season.episodes.iter().map(|episode| episode.item_id.as_str()))
            .collect();
        Work {
            card: shelf.series(group),
            library: library_for(&ids),
            film: false,
            found: series_group_matches(group, ask.search, matches),
        }
    });
    let mut works: Vec<Work> = films.chain(series).collect();
    works.sort_by(|a, b| js_locale_compare(&a.card.name.title, &b.card.name.title));
    let cards = |picked: Vec<OfflineCatalogEntry>| picked.iter().map(|entry| shelf.card(entry)).collect::<Vec<_>>();
    OfflineHomeView {
        heroes: cards(pick_hero_entries(&complete, HEROES)),
        resume: cards(pick_resume_entries_since(&complete, since, ROW)),
        next_up: cards(pick_next_up_entries(&complete, ROW)),
        libraries: libraries(&works),
        works: works
            .into_iter()
            .filter(|work| work.found)
            .filter(|work| {
                ask.library_id
                    .is_none_or(|wanted| work.library.as_ref().is_some_and(|(id, _)| id == wanted))
            })
            .map(|work| work.card)
            .collect(),
        titles: i64::try_from(complete.len()).unwrap_or(i64::MAX),
    }
}
