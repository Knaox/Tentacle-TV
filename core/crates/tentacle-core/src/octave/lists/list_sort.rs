//! Le TRI d'une liste (`sortListItems`, `music/musicListOrder.ts`) et
//! l'identité d'un titre pour l'ordre personnalisé (`listAlias`).
//!
//! Le cœur décide QUOI trier et dans quel sens ; l'hôte COMPARE les textes
//! (`host::collation`, l'`Intl.Collator` de l'app : `sensitivity: "base"`,
//! `numeric: true`) — pas d'ICU dans le cœur.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;

use super::list_order::{ListOrderSubject, MusicListNewcomers, MusicListPrefs, apply_custom_order};
use crate::host::{HostError, HostServices, TextCollation, TextOrder};
use crate::octave::js;
use crate::text::js_trim;

/// Ce que le compte a fait d'un titre (dates en millisecondes).
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct MusicListStats {
    pub added_at: Option<f64>,
    pub plays: Option<f64>,
    pub last_played_at: Option<f64>,
}

/// Ce qu'un titre offre au tri.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct MusicListSubject {
    pub key: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub disc: Option<f64>,
    pub track: Option<f64>,
    pub duration_ms: Option<f64>,
    pub year: Option<f64>,
    pub recording: Option<String>,
    pub stats: Option<MusicListStats>,
}

/// Sans accents, en minuscules, tout ce qui n'est ni lettre ni chiffre réduit à une espace.
pub(super) fn fold(text: &str) -> String {
    let bare: String = text
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect();
    let mut out = String::new();
    for c in bare.to_lowercase().chars() {
        if c.is_alphabetic() || c.is_numeric() {
            out.push(c);
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    js_trim(&out).to_owned()
}

/// L'identité d'un titre pour l'ordre personnalisé : son MBID d'enregistrement,
/// sinon « titre | artiste » replié (64 unités au plus) ; rien s'il n'a ni l'un ni l'autre.
pub fn list_alias(recording: Option<&str>, title: &str, artist: &str) -> Option<String> {
    if let Some(recording) = recording.filter(|recording| !recording.is_empty()) {
        return Some(recording.to_owned());
    }
    let signature = format!("{}|{}", fold(title), fold(artist));
    (signature != "|").then(|| js::utf16_prefix(&format!("s:{signature}"), 64).to_owned())
}

/// Une valeur absente va TOUJOURS à la fin, quel que soit le sens.
fn nulls_last(a: Option<f64>, b: Option<f64>, descending: bool) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let order = a.partial_cmp(&b).unwrap_or(Ordering::Equal);
            if descending { order.reverse() } else { order }
        }
    }
}

/// Les textes d'un champ, classés par l'hôte ; un texte vide va toujours à la fin.
struct Texts<'a> {
    values: Vec<&'a str>,
    order: TextOrder,
}

impl Texts<'_> {
    fn compare(&self, a: usize, b: usize, descending: bool) -> Ordering {
        match (self.values[a].is_empty(), self.values[b].is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                let order = self.order.compare(a, b);
                if descending { order.reverse() } else { order }
            }
        }
    }
}

async fn texts<'a>(
    services: &HostServices,
    subjects: &'a [MusicListSubject],
    field: fn(&MusicListSubject) -> &str,
) -> Result<Texts<'a>, HostError> {
    let values: Vec<&str> = subjects.iter().map(field).collect();
    let collation = TextCollation::default().base().numeric();
    let order = services
        .collate(values.iter().map(|value| (*value).to_owned()).collect(), &collation)
        .await?;
    Ok(Texts { values, order })
}

/// Les rangs naturels dans l'ordre à montrer, selon la préférence de la liste.
pub async fn sort_list(
    services: &HostServices,
    subjects: &[MusicListSubject],
    prefs: &MusicListPrefs,
    newcomers: MusicListNewcomers,
) -> Result<Vec<usize>, HostError> {
    if prefs.sort == "custom" {
        let known: Vec<ListOrderSubject> = subjects
            .iter()
            .map(|subject| ListOrderSubject {
                key: subject.key.clone(),
                recording: subject.recording.clone(),
            })
            .collect();
        return Ok(apply_custom_order(&known, prefs.custom.as_deref(), newcomers));
    }
    let descending = prefs.direction == "desc";
    let by_text = matches!(prefs.sort.as_str(), "title" | "artist" | "album" | "year");
    // L'hôte n'est sollicité que pour un tri qui lit des textes.
    let (title, artist, album) = if by_text {
        (
            Some(texts(services, subjects, |s| &s.title).await?),
            Some(texts(services, subjects, |s| &s.artist).await?),
            Some(texts(services, subjects, |s| &s.album).await?),
        )
    } else {
        (None, None, None)
    };
    let text = |field: &Option<Texts<'_>>, a: usize, b: usize, down: bool| {
        field
            .as_ref()
            .map_or(Ordering::Equal, |texts| texts.compare(a, b, down))
    };
    let stats = |index: usize| subjects[index].stats.clone().unwrap_or_default();
    // L'album dans l'ordre de ses pistes (disque, puis piste), toujours croissant.
    let album_order = |a: usize, b: usize| {
        let (x, y) = (&subjects[a], &subjects[b]);
        nulls_last(x.disc.or(Some(1.0)), y.disc.or(Some(1.0)), false).then_with(|| nulls_last(x.track, y.track, false))
    };
    let compare = |a: usize, b: usize| -> Ordering {
        let (x, y) = (&subjects[a], &subjects[b]);
        match prefs.sort.as_str() {
            "title" => text(&title, a, b, descending).then_with(|| text(&artist, a, b, false)),
            "artist" => text(&artist, a, b, descending)
                .then_with(|| text(&album, a, b, false))
                .then_with(|| album_order(a, b))
                .then_with(|| text(&title, a, b, false)),
            "album" => text(&album, a, b, descending)
                .then_with(|| album_order(a, b))
                .then_with(|| text(&title, a, b, false)),
            "duration" => nulls_last(x.duration_ms, y.duration_ms, descending),
            "year" => nulls_last(x.year, y.year, descending)
                .then_with(|| text(&artist, a, b, false))
                .then_with(|| text(&album, a, b, false))
                .then_with(|| album_order(a, b)),
            "added" => nulls_last(stats(a).added_at, stats(b).added_at, descending),
            "plays" => nulls_last(stats(a).plays.or(Some(0.0)), stats(b).plays.or(Some(0.0)), descending)
                .then_with(|| nulls_last(stats(a).last_played_at, stats(b).last_played_at, true)),
            "lastPlayed" => nulls_last(stats(a).last_played_at, stats(b).last_played_at, descending),
            _ => Ordering::Equal,
        }
    };
    // « Dernier ajout » : à date égale, l'ordre naturel suit le sens ; ailleurs il départage dans son ordre.
    let natural_down = prefs.sort == "added" && descending;
    let mut order: Vec<usize> = (0..subjects.len()).collect();
    order.sort_by(|&a, &b| compare(a, b).then_with(|| if natural_down { b.cmp(&a) } else { a.cmp(&b) }));
    Ok(order)
}
