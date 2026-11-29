//! Le lecteur de WebVTT partagé (calque de sous-titres de la TV et du mobile).
//!
//! Portage à l'identique de `parseVttCues` et `cueAt` (`subtitles/vtt.ts`,
//! shared). Entrée : le fichier `…/Subtitles/{index}/Stream.vtt` entier rendu
//! par Jellyfin (conversion SRT / ASS → WebVTT côté serveur, balisage source
//! fuité — voir `tags`). Sortie : les répliques triées, leur texte en segments
//! stylés, leur ancrage vertical résolu (`{\anX}` l'emporte sur le réglage
//! `line:NN%`, le bas par défaut). Une réplique vide après nettoyage part.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::tags::{SubtitleAnchor, SubtitleSegment, tokenize_cue_text};
use super::vtt_time::{anchor_from_settings, parse_timestamp};
use crate::playback::tracks::js_text::is_word_char;
use crate::text::{is_js_whitespace, js_trim};

/// Une réplique. `start` et `end` : des secondes, sur la ligne de temps du média.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SubtitleCue {
    pub start: f64,
    pub end: f64,
    /// Les lignes affichées, chacune en segments de style homogène.
    pub lines: Vec<Vec<SubtitleSegment>>,
    /// L'ancrage vertical résolu (le bas par défaut).
    pub anchor: SubtitleAnchor,
}

/// `text.split(/\n{2,}/)` : les blocs que séparent au moins deux fins de ligne.
fn split_blocks(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut blocks = Vec::new();
    let (mut start, mut at) = (0, 0);
    while at < bytes.len() {
        if bytes[at] != b'\n' {
            at += 1;
            continue;
        }
        let run = bytes[at..].iter().take_while(|byte| **byte == b'\n').count();
        if run >= 2 {
            blocks.push(&text[start..at]);
            start = at + run;
        }
        at += run;
    }
    blocks.push(&text[start..]);
    blocks
}

/// `/^(WEBVTT|NOTE|STYLE|REGION)\b/` : l'en-tête et les blocs qui ne sont pas des répliques.
fn is_header_line(line: &str) -> bool {
    ["WEBVTT", "NOTE", "STYLE", "REGION"].iter().any(|keyword| {
        line.strip_prefix(keyword)
            .is_some_and(|rest| !rest.chars().next().is_some_and(is_word_char))
    })
}

/// La réplique d'un bloc, ou `None` : en-tête, note, bloc sans ligne de temps,
/// horodatage illisible, texte vide après nettoyage.
fn cue_of_block(block: &str) -> Option<SubtitleCue> {
    let lines: Vec<&str> = block.split('\n').filter(|line| !line.is_empty()).collect();
    // L'en-tête et les notes AVANT la recherche de « --> » (une NOTE peut en contenir).
    if is_header_line(lines.first()?) {
        return None;
    }
    let time_line = lines.iter().position(|line| line.contains("-->"))?;
    let mut sides = lines[time_line].split("-->");
    let start = sides.next()?;
    let end_part = sides.next().filter(|part| !part.is_empty())?;
    // L'horodatage de fin, puis les réglages de la réplique.
    let mut end_tokens = js_trim(end_part)
        .split(is_js_whitespace)
        .filter(|token| !token.is_empty());
    let start = parse_timestamp(start);
    let end = parse_timestamp(end_tokens.next().unwrap_or_default());
    if !start.is_finite() || !end.is_finite() {
        return None;
    }
    let text = tokenize_cue_text(&lines[time_line + 1..].join("\n"));
    if text.lines.is_empty() {
        return None;
    }
    let anchor = text
        .anchor
        .or_else(|| anchor_from_settings(&end_tokens.collect::<Vec<&str>>().join(" ")))
        .unwrap_or(SubtitleAnchor::Bottom);
    Some(SubtitleCue {
        start,
        end,
        lines: text.lines,
        anchor,
    })
}

/// Lit un fichier WebVTT entier en répliques stylées, triées par début.
/// ⚠️ Un `\r` est RETIRÉ, jamais changé en fin de ligne : un fichier aux fins
/// de ligne `\r` seules n'est qu'une longue ligne.
pub fn parse_vtt_cues(vtt: &str) -> Vec<SubtitleCue> {
    let text = vtt.strip_prefix('\u{FEFF}').unwrap_or(vtt).replace('\r', "");
    let mut cues: Vec<SubtitleCue> = split_blocks(&text).into_iter().filter_map(cue_of_block).collect();
    // Tri STABLE, comme `Array.prototype.sort` ; les débuts sont finis, et
    // `-0` vaut `0` (le signe de `a.start - b.start`).
    cues.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap_or(Ordering::Equal));
    cues
}

/// L'indice de la réplique à l'écran à l'instant `t` (secondes) — recherche
/// dichotomique dans des répliques triées (`parse_vtt_cues`).
pub fn cue_index_at(cues: &[SubtitleCue], t: f64) -> Option<usize> {
    let mut low = 0;
    let mut high = cues.len();
    while low < high {
        let middle = (low + high - 1) / 2;
        let cue = &cues[middle];
        if t < cue.start {
            high = middle;
        } else if t > cue.end {
            low = middle + 1;
        } else {
            return Some(middle);
        }
    }
    None
}

/// La réplique à l'écran à l'instant `t` (secondes), ou `None`. Rend la
/// réplique du tableau elle-même : tant que la même reste à l'écran, un calque
/// peut ne se redessiner qu'au changement.
pub fn cue_at(cues: &[SubtitleCue], t: f64) -> Option<&SubtitleCue> {
    cue_index_at(cues, t).map(|index| &cues[index])
}
