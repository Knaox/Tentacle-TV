//! La LISIBILITÉ d'un titre — `octave/trackPlayability.ts`,
//! `octave/unavailableTrack.ts` et `octave/playabilityPatch.ts`, à l'identique.
//!
//! L'extension dit `playable` : « yes », « no » (le mot dans `playableReason`,
//! et `unavailable` posé aussi) ou « unknown ». Une extension d'avant n'envoie
//! que `unavailable`. `unknown` n'est JAMAIS grisé ; un titre de la
//! bibliothèque se lit toujours.

mod book;
pub mod probe;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::js;
use super::track::{Track, TrackRef};

pub use book::{LEARNED_MAX, PlayabilityBook, PlayabilityPatch};

/// Les raisons que CE cœur sait dire ; toute autre devient « other ».
const KNOWN_REASONS: [&str; 9] = [
    "unavailable",
    "region",
    "premium",
    "members",
    "age",
    "noStream",
    "preview",
    "notStreamable",
    "notPublic",
];

/// Ce que le client montre : lisible, pas lisible (grisé), ou pas encore su.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct TrackPlayability {
    /// « playable », « unplayable » ou « unknown » (rendu comme lisible).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub state: crate::wire::FixedStr,
    /// Posée pour « unplayable » seulement.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub reason: Option<crate::wire::FixedStr>,
    /// Grisé, et un geste de lecture ne lance rien.
    pub greyed: bool,
}

const PLAYABLE: TrackPlayability = TrackPlayability {
    state: "playable",
    reason: None,
    greyed: false,
};
const UNKNOWN: TrackPlayability = TrackPlayability {
    state: "unknown",
    reason: None,
    greyed: false,
};

/// La raison DITE : une raison inconnue de ce cœur devient « other ».
pub fn reason_of(raw: Option<&Value>) -> &'static str {
    js::text(raw)
        .and_then(|text| KNOWN_REASONS.iter().find(|known| **known == text))
        .copied()
        .unwrap_or("other")
}

fn unplayable(raw: Option<&Value>) -> TrackPlayability {
    TrackPlayability {
        state: "unplayable",
        reason: Some(reason_of(raw)),
        greyed: true,
    }
}

pub fn track_playability(track: &Track) -> TrackPlayability {
    if track.truthy("jellyfinId") {
        return PLAYABLE;
    }
    // Le contrat d'ol3 d'abord : il fait foi dès qu'il est là.
    match track.text("playable") {
        Some("yes") => return PLAYABLE,
        Some("unknown") => return UNKNOWN,
        // Le mot du sondage d'abord, sinon la marque posée avec lui.
        Some("no") => return unplayable(track.field("playableReason").or(track.field("unavailable"))),
        _ => {}
    }
    // `playable` inconnu de ce cœur, ou absent (extension d'avant) : la marque de « fl ».
    match track.field("unavailable") {
        Some(mark) => unplayable(Some(mark)),
        None => PLAYABLE,
    }
}

/// La clé i18n (espace `music`) de la phrase qui dit pourquoi.
pub fn unplayable_reason_key(reason: Option<&str>) -> String {
    format!("unplayableTrack.reason.{}", reason.unwrap_or("other"))
}

/// Un état arrivé après coup, posé sur le titre ; `None` : rien ne change
/// (le TypeScript rendait alors le MÊME objet).
pub fn with_playability(track: &Track, playable: &str, reason: Option<&str>) -> Option<Track> {
    // « unknown » n'apprend rien : il n'efface jamais un état su.
    if track.truthy("jellyfinId") || playable == "unknown" {
        return None;
    }
    let no = playable == "no";
    // `no` pose aussi la marque de « fl » : la file et le hors ligne la lisent.
    let unavailable = match (no, track.field("unavailable")) {
        (true, Some(mark)) => mark.clone(),
        (true, None) => Value::from("notStreamable"),
        (false, _) => Value::Null,
    };
    let playable_reason = match (no, reason) {
        (true, Some(word)) => Value::from(word),
        _ => Value::Null,
    };
    let unchanged = track.text("playable") == Some(playable)
        && track.field("unavailable").unwrap_or(&Value::Null) == &unavailable
        && track.field("playableReason").unwrap_or(&Value::Null) == &playable_reason;
    if unchanged {
        return None;
    }
    Some(track.with([
        ("playable".to_owned(), Value::from(playable)),
        ("unavailable".to_owned(), unavailable),
        ("playableReason".to_owned(), playable_reason),
    ]))
}

/// Le titre avec l'état APPRIS posé ; `None` : rien d'appris, ou rien qui change.
pub fn with_learned_playability(track: &Track, book: &PlayabilityBook) -> Option<Track> {
    if track.truthy("jellyfinId") {
        return None;
    }
    let patch = book.learned(track.key())?;
    with_playability(track, &patch.playable, patch.reason.as_deref())
}

/// Ce qu'une rangée montre d'un titre MAINTENANT : gardé sur l'appareil, il se lit depuis son fichier ; sinon ce qu'on a
/// appris depuis, et à défaut ce qu'il dit de lui-même.
pub fn playability_now(track: &Track, book: &PlayabilityBook) -> TrackPlayability {
    if book.is_kept(track.key()) {
        return PLAYABLE;
    }
    match with_learned_playability(track, book) {
        Some(learned) => track_playability(&learned),
        None => track_playability(track),
    }
}

/// Un état appris, tel qu'une rangée le montre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveLearnedPlayability")]
pub struct LearnedPlayability {
    pub key: String,
    pub playability: TrackPlayability,
}

/// L'état de ces titres après ce qui vient d'être appris.
pub fn learned_states(keys: &[String], book: &PlayabilityBook) -> Vec<LearnedPlayability> {
    let shown = |key: &String| {
        let patch = book.learned(key)?;
        Some(LearnedPlayability {
            key: key.clone(),
            playability: match patch.playable.as_str() {
                "no" if !book.is_kept(key) => {
                    unplayable(Some(&Value::from(patch.reason.as_deref().unwrap_or("notStreamable"))))
                }
                _ => PLAYABLE,
            },
        })
    };
    keys.iter().filter_map(shown).collect()
}

/// Grisé et jamais lancé — l'état appris depuis compris ; un titre GARDÉ sur
/// l'appareil se lit depuis son fichier : jamais grisé, jamais sauté.
pub fn is_track_unavailable(track: &Track, book: &PlayabilityBook) -> bool {
    let key = track.key();
    if key.is_empty() {
        return track_playability(track).greyed;
    }
    if book.is_kept(key) {
        return false;
    }
    match with_learned_playability(track, book) {
        Some(learned) => track_playability(&learned).greyed,
        None => track_playability(track).greyed,
    }
}

/// Ce que le compte peut faire d'un titre illisible.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct UnplayableActionsInput {
    pub can_like: bool,
    pub can_add_to_playlist: bool,
    pub liked: bool,
}

/// Ce que l'avis (web, bureau) ou la feuille (mobile) d'un titre illisible dit
/// et propose — mêmes mots partout.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct UnplayableNotice {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub title_key: crate::wire::FixedStr,
    pub reason_key: String,
    /// « Il reste disponible… » : s'il reste un geste, ou qu'il est déjà aimé.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub keep_key: Option<crate::wire::FixedStr>,
    /// Le geste principal d'abord (la playlist, sinon le favori), puis l'autre.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub gestures: Vec<&'static str>,
    pub liked: bool,
}

pub fn unplayable_notice(track: &Track, input: UnplayableActionsInput) -> UnplayableNotice {
    let liked = input.can_like && input.liked;
    let mut gestures = Vec::new();
    if input.can_add_to_playlist {
        gestures.push("addToPlaylist");
    }
    if input.can_like && !liked {
        gestures.push("like");
    }
    UnplayableNotice {
        title_key: "unplayableTrack.title",
        reason_key: unplayable_reason_key(track_playability(track).reason),
        keep_key: (!gestures.is_empty() || liked).then_some("unplayableTrack.keep"),
        gestures,
        liked,
    }
}

/// Le titre d'une entrée, marqué illisible (`refusedQueue` : la file le sautera).
pub fn refused(track: &TrackRef, reason: Option<&str>) -> Option<TrackRef> {
    with_playability(track, "no", reason).map(TrackRef::new)
}

#[cfg(test)]
mod tests;
