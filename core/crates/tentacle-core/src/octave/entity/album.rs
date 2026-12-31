//! CE QUI SE TIRE D'UN ALBUM — `albumModel.ts`, `music/albumNotes.ts`, `totalDurationParts`. PUR.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::text::js_trim;
use crate::text::when::{WhenStyle, format_day_text};

/// Un numéro absent : le disque 1, la piste 0.
fn number(track: &Value, name: &str, absent: f64) -> f64 {
    track[name].as_f64().unwrap_or(absent)
}

pub(super) fn disc_of(track: &Value) -> f64 {
    number(track, "discNumber", 1.0)
}

/// Les titres dans l'ordre disque puis piste (`inDiscOrder`), à égalité dans l'ordre reçu.
pub(super) fn in_disc_order(mut tracks: Vec<Value>) -> Vec<Value> {
    tracks.sort_by(|a, b| {
        disc_of(a)
            .total_cmp(&disc_of(b))
            .then_with(|| number(a, "trackNumber", 0.0).total_cmp(&number(b, "trackNumber", 0.0)))
    });
    tracks
}

/// Une date `AAAA-MM-JJ` en toutes lettres ; une date partielle (`AAAA`, `AAAA-MM`) n'en est pas une.
pub(super) fn long_date(date: Option<&str>, lang: &str) -> Option<String> {
    format_day_text(date?, lang, WhenStyle::DayLong)
}

/// Un morceau d'une ligne de notes : du texte, ou un lien (`url`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveNotePart")]
pub struct NotePart {
    pub text: String,
    /// Une adresse http(s), et rien d'autre ; `null` : du texte.
    pub url: Option<String>,
}

/// Où commence la prochaine adresse d'une ligne.
fn next_link(line: &str) -> Option<usize> {
    match (line.find("https://"), line.find("http://")) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// `https?:\/\/[^\s<>"«»]+`, sans la ponctuation qui termine une phrase.
fn link_at(text: &str) -> Option<&str> {
    let scheme = text.find("://")? + 3;
    let stops = |c: char| crate::text::is_js_whitespace(c) || matches!(c, '<' | '>' | '"' | '«' | '»');
    let end = text[scheme..].find(stops).map_or(text.len(), |at| scheme + at);
    if end == scheme {
        return None;
    }
    Some(text[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']']))
}

fn parts_of(line: &str) -> Vec<NotePart> {
    let mut out: Vec<NotePart> = Vec::new();
    // Du texte à la suite d'un texte est le même texte.
    let plain = |text: &str, out: &mut Vec<NotePart>| {
        if text.is_empty() {
            return;
        }
        match out.last_mut().filter(|last| last.url.is_none()) {
            Some(last) => last.text.push_str(text),
            None => out.push(NotePart {
                text: text.to_owned(),
                url: None,
            }),
        }
    };
    let mut rest = line;
    while let Some(at) = next_link(rest) {
        plain(&rest[..at], &mut out);
        rest = &rest[at..];
        // « https:// » tout seul n'est pas une adresse.
        let Some(link) = link_at(rest) else {
            let past = rest.find("://").map_or(rest.len(), |at| at + 3);
            plain(&rest[..past], &mut out);
            rest = &rest[past..];
            continue;
        };
        out.push(NotePart {
            text: link.to_owned(),
            url: Some(link.to_owned()),
        });
        rest = &rest[link.len()..];
    }
    plain(rest, &mut out);
    out
}

/// Les notes d'un album (sa description), ligne par ligne, sans les vides (`albumNotesOf`).
pub(super) fn notes(description: Option<&str>) -> Vec<Vec<NotePart>> {
    description
        .unwrap_or_default()
        .split('\n')
        .map(js_trim)
        .filter(|line| !line.is_empty())
        .map(parts_of)
        .collect()
}
