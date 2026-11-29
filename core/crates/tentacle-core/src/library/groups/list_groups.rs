//! Les rangées d'une LISTE (Ma liste, Mes favoris) — toute la liste est en
//! mémoire : chaque titre va dans UN groupe, rien en double. Portage à
//! l'identique de `packages/tv-core/src/groups/listGroups.ts`.
//!
//! Dans un groupe, l'ordre reçu (le tri choisi) est gardé. Un groupe vide n'a
//! pas de rangée.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{
    FIRST_DECADE, GroupLabel, GroupMode, LETTER_RANGES, ListType, RATING_STEPS, SMALL_GENRE, decade_of, letter_label,
    letter_range_of, rating_label, rating_step_of,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum GroupableKind {
    Movie,
    Series,
    Other,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupableItem {
    pub id: String,
    pub title: String,
    pub kind: GroupableKind,
    /// Un genre d'animation : une série animée va dans « Animés ».
    pub animated: bool,
    pub genres: Vec<String>,
    pub year: Option<i32>,
    pub rating: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ItemGroup {
    /// Stable d'un rendu à l'autre (la clé de la rangée et de ses cartes).
    pub key: String,
    pub label: GroupLabel,
    pub ids: Vec<String>,
}

struct Bucket {
    key: String,
    label: GroupLabel,
    rank: i64,
    ids: Vec<String>,
}

impl Bucket {
    fn into_group(self) -> ItemGroup {
        ItemGroup {
            key: self.key,
            label: self.label,
            ids: self.ids,
        }
    }
}

const OTHER_GENRES: &str = "genre:other";

fn bucket_of(item: &GroupableItem, mode: GroupMode) -> (String, GroupLabel, i64) {
    match mode {
        GroupMode::Type => {
            let (r#type, name, rank) = match (item.kind, item.animated) {
                (GroupableKind::Series, true) => (ListType::Anime, "anime", 2),
                (GroupableKind::Series, false) => (ListType::Series, "series", 1),
                _ => (ListType::Movies, "movies", 0),
            };
            (format!("type:{name}"), GroupLabel::Type { r#type }, rank)
        }
        GroupMode::Genre => match item.genres.first().filter(|name| !name.is_empty()) {
            Some(name) => (format!("genre:{name}"), GroupLabel::Genre { name: name.clone() }, 0),
            None => (OTHER_GENRES.to_owned(), GroupLabel::OtherGenres, 0),
        },
        GroupMode::Alpha => {
            let at = letter_range_of(&item.title);
            (format!("alpha:{at}"), letter_label(at), at as i64)
        }
        GroupMode::Year => match item.year.filter(|year| *year >= FIRST_DECADE) {
            None => (
                "year:before".to_owned(),
                GroupLabel::Before { year: FIRST_DECADE },
                i64::MAX,
            ),
            Some(year) => {
                let decade = decade_of(year);
                (
                    format!("year:{decade}"),
                    GroupLabel::Decade { decade },
                    -i64::from(decade),
                )
            }
        },
        GroupMode::Rating => {
            let step = rating_step_of(item.rating);
            match step {
                None => (
                    "rating:none".to_owned(),
                    rating_label(step),
                    RATING_STEPS.len() as i64 + 1,
                ),
                Some(at) => (format!("rating:{at}"), rating_label(step), at as i64),
            }
        }
    }
}

pub fn group_items(items: &[GroupableItem], mode: GroupMode) -> Vec<ItemGroup> {
    // Les groupes dans l'ordre de leur première apparition (une `Map`).
    let mut buckets: Vec<Bucket> = Vec::new();
    for item in items {
        let (key, label, rank) = bucket_of(item, mode);
        match buckets.iter_mut().find(|bucket| bucket.key == key) {
            Some(bucket) => bucket.ids.push(item.id.clone()),
            None => buckets.push(Bucket {
                key,
                label,
                rank,
                ids: vec![item.id.clone()],
            }),
        }
    }
    if mode != GroupMode::Genre {
        buckets.sort_by_key(|bucket| bucket.rank);
        return buckets.into_iter().map(Bucket::into_group).collect();
    }
    // Par genre : les plus gros d'abord ; les petits réunis, en dernier.
    let other_at = buckets.iter().position(|bucket| bucket.key == OTHER_GENRES);
    let other = other_at.map(|at| buckets.remove(at));
    let (mut big, mut small): (Vec<_>, Vec<_>) =
        buckets.into_iter().partition(|bucket| bucket.ids.len() >= SMALL_GENRE);
    big.sort_by_key(|bucket| std::cmp::Reverse(bucket.ids.len()));
    // Un seul petit genre, sans titre « sans genre » : il garde son nom.
    if small.len() == 1 && other.is_none() {
        big.append(&mut small);
    }
    let rest: Vec<String> = other.into_iter().chain(small).flat_map(|bucket| bucket.ids).collect();
    let mut groups: Vec<ItemGroup> = big.into_iter().map(Bucket::into_group).collect();
    if !rest.is_empty() {
        // Les petits genres réunis gardent le tri choisi : l'ordre de la liste.
        let ids = items
            .iter()
            .filter(|item| rest.contains(&item.id))
            .map(|item| item.id.clone())
            .collect();
        groups.push(ItemGroup {
            key: OTHER_GENRES.to_owned(),
            label: GroupLabel::OtherGenres,
            ids,
        });
    }
    groups
}

/// Le nombre de tranches de lettres, « 0 – 9 » compris (pour l'ordre fixe).
pub const LETTER_GROUP_COUNT: usize = LETTER_RANGES.len() + 1;
