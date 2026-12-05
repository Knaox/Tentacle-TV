//! ENRICHIR une playlist (M-18, vague 4M ; contrat de l'axe 7 § 2) — PUR : l'état vient du serveur
//! (`MusicEnrichState`, par playlist et par compte), le client le montre TEL QUEL. Ici : la place de chaque
//! suggestion dans la liste affichée (`placeEnrichSuggestions` du contrat, mêmes cas), ce qui se montre (rien sans
//! `offered`), et ce qu'une playlist gardée hors ligne emporte (seulement `keepOffline` : le serveur l'a dit après
//! « Après combien d'écoutes complètes ? » de l'extension — un seul compteur, le sien).

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::octave::track::{Track, TrackRef};

/// Le champ qu'un client pose sur le titre d'une suggestion d'Enrichir (l'identifiant de la suggestion) : lancée
/// depuis la playlist enrichie, elle entre dans la file MARQUÉE « suggéré » (`QueueItem::suggested`), comme une
/// suggestion de la lecture continue — jamais une graine ; gardée hors ligne seulement par `keepOffline`.
pub const SUGGESTION_FIELD: &str = "enrichSuggestionId";

/// La capacité du serveur qui sert Enrichir.
pub const CAPABILITY: &str = "music.enrich";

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

/// Le contenu d'une playlist GARDÉE hors ligne, suggestions comprises (M-18 : « sauf si l'utilisateur l'écoute
/// plus de tant de fois ») : ses titres, et à leur place stable les suggestions que le serveur dit à garder
/// (`kept_offline`), sans doublon de clé. Une suggestion qui quitte l'état (bascule coupée, ajoutée à la playlist,
/// « Ne plus proposer ») n'y est plus : la tenue à jour retire alors sa copie, comme un titre retiré. PUR.
pub fn kept_with_suggestions(tracks: Vec<TrackRef>, state: &EnrichState) -> Vec<TrackRef> {
    let mut seen: HashSet<&str> = tracks.iter().map(|track| track.key()).collect();
    let kept: Vec<&EnrichSuggestion> = state
        .kept_offline()
        .into_iter()
        .filter(|suggestion| seen.insert(suggestion.track.key()))
        .collect();
    if kept.is_empty() {
        return tracks;
    }
    let keys: Vec<&str> = tracks.iter().map(|track| track.key()).collect();
    let anchors: Vec<Option<&str>> = kept.iter().map(|suggestion| suggestion.after.as_deref()).collect();
    place(&keys, &anchors)
        .into_iter()
        .filter_map(|placed| match placed {
            Placed::Entry(at) => tracks.get(at).cloned(),
            Placed::Suggestion(at) => kept.get(at).map(|suggestion| suggestion.track.clone()),
        })
        .collect()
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

    fn keys(tracks: &[TrackRef]) -> Vec<&str> {
        tracks.iter().map(|track| track.key()).collect()
    }

    #[test]
    fn une_playlist_gardee_emporte_ses_suggestions_a_garder_a_leur_place_et_les_rend_quand_elles_partent() {
        use crate::octave::track::fixtures::library;
        let suggestion = |id: &str, key: &str, after: Option<&str>, keep: bool| {
            json!({ "id": id, "after": after, "plays": if keep { 6 } else { 1 }, "keepOffline": keep,
                "track": { "key": key, "title": id, "artists": [] } })
        };
        let state = |enabled: bool, list: Vec<Value>| {
            EnrichState::read(&json!({ "offered": true, "enabled": enabled, "suggestions": list }))
        };
        let tracks = vec![library("a"), library("b")];
        let all = vec![
            suggestion("s1", "jf:k1", Some("jf:a"), true),
            suggestion("s2", "jf:n2", None, false),
            suggestion("s3", "ext:demo:k3", Some("jf:zz"), true),
            suggestion("s4", "jf:b", None, true),
        ];
        let kept = kept_with_suggestions(tracks.clone(), &state(true, all.clone()));
        // s1 après « a », s3 (ancre introuvable) à la fin ; s2 (pas assez écoutée) et s4 (déjà là) non.
        assert_eq!(keys(&kept), ["jf:a", "jf:k1", "jf:b", "ext:demo:k3"]);
        // La suggestion partie de l'état (ajoutée, bloquée) : la playlist relue ne l'a plus, sa copie partira.
        let left = kept_with_suggestions(tracks.clone(), &state(true, all[1..].to_vec()));
        assert_eq!(keys(&left), ["jf:a", "jf:b", "ext:demo:k3"]);
        // Bascule coupée : rien de plus que les titres.
        assert_eq!(
            keys(&kept_with_suggestions(tracks.clone(), &state(false, all))),
            ["jf:a", "jf:b"]
        );
        assert_eq!(
            keys(&kept_with_suggestions(tracks, &EnrichState::default())),
            ["jf:a", "jf:b"]
        );
    }
}
