//! LA FILE DES LANGUES CHANGÉES SANS SERVEUR — règles pures (retours du 05/12, demande 3).
//!
//! Hors ligne, un geste sur « Pistes par bibliothèque » s'applique tout de suite à la copie de
//! l'appareil (la lecture locale la lit aussitôt) et rejoint une file : UNE entrée par
//! bibliothèque, la dernière valeur gagne — mais la BASE (ce que l'appareil savait du serveur
//! avant le premier geste) reste celle du premier, c'est elle qui dit si le serveur a bougé.
//!
//! Au retour du réseau, chaque entrée se tranche contre la ligne du serveur (`settle`) :
//! - le serveur a déjà cette valeur → rien à envoyer ;
//! - le serveur DATE sa ligne (`updatedAt`) → la plus récente gagne (le geste de l'appareil à
//!   égalité) ;
//! - sans date (serveur d'avant) : le serveur n'a pas bougé depuis la base → l'appareil pousse ;
//!   il a bougé → le choix fait ailleurs reste (jamais écrasé sans preuve qu'il est plus ancien).
//!
//! Les horloges sont celles de l'appareil (le geste) et du serveur (`updatedAt`) : un écart
//! entre elles se lit tel quel.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::LibraryPreference;
use crate::offline::rules::js_date::js_date_parse;

/// Les trois valeurs d'une préférence, comparables.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackValues {
    #[serde(default)]
    pub audio_lang: Option<String>,
    #[serde(default)]
    pub subtitle_lang: Option<String>,
    pub subtitle_mode: String,
}

/// Une ligne du serveur telle que l'appareil la photographie (`GET /api/preferences`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerPref {
    pub library_id: String,
    #[serde(flatten)]
    pub values: TrackValues,
    /// `updatedAt` du serveur, en millisecondes ; `None` : il ne la date pas.
    #[serde(default)]
    pub updated_at: Option<i64>,
}

/// Un geste fait sans serveur, en attente. ⚠️ Rangé sur l'appareil : les noms ne changent pas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingPref {
    pub library_id: String,
    /// `None` : la préférence est retirée (« Réinitialiser »).
    #[serde(default)]
    pub wanted: Option<TrackValues>,
    /// Le DERNIER geste, horloge de l'appareil (ms).
    pub at: i64,
    /// La ligne du serveur que l'appareil connaissait avant le PREMIER geste ; `None` : aucune.
    #[serde(default)]
    pub base: Option<TrackValues>,
}

/// Ce que devient une entrée au retour du réseau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settle {
    /// Envoyer le geste de l'appareil.
    Push,
    /// Le serveur a déjà cette valeur.
    AlreadyThere,
    /// Le serveur a changé ailleurs, plus récemment (ou sans date) : il garde sa valeur.
    ServerWins,
}

impl From<&LibraryPreference> for TrackValues {
    fn from(pref: &LibraryPreference) -> Self {
        Self {
            audio_lang: pref.audio_lang.clone().filter(|lang| !lang.is_empty()),
            subtitle_lang: pref.subtitle_lang.clone().filter(|lang| !lang.is_empty()),
            subtitle_mode: pref.subtitle_mode.clone(),
        }
    }
}

/// `updatedAt` tel qu'un serveur le rend : un nombre (ms) ou une date ISO.
pub fn updated_at_of(row: &Value) -> Option<i64> {
    match row.get("updatedAt")? {
        Value::Number(number) => number.as_f64().map(|ms| ms as i64),
        Value::String(text) => js_date_parse(text)
            .filter(|date| !date.local)
            .map(|date| date.ms as i64),
        _ => None,
    }
}

/// La photo du serveur : les lignes lisibles, avec leur date s'il en donne une.
pub fn photo_of(rows: &Value) -> Vec<ServerPref> {
    rows.as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let pref: LibraryPreference = serde_json::from_value(row.clone()).ok()?;
            Some(ServerPref {
                values: TrackValues::from(&pref),
                library_id: pref.library_id,
                updated_at: updated_at_of(row),
            })
        })
        .collect()
}

/// Range un geste : la dernière valeur gagne, la base est celle du premier geste en attente.
pub fn queue_edit(
    pending: &mut Vec<PendingPref>,
    photo: &[ServerPref],
    library_id: &str,
    wanted: Option<TrackValues>,
    at: i64,
) {
    let base = match pending.iter().position(|entry| entry.library_id == library_id) {
        Some(at_index) => pending.remove(at_index).base,
        None => photo
            .iter()
            .find(|row| row.library_id == library_id)
            .map(|row| row.values.clone()),
    };
    pending.push(PendingPref {
        library_id: library_id.to_owned(),
        wanted,
        at,
        base,
    });
}

/// Ce que l'appareil applique : la photo du serveur, les gestes en attente par-dessus.
pub fn effective(photo: &[ServerPref], pending: &[PendingPref]) -> Vec<LibraryPreference> {
    let as_pref = |library_id: &str, values: &TrackValues| LibraryPreference {
        library_id: library_id.to_owned(),
        audio_lang: values.audio_lang.clone(),
        subtitle_lang: values.subtitle_lang.clone(),
        subtitle_mode: values.subtitle_mode.clone(),
    };
    let mut rows: Vec<LibraryPreference> = photo
        .iter()
        .filter(|row| !pending.iter().any(|entry| entry.library_id == row.library_id))
        .map(|row| as_pref(&row.library_id, &row.values))
        .collect();
    rows.extend(
        pending
            .iter()
            .filter_map(|entry| entry.wanted.as_ref().map(|values| as_pref(&entry.library_id, values))),
    );
    rows
}

/// Tranche une entrée contre la ligne du serveur (`None` : il n'en a pas).
pub fn settle(entry: &PendingPref, server: Option<&ServerPref>) -> Settle {
    let current = server.map(|row| &row.values);
    if current == entry.wanted.as_ref() {
        return Settle::AlreadyThere;
    }
    if let Some(updated_at) = server.and_then(|row| row.updated_at) {
        return if updated_at > entry.at {
            Settle::ServerWins
        } else {
            Settle::Push
        };
    }
    if current == entry.base.as_ref() {
        Settle::Push
    } else {
        Settle::ServerWins
    }
}
