//! LE TRI DE TEXTE « comme `localeCompare` » — un service de l'hôte.
//!
//! Classer des titres, des noms d'artistes ou de comptes comme le moteur
//! d'avant demande les règles de chaque langue (accents, casse, « 2 » avant
//! « 10 ») : c'est ICU, plusieurs mégaoctets de tables, et il est déjà dans le
//! moteur JavaScript de chaque app. Pas d'ICU dans le cœur : le cœur décide
//! QUOI trier et dans quel sens, l'hôte COMPARE — par `Intl.Collator`, donc à
//! l'identique, langue de l'appareil comprise.
//!
//! L'hôte rend un RANG par clé : deux clés que la langue tient pour égales
//! ont le même rang. De quoi tout faire dans le cœur — croissant, décroissant
//! (les égaux gardent leur ordre, comme `Array.prototype.sort`), plusieurs
//! critères :
//!
//! ```ignore
//! // names.sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base", numeric: true }))
//! let collation = TextCollation::default().base().numeric();
//! let sorted = context.services.sort_by_text(names, |name| name.clone(), &collation).await?;
//!
//! // Plusieurs critères : l'artiste, puis l'année.
//! let order = context.services.collate(artists, &collation).await?;
//! indices.sort_by(|&a, &b| order.compare(a, b).then(years[a].cmp(&years[b])));
//! ```

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bridge::{HostRequest, HostResult};
use super::services::{HostError, HostServices};

/// Ce qui distingue deux textes — l'option `sensitivity` d'`Intl.Collator`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TextSensitivity {
    /// Les lettres seules : « a » = « á » = « A ».
    Base,
    /// Les lettres et les accents : « a » ≠ « á », « a » = « A ».
    Accent,
    /// Les lettres et la casse : « a » ≠ « A », « a » = « á ».
    Case,
    /// Tout compte (ce que vaut `localeCompare` sans option).
    Variant,
}

/// Comment comparer : les arguments de `localeCompare(b, locale, options)`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TextCollation {
    /// La langue (« fr ») ; `null` : celle de l'appareil — le `undefined` de
    /// JavaScript.
    pub locale: Option<String>,
    /// `null` : le défaut du moteur (`variant` pour un tri).
    pub sensitivity: Option<TextSensitivity>,
    /// Vrai : les suites de chiffres se comparent en nombres (« 2 » < « 10 »).
    pub numeric: bool,
}

impl TextCollation {
    /// `localeCompare(b, "fr")`.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// `{ sensitivity: "base" }`.
    pub fn base(self) -> Self {
        self.sensitivity(TextSensitivity::Base)
    }

    pub fn sensitivity(mut self, sensitivity: TextSensitivity) -> Self {
        self.sensitivity = Some(sensitivity);
        self
    }

    /// `{ numeric: true }`.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }
}

/// Le classement rendu par l'hôte : le rang de chaque clé, dans l'ordre où
/// elles ont été données.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextOrder {
    ranks: Vec<u32>,
}

impl TextOrder {
    /// Un classement d'après ses rangs (un par clé).
    pub fn from_ranks(ranks: Vec<u32>) -> Self {
        Self { ranks }
    }

    pub fn len(&self) -> usize {
        self.ranks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ranks.is_empty()
    }

    /// Le rang de la clé `index` ; deux clés égales pour la langue ont le même.
    pub fn rank(&self, index: usize) -> u32 {
        self.ranks.get(index).copied().unwrap_or(u32::MAX)
    }

    /// `keys[a].localeCompare(keys[b], …)`, ramené à un ordre.
    pub fn compare(&self, a: usize, b: usize) -> Ordering {
        self.rank(a).cmp(&self.rank(b))
    }

    /// Les indices des clés, triés — les égaux dans leur ordre d'origine
    /// (`Array.prototype.sort` est stable).
    pub fn sorted_indices(&self) -> Vec<usize> {
        let mut indices: Vec<usize> = (0..self.ranks.len()).collect();
        indices.sort_by(|&a, &b| self.compare(a, b));
        indices
    }
}

impl HostServices {
    /// Demande à l'hôte de classer `keys`. Zéro ou une clé : rien n'est demandé.
    pub async fn collate(&self, keys: Vec<String>, collation: &TextCollation) -> Result<TextOrder, HostError> {
        let count = keys.len();
        if count < 2 {
            return Ok(TextOrder::from_ranks(vec![0; count]));
        }
        let request = HostRequest::Collate {
            keys,
            collation: collation.clone(),
        };
        match self.call(request).await {
            // Un rang par clé, ni plus ni moins : sinon la réponse n'est pas la nôtre.
            HostResult::Ranks { ranks } if ranks.len() == count => Ok(TextOrder::from_ranks(ranks)),
            HostResult::Failed { code } => Err(HostError::from_code(&code)),
            _ => Err(HostError::Failed),
        }
    }

    /// Trie `items` par leur texte :
    /// `items.sort((a, b) => key(a).localeCompare(key(b), locale, options))`.
    pub async fn sort_by_text<T>(
        &self,
        items: Vec<T>,
        key: impl Fn(&T) -> String,
        collation: &TextCollation,
    ) -> Result<Vec<T>, HostError> {
        let order = self.collate(items.iter().map(&key).collect(), collation).await?;
        let mut slots: Vec<Option<T>> = items.into_iter().map(Some).collect();
        Ok(order
            .sorted_indices()
            .into_iter()
            .filter_map(|index| slots.get_mut(index).and_then(Option::take))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::testing::TestHost;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn titles_are_sorted_like_locale_compare_would() {
        let host = TestHost::new();
        let services = host.context().services;
        let collation = TextCollation::default().base().numeric();
        let sorted = host
            .block_on(services.sort_by_text(
                names(&["Épisode 10", "zèbre", "épisode 2", "Avatar", "Zèbre", "été"]),
                |name| name.clone(),
                &collation,
            ))
            .unwrap();
        // Les accents et la casse ne comptent pas, « 2 » vient avant « 10 »,
        // et les égaux (« zèbre », « Zèbre ») gardent leur ordre d'origine.
        assert_eq!(
            sorted,
            names(&["Avatar", "épisode 2", "Épisode 10", "été", "zèbre", "Zèbre"])
        );
    }

    #[test]
    fn ranks_let_the_core_sort_both_ways_and_on_several_criteria() {
        let host = TestHost::new();
        let services = host.context().services;
        let artists = names(&["Björk", "abba", "ABBA", "Björk"]);
        let years = [1997_u16, 1976, 1974, 1993];
        let order = host
            .block_on(services.collate(artists, &TextCollation::default().base()))
            .unwrap();
        assert_eq!(order.rank(1), order.rank(2), "égaux pour la langue : le même rang");
        assert_eq!(order.compare(1, 0), Ordering::Less);

        // L'artiste, puis l'année.
        let mut by_artist_then_year: Vec<usize> = (0..4).collect();
        by_artist_then_year.sort_by(|&a, &b| order.compare(a, b).then(years[a].cmp(&years[b])));
        assert_eq!(by_artist_then_year, vec![2, 1, 3, 0]);
        // Décroissant : les égaux restent dans leur ordre d'origine, comme en JavaScript.
        let mut descending: Vec<usize> = (0..4).collect();
        descending.sort_by(|&a, &b| order.compare(b, a));
        assert_eq!(descending, vec![0, 3, 1, 2]);
    }

    #[test]
    fn nothing_is_asked_for_less_than_two_keys_and_a_wrong_answer_is_refused() {
        let host = TestHost::new();
        let services = host.context().services;
        let collation = TextCollation::default();
        assert_eq!(
            host.block_on(services.collate(names(&["seul"]), &collation))
                .unwrap()
                .len(),
            1
        );
        assert!(host.platform.calls().is_empty());

        // Un hôte qui rend autre chose qu'un rang par clé.
        host.platform.collate_with(|_, _| vec![0]);
        assert_eq!(
            host.block_on(services.collate(names(&["a", "b"]), &collation)),
            Err(HostError::Failed)
        );
        // Un hôte qui ne sait pas trier (aucun moteur JavaScript derrière lui).
        host.platform.fail(true);
        assert_eq!(
            host.block_on(services.sort_by_text(names(&["a", "b"]), |name| name.clone(), &collation)),
            Err(HostError::Failed)
        );
    }

    #[test]
    fn the_request_carries_the_arguments_of_locale_compare() {
        let host = TestHost::new();
        let services = host.context().services;
        let collation = TextCollation::default().locale("fr").base().numeric();
        host.block_on(services.collate(names(&["b", "a"]), &collation)).unwrap();
        let request = serde_json::to_value(&host.platform.calls()[0]).unwrap();
        assert_eq!(
            request,
            serde_json::json!({ "kind": "collate", "keys": ["b", "a"],
                "collation": { "locale": "fr", "sensitivity": "base", "numeric": true } })
        );
    }
}
