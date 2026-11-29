//! La REQUÊTE d'une URL de flux, lue comme Jellyfin la lit : sans égard à la
//! casse des noms (`playbackRights.ts`, shared : `queryParam`, `numberParam`,
//! `codecList`).
//!
//! Le TypeScript la tient dans un objet, parcouru dans l'ordre de ses clés :
//! quand deux noms ne diffèrent que par la casse (`Static`, `static`), c'est
//! le PREMIER écrit qui répond. D'où ce petit type, qui garde l'ordre.

use std::fmt;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use ts_rs::TS;

use super::js_number_parse::js_number;
use crate::text::js_trim;

/// Les paramètres d'une requête, dans l'ordre ; une valeur `None` vaut
/// `null` : le nom est là, sans réponse.
#[derive(Clone, Debug, Default, PartialEq, Eq, TS)]
#[ts(export, type = "Record<string, string | null>")]
pub struct RightsQuery(Vec<(String, Option<String>)>);

impl RightsQuery {
    /// Pose une valeur : un nom déjà là garde SA place (comme un objet JS).
    pub fn set(&mut self, name: impl Into<String>, value: Option<String>) {
        let name = name.into();
        match self.0.iter_mut().find(|(known, _)| *known == name) {
            Some(entry) => entry.1 = value,
            None => self.0.push((name, value)),
        }
    }

    pub fn from_pairs<N: Into<String>, V: Into<String>>(pairs: impl IntoIterator<Item = (N, V)>) -> Self {
        let mut query = Self::default();
        for (name, value) in pairs {
            query.set(name, Some(value.into()));
        }
        query
    }
}

impl<'de> Deserialize<'de> for RightsQuery {
    /// Un objet JSON, lu dans l'ordre du document (une table triée le perdrait).
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct QueryVisitor;
        impl<'de> Visitor<'de> for QueryVisitor {
            type Value = RightsQuery;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("un objet de paramètres de requête")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RightsQuery, A::Error> {
                let mut query = RightsQuery::default();
                while let Some((name, value)) = map.next_entry::<String, Option<String>>()? {
                    query.set(name, value);
                }
                Ok(query)
            }
        }
        deserializer.deserialize_map(QueryVisitor)
    }
}

/// Un paramètre, sans égard à la casse (Jellyfin lit ses requêtes ainsi).
pub fn query_param<'a>(query: &'a RightsQuery, name: &str) -> Option<&'a str> {
    let wanted = name.to_lowercase();
    query
        .0
        .iter()
        .find_map(|(key, value)| value.as_deref().filter(|_| key.to_lowercase() == wanted))
}

/// Le paramètre en nombre (`Number(valeur)` : une chaîne vide vaut 0) ; `None`
/// s'il est absent ou n'est pas un nombre fini.
pub(super) fn number_param(query: &RightsQuery, name: &str) -> Option<f64> {
    query_param(query, name)
        .map(js_number)
        .filter(|value| value.is_finite())
}

/// La liste de codecs d'un paramètre : minuscules, sans blancs, sans vides.
pub(super) fn codec_list(query: &RightsQuery, name: &str) -> Vec<String> {
    query_param(query, name)
        .unwrap_or_default()
        .to_lowercase()
        .split(',')
        .map(|codec| js_trim(codec).to_owned())
        .filter(|codec| !codec.is_empty())
        .collect()
}

/// Le paramètre vaut-il ce mot, sans égard à la casse (`…?.toLowerCase() === word`) ?
pub(super) fn param_is(query: &RightsQuery, name: &str, word: &str) -> bool {
    query_param(query, name).is_some_and(|value| value.to_lowercase() == word)
}
