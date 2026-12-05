//! ENRICHIR une playlist (M-18, vague 4M ; contrat de l'axe 7 § 2) — PUR : l'état vient du serveur
//! (`MusicEnrichState`, par playlist et par compte), le client le montre TEL QUEL. Ici : la place de chaque
//! suggestion dans la liste affichée (`placeEnrichSuggestions` du contrat, mêmes cas), ce qui se montre (rien sans
//! `offered`), et ce qu'une playlist gardée hors ligne emporte (seulement `keepOffline` : le serveur l'a dit après
//! « Après combien d'écoutes complètes ? » de l'extension — un seul compteur, le sien).

use std::collections::HashMap;

use serde_json::Value;

use crate::octave::track::{Track, TrackRef};

/// Le champ qu'un client pose sur le titre d'une suggestion d'Enrichir (l'identifiant de la suggestion) : lancée
/// depuis la playlist enrichie, elle entre dans la file MARQUÉE « suggéré » (`QueueItem::suggested`), comme une
/// suggestion de la lecture continue — jamais une graine, jamais gardée hors ligne.
pub const SUGGESTION_FIELD: &str = "enrichSuggestionId";

/// Une suggestion intercalée (`MusicEnrichSuggestion`).
#[derive(Clone, Debug)]
pub struct EnrichSuggestion {
    pub id: String,
    pub track: TrackRef,
    /// Juste après le PREMIER titre de cette clé ; `None` : tout en haut.
    pub after: Option<String>,
    pub plays: u32,
    pub keep_offline: bool,
}

/// L'état d'Enrichir d'une playlist, tel que le serveur le rend.
#[derive(Clone, Debug, Default)]
pub struct EnrichState {
    pub offered: bool,
    pub enabled: bool,
    pub preparing: bool,
    pub keep_after_plays: Option<u32>,
    pub suggestions: Vec<EnrichSuggestion>,
}

impl EnrichState {
    /// D'après `MusicEnrichState` ; une forme illisible : rien d'offert.
    pub fn read(value: &Value) -> Self {
        let flag = |name: &str| value.get(name).and_then(Value::as_bool).unwrap_or(false);
        let suggestions = value
            .get("suggestions")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(read_suggestion).collect())
            .unwrap_or_default();
        Self {
            offered: flag("offered"),
            enabled: flag("enabled"),
            preparing: flag("preparing"),
            keep_after_plays: value
                .get("keepAfterPlays")
                .and_then(Value::as_u64)
                .map(|n| u32::try_from(n).unwrap_or(u32::MAX)),
            suggestions,
        }
    }

    /// Ce qui se montre : rien sans `offered` ni `enabled` (le serveur décide, même si une liste traîne).
    pub fn shown(&self) -> &[EnrichSuggestion] {
        if self.offered && self.enabled {
            &self.suggestions
        } else {
            &[]
        }
    }

    /// Ce qu'une playlist GARDÉE hors ligne emporte en plus de ses titres : les suggestions que le serveur dit
    /// à garder (assez d'écoutes complètes). Jamais une autre.
    pub fn kept_offline(&self) -> Vec<&EnrichSuggestion> {
        self.shown()
            .iter()
            .filter(|suggestion| suggestion.keep_offline)
            .collect()
    }
}

fn read_suggestion(value: &Value) -> Option<EnrichSuggestion> {
    let track = value.get("track")?.as_object()?;
    if track.get("key").and_then(Value::as_str).is_none_or(str::is_empty) {
        return None;
    }
    Some(EnrichSuggestion {
        id: value.get("id")?.as_str()?.to_owned(),
        track: TrackRef::new(Track(track.clone())),
        after: value.get("after").and_then(Value::as_str).map(str::to_owned),
        plays: value
            .get("plays")
            .and_then(Value::as_u64)
            .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX)),
        keep_offline: value.get("keepOffline").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// Une ligne de la playlist affichée : l'entrée de rang `n` de la liste donnée, ou la suggestion de rang `n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placed {
    Entry(usize),
    Suggestion(usize),
}

/// La playlist AFFICHÉE (`placeEnrichSuggestions`) : les entrées dans l'ordre où le client les montre (triées ou
/// non — l'ancre est un TITRE, la suggestion le suit), chaque suggestion après la première entrée de sa clé ;
/// `after` nul : en tête ; ancre introuvable : à la fin ; plusieurs sur une ancre : dans l'ordre donné. PUR.
pub fn place(entry_keys: &[&str], anchors: &[Option<&str>]) -> Vec<Placed> {
    let mut first: HashMap<&str, usize> = HashMap::new();
    for (index, key) in entry_keys.iter().enumerate() {
        first.entry(key).or_insert(index);
    }
    let (mut top, mut end) = (Vec::new(), Vec::new());
    let mut after: HashMap<usize, Vec<usize>> = HashMap::new();
    for (index, anchor) in anchors.iter().enumerate() {
        match anchor {
            None => top.push(index),
            Some(key) => match first.get(key) {
                Some(at) => after.entry(*at).or_default().push(index),
                None => end.push(index),
            },
        }
    }
    let mut rows: Vec<Placed> = top.into_iter().map(Placed::Suggestion).collect();
    for index in 0..entry_keys.len() {
        rows.push(Placed::Entry(index));
        rows.extend(
            after
                .remove(&index)
                .unwrap_or_default()
                .into_iter()
                .map(Placed::Suggestion),
        );
    }
    rows.extend(end.into_iter().map(Placed::Suggestion));
    rows
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn chaque_suggestion_suit_la_premiere_entree_de_son_ancre() {
        let keys = ["a", "b", "a", "c"];
        let anchors = [Some("a"), None, Some("zz"), Some("a"), Some("c")];
        use Placed::{Entry as E, Suggestion as S};
        assert_eq!(
            place(&keys, &anchors),
            [S(1), E(0), S(0), S(3), E(1), E(2), E(3), S(4), S(2)]
        );
        assert_eq!(place(&[], &[Some("a")]), [S(0)], "playlist vide : à la fin");
        assert_eq!(place(&["a"], &[]), [E(0)]);
    }

    #[test]
    fn rien_ne_se_montre_sans_offered_et_enabled_et_seul_keep_offline_se_garde() {
        let state = json!({ "playlistId": "p", "offered": true, "enabled": true, "preparing": false,
            "keepAfterPlays": 5, "suggestions": [
                { "id": "s1", "after": "jf:a", "plays": 0, "keepOffline": false,
                  "track": { "key": "ext:x:1", "title": "Un", "artists": [] } },
                { "id": "s2", "after": null, "plays": 6, "keepOffline": true,
                  "track": { "key": "jf:9", "title": "Deux", "artists": [] } },
                { "id": "s3", "after": null, "plays": 1, "keepOffline": false, "track": { "title": "sans clé" } }
            ] });
        let read = EnrichState::read(&state);
        assert_eq!(read.shown().len(), 2, "une suggestion sans clé ne se lit pas");
        assert_eq!(read.keep_after_plays, Some(5));
        let kept: Vec<&str> = read.kept_offline().iter().map(|s| s.id.as_str()).collect();
        assert_eq!(kept, ["s2"]);
        let mut off = read.clone();
        off.offered = false;
        assert!(
            off.shown().is_empty() && off.kept_offline().is_empty(),
            "le serveur décide"
        );
        let mut disabled = read;
        disabled.enabled = false;
        assert!(disabled.shown().is_empty());
        assert!(EnrichState::read(&json!("illisible")).shown().is_empty());
    }
}
