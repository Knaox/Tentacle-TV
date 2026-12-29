//! LA VUE D'UNE LISTE, composée de ce que le moteur tient d'elle — `useListData.ts`, `useListOrder.ts`, `libraryFirst.ts` et
//! `enrichRows.ts` : ses titres et, à leur place, les attentes de l'extension ; une attente que la bibliothèque a déjà se
//! montre comme elle ; l'ordre du compte ; les suggestions d'« Enrichir » intercalées. Aucun réseau ici.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::stats::stats_of;
use super::told::{directions, library_first, move_row, row_of, suggestion_of};
use super::{ListEnrich, ListPage, ListPageRow, ListShown};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::continuation::enrich::{Placed, place};
use crate::octave::entity::length_of;
use crate::octave::lists::list_move::{ListMoveAsk, ListMoveRow, ListMoveTold, list_move};
use crate::octave::lists::list_order::{MusicListNewcomers, MusicListPrefs};
use crate::octave::lists::list_sort::MusicListSubject;
use crate::octave::lists::list_view::{ListViewAsk, ListViewRow, ListViewTold, list_view};
use crate::octave::lists::pending_liked::merge_liked;
use crate::octave::lists::pending_playlist::merge_playlist;

/// Ce que le moteur tient d'une liste.
#[derive(Clone, Default)]
pub struct Facts {
    /// La playlist et ses entrées, ou « Titres likés » (`items`, `stats`, `total`, `cursor`).
    pub source: Value,
    pub pending: Vec<Value>,
    /// Ses attentes que la bibliothèque a déjà, par clé.
    pub owned: HashMap<String, Value>,
    /// `None` : ce serveur ne garde pas l'ordre des listes.
    pub prefs: Option<MusicListPrefs>,
    /// L'état d'« Enrichir » ; nul : pas offert ici.
    pub enrich: Value,
}

/// L'identifiant de la playlist d'une clé de liste ; `None` : « Titres likés ».
pub fn playlist_of(key: &str) -> Option<&str> {
    key.strip_prefix("playlist:")
}

impl Facts {
    /// Les rangées dans l'ordre de leur source.
    pub fn natural(&self, key: &str) -> Vec<Value> {
        let none = Vec::new();
        let rows = match playlist_of(key) {
            Some(id) => merge_playlist(self.source["entries"].as_array().unwrap_or(&none), &self.pending, id),
            None => merge_liked(self.source["items"].as_array().unwrap_or(&none), &self.pending),
        };
        library_first(rows, &self.owned)
    }

    /// Toute la liste est là (les likés arrivent par pages) : sinon, pas de glisser.
    fn complete(&self) -> bool {
        self.source["cursor"].is_null()
    }

    fn shared(&self) -> bool {
        self.source["isShared"] == true
    }

    async fn view(
        &self,
        context: &CoreContext,
        key: &str,
        natural: &[Value],
        query: &str,
        filter: Option<&str>,
    ) -> Result<ListViewTold, Refusal> {
        let Some(prefs) = &self.prefs else {
            return Ok(ListViewTold {
                order: (0..natural.len()).collect(),
                filters: Vec::new(),
                filter: "all".to_owned(),
                block: None,
                sorts: Vec::new(),
            });
        };
        let stats = stats_of(natural, &self.source, &self.pending, playlist_of(key).is_some());
        let rows = natural
            .iter()
            .zip(stats)
            .map(|(row, stats)| {
                let track = &row["track"];
                let artists: Vec<String> = track["artists"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|artist| artist["name"].as_str().map(str::to_owned))
                    .collect();
                let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
                ListViewRow {
                    subject: MusicListSubject {
                        key: text(&track["key"]),
                        title: text(&track["title"]),
                        artist: artists.first().cloned().unwrap_or_default(),
                        album: text(&track["album"]["title"]),
                        disc: track["discNumber"].as_f64(),
                        track: track["trackNumber"].as_f64(),
                        duration_ms: track["durationMs"].as_f64(),
                        year: track["year"].as_f64(),
                        recording: track["mbids"]["recording"].as_str().map(str::to_owned),
                        stats,
                    },
                    artists,
                    library: track["availability"] == "library",
                }
            })
            .collect();
        let ask = ListViewAsk {
            rows,
            prefs: prefs.clone(),
            query: query.to_owned(),
            filter: filter.map(str::to_owned),
            // Partagée : chacun son ordre ; les ajouts des autres au bout.
            newcomers: if self.shared() {
                MusicListNewcomers::End
            } else {
                MusicListNewcomers::After
            },
        };
        list_view(&context.services, &ask)
            .await
            .map_err(|_| Refusal("octave_unavailable"))
    }

    fn suggestions(&self) -> Vec<&Value> {
        let shown = self.enrich["offered"] == true && self.enrich["enabled"] == true;
        let all = self.enrich["suggestions"].as_array().filter(|_| shown);
        all.into_iter()
            .flatten()
            .filter(|one| one["track"]["key"].is_string())
            .collect()
    }

    /// Les rangées et leurs suggestions, chacune après son titre d'ancrage.
    fn placed(&self, rows: &[&Value], suggestions: &[&Value]) -> Vec<ListPageRow> {
        let keys: Vec<&str> = rows
            .iter()
            .map(|row| row["track"]["key"].as_str().unwrap_or_default())
            .collect();
        let anchors: Vec<Option<&str>> = suggestions.iter().map(|one| one["after"].as_str()).collect();
        place(&keys, &anchors)
            .into_iter()
            .map(|placed| match placed {
                Placed::Entry(index) => row_of(rows[index]),
                Placed::Suggestion(index) => suggestion_of(suggestions[index]),
            })
            .collect()
    }

    pub async fn page(&self, context: &CoreContext, key: &str) -> Result<ListPage, Refusal> {
        let natural = self.natural(key);
        let view = self.view(context, key, &natural, "", None).await?;
        let suggestions = self.suggestions();
        let shown: Vec<&Value> = view.order.iter().map(|index| &natural[*index]).collect();
        let rows = self.placed(&shown, &suggestions);
        let at: HashMap<&str, usize> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| (row.row_key.as_str(), index))
            .collect();
        let ranks = |keys: &[ListPageRow]| -> Vec<usize> {
            keys.iter()
                .filter_map(|row| at.get(row.row_key.as_str()).copied())
                .collect()
        };
        let all: Vec<&Value> = natural.iter().collect();
        let kept: Vec<&Value> = suggestions
            .iter()
            .filter(|one| one["keepOffline"] == true)
            .copied()
            .collect();
        let waiting = natural.iter().filter(|row| !row["pending"].is_null()).count();
        let total = match (playlist_of(key), self.source["total"].as_u64()) {
            // Les likés arrivent par pages : le serveur sait combien ils sont.
            (None, Some(total)) => total as usize + waiting,
            _ => natural.len(),
        };
        let prefs = self.prefs.clone();
        let duration_ms = natural
            .iter()
            .filter_map(|row| row["track"]["durationMs"].as_f64())
            .sum();
        Ok(ListPage {
            key: key.to_owned(),
            playlist: playlist_of(key).map(|_| self.header(total)),
            natural: ranks(&self.placed(&all, &[])),
            kept: ranks(&self.placed(&all, &kept)),
            rows,
            total,
            duration_ms,
            length: length_of(duration_ms),
            complete: self.complete(),
            ordered: prefs.is_some(),
            sort: prefs.as_ref().map_or("custom", |prefs| &prefs.sort).to_owned(),
            direction: prefs.as_ref().map_or("asc", |prefs| &prefs.direction).to_owned(),
            directions: directions(prefs.as_ref()),
            sorts: view.sorts,
            filters: view.filters,
            enrich: self.enrich.is_object().then(|| ListEnrich {
                offered: self.enrich["offered"] == true,
                enabled: self.enrich["offered"] == true && self.enrich["enabled"] == true,
                preparing: self.enrich["offered"] == true && self.enrich["preparing"] == true,
                keep_after_plays: self.enrich["keepAfterPlays"].as_i64().map(|plays| plays as i32),
                count: suggestions.len(),
            }),
        })
    }

    /// La playlist sans ses titres : ils sont dans les rangées.
    fn header(&self, total: usize) -> Value {
        let mut header = self.source.clone();
        if let Some(fields) = header.as_object_mut() {
            fields.remove("entries");
            // Ce que la page montre, pas ce que l'on savait des attentes quand la playlist a été lue.
            fields.insert("total".to_owned(), json!(total));
        }
        header
    }

    pub async fn shown(
        &self,
        context: &CoreContext,
        key: &str,
        query: &str,
        filter: Option<&str>,
    ) -> Result<ListShown, Refusal> {
        let natural = self.natural(key);
        let view = self.view(context, key, &natural, query, filter).await?;
        let rows: Vec<&Value> = view.order.iter().map(|index| &natural[*index]).collect();
        Ok(ListShown {
            count: rows.len(),
            rows: self
                .placed(&rows, &self.suggestions())
                .into_iter()
                .map(|row| row.row_key)
                .collect(),
            filter: view.filter,
            block: view.block,
        })
    }

    /// Un glisser de la rangée `row_key` à la place `to`, parmi les titres montrés (jamais les suggestions).
    pub async fn moved(
        &self,
        context: &CoreContext,
        key: &str,
        row_key: &str,
        to: usize,
    ) -> Result<Option<ListMoveTold>, Refusal> {
        let Some(prefs) = self.prefs.clone().filter(|_| self.complete()) else {
            return Ok(None);
        };
        let natural = self.natural(key);
        let view = self.view(context, key, &natural, "", None).await?;
        let rows: Vec<ListMoveRow> = natural.iter().map(move_row).collect();
        let shown: Vec<ListMoveRow> = view.order.iter().map(|index| rows[*index].clone()).collect();
        let Some(from) = shown
            .iter()
            .position(|row| row.row_key == row_key)
            .filter(|from| *from != to)
        else {
            return Ok(None);
        };
        Ok(Some(list_move(&ListMoveAsk {
            shown,
            full: None,
            natural: rows,
            from,
            to,
            prefs,
        })))
    }

    /// L'ordre glissé devient-il aussi celui de la playlist Jellyfin ? À soi seul : oui ; partagée : chacun le sien.
    pub fn orders_jellyfin(&self) -> bool {
        self.source["editable"] == true && !self.shared()
    }
}
