//! L'ORDRE d'une liste de titres — `music/musicListOrder.ts` (fichier du
//! CONTRAT, que le serveur recopie) : le tri choisi, l'ordre personnalisé.
//!
//! ⚠️ Le TRI par texte (`sortListItems` : titre, artiste, album) et l'identité
//! repliée d'un titre (`listAlias`) ne sont PAS portés : ils reposent sur
//! `Intl.Collator` et sur la normalisation Unicode, qui demandent une
//! dépendance (voir le rapport de l'axe). Tout le reste est ici.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::js;

pub const MUSIC_LIST_SORT_KEYS: [&str; 9] = [
    "custom",
    "added",
    "title",
    "artist",
    "album",
    "duration",
    "year",
    "plays",
    "lastPlayed",
];

/// Une liste bornée : au-delà, l'ordre personnalisé est refusé.
pub const MUSIC_LIST_CUSTOM_MAX: usize = 10_000;

/// Une place de l'ordre personnalisé : la clé du titre, et son identité s'il est en attente.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct MusicCustomEntry {
    pub k: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub r: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct MusicListPrefs {
    /// Une des `MUSIC_LIST_SORT_KEYS`.
    pub sort: String,
    /// « asc » ou « desc ».
    pub direction: String,
    /// `null` : jamais réordonnée (l'ordre naturel fait foi).
    pub custom: Option<Vec<MusicCustomEntry>>,
}

fn is_hex_or_dash(c: char) -> bool {
    c.is_ascii_hexdigit() || c == '-'
}

/// « liked », ou `playlist:<id>` normalisé (sans tirets, en minuscules).
pub fn parse_list_key(raw: &Value) -> Option<String> {
    let text = raw.as_str()?;
    if text == "liked" {
        return Some(text.to_owned());
    }
    let id = text.strip_prefix("playlist:")?;
    ((32..=36).contains(&id.len()) && id.chars().all(is_hex_or_dash))
        .then(|| format!("playlist:{}", id.replace('-', "").to_ascii_lowercase()))
}

/// Le sens qu'un tri prend quand on le choisit.
pub fn default_direction(sort: &str) -> &'static str {
    if matches!(sort, "added" | "plays" | "lastPlayed" | "year") {
        "desc"
    } else {
        "asc"
    }
}

/// Une playlist s'ouvre dans SON ordre ; les likés, le dernier like en tête.
pub fn default_list_prefs(key: &str) -> MusicListPrefs {
    let (sort, direction) = if key == "liked" {
        ("added", "desc")
    } else {
        ("custom", "asc")
    };
    MusicListPrefs {
        sort: sort.to_owned(),
        direction: direction.to_owned(),
        custom: None,
    }
}

/// La préférence reçue ; `None` si elle est mal formée.
pub fn parse_list_prefs(value: &Value) -> Option<MusicListPrefs> {
    let fields = value.as_object()?;
    let sort = js::text(fields.get("sort")).filter(|sort| MUSIC_LIST_SORT_KEYS.contains(sort))?;
    let direction = js::text(fields.get("direction")).filter(|direction| matches!(*direction, "asc" | "desc"))?;
    let prefs = |custom| MusicListPrefs {
        sort: sort.to_owned(),
        direction: direction.to_owned(),
        custom,
    };
    let Some(raw_custom) = js::present(fields.get("custom")) else {
        return Some(prefs(None));
    };
    let entries = raw_custom
        .as_array()
        .filter(|entries| entries.len() <= MUSIC_LIST_CUSTOM_MAX)?;
    let mut custom = Vec::with_capacity(entries.len());
    for entry in entries {
        // Une entrée est lue comme un objet : un texte, un nombre n'ont pas de `k`.
        let k = js::text(entry.get("k")).filter(|k| !k.is_empty() && js::utf16_len(k) <= 300)?;
        let r = match entry.get("r") {
            None => None,
            Some(Value::String(r)) if js::utf16_len(r) <= 64 => Some(r.clone()),
            Some(_) => return None,
        };
        custom.push(MusicCustomEntry { k: k.to_owned(), r });
    }
    Some(prefs(Some(custom)))
}

/// Ce qu'un titre offre à l'ordre personnalisé : sa clé, et l'identité qui
/// survit à son entrée dans la bibliothèque.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListOrderSubject {
    pub key: String,
    #[serde(default)]
    pub recording: Option<String>,
}

/// Où se pose un titre que l'ordre personnalisé ne connaît pas encore : juste
/// après son prédécesseur naturel, ou aux BORDS (`End`, une playlist partagée) :
/// en tête sans prédécesseur connu (ajouté « en haut », 12/12), au bout sinon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum MusicListNewcomers {
    #[default]
    After,
    End,
}

/// L'ordre personnalisé appliqué à l'ordre naturel : les RANGS naturels, dans
/// l'ordre à montrer. Un titre connu prend son rang ; un inconnu se pose juste
/// après son prédécesseur naturel (en tête sans prédécesseur) — ou, `End`, en
/// tête sans prédécesseur et à la fin sinon.
/// Un titre devenu « bibliothèque » retrouve la place de son attente.
pub fn apply_custom_order(
    subjects: &[ListOrderSubject],
    custom: Option<&[MusicCustomEntry]>,
    newcomers: MusicListNewcomers,
) -> Vec<usize> {
    let Some(custom) = custom.filter(|custom| !custom.is_empty()) else {
        return (0..subjects.len()).collect();
    };
    let mut by_key: HashMap<&str, usize> = HashMap::new();
    let mut by_recording: HashMap<&str, usize> = HashMap::new();
    for (rank, entry) in custom.iter().enumerate() {
        by_key.entry(entry.k.as_str()).or_insert(rank);
        if let Some(recording) = entry.r.as_deref().filter(|r| !r.is_empty()) {
            by_recording.entry(recording).or_insert(rank);
        }
    }
    let present: HashSet<&str> = subjects.iter().map(|subject| subject.key.as_str()).collect();
    let mut taken: HashSet<usize> = HashSet::new();
    let ranks: Vec<Option<usize>> = subjects
        .iter()
        .map(|subject| {
            if let Some(own) = by_key.get(subject.key.as_str()).copied()
                && taken.insert(own)
            {
                return Some(own);
            }
            // L'attente qu'il remplace n'est plus là : il hérite de sa place.
            let alias = subject
                .recording
                .as_deref()
                .filter(|r| !r.is_empty())
                .and_then(|r| by_recording.get(r).copied())?;
            (!taken.contains(&alias) && !present.contains(custom[alias].k.as_str())).then(|| {
                taken.insert(alias);
                alias
            })
        })
        .collect();
    let mut anchor: i64 = -1;
    let mut sub = 0usize;
    let mut decorated: Vec<(usize, i64, usize)> = ranks
        .iter()
        .enumerate()
        .map(|(index, rank)| match rank {
            Some(rank) => {
                anchor = *rank as i64;
                sub = 0;
                (index, anchor, 0)
            }
            None => {
                sub += 1;
                // Aux bords : sans prédécesseur connu, en tête (dans l'ordre naturel) ; sinon au bout.
                match newcomers {
                    MusicListNewcomers::End if anchor != -1 => (index, custom.len() as i64, index + 1),
                    _ => (index, anchor, sub),
                }
            }
        })
        .collect();
    decorated.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.cmp(&b.2)));
    decorated.into_iter().map(|(index, _, _)| index).collect()
}

/// L'ordre affiché, à garder comme ordre personnalisé. `pending[i]` : le
/// titre n° i est en attente (son entrée porte alors son identité).
pub fn custom_entries_of(subjects: &[ListOrderSubject], pending: &[bool]) -> Vec<MusicCustomEntry> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut out = Vec::new();
    for (index, subject) in subjects.iter().enumerate() {
        if !seen.insert(subject.key.as_str()) {
            continue;
        }
        let recording = subject.recording.as_deref().filter(|r| !r.is_empty());
        let r = if pending.get(index).copied().unwrap_or(false) {
            recording.map(str::to_owned)
        } else {
            None
        };
        out.push(MusicCustomEntry {
            k: subject.key.clone(),
            r,
        });
    }
    out
}
