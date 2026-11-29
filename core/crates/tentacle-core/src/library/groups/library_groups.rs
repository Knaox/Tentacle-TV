//! Les rangées d'une BIBLIOTHÈQUE — le catalogue reste sur le serveur : chaque
//! rangée est une requête. Portage à l'identique de
//! `packages/tv-core/src/groups/libraryGroups.ts`.
//!
//! En deux temps, pour que rien ne bouge sous les yeux : les CANDIDATS (un par
//! genre, par décennie, par tranche de lettres ou par palier de note, réduits
//! aux filtres posés), puis leurs NOMBRES de titres, d'où les rangées — jamais
//! une rangée vide, l'ordre connu avant le premier dessin. La note se lit en
//! CUMULÉ (« au moins N ») : chaque palier est une tranche de la liste triée
//! par note décroissante.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{
    FIRST_DECADE, GroupLabel, GroupMode, LETTER_RANGES, RATING_STEPS, SMALL_GENRE, decade_of, letter_label,
};

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GroupQuery {
    /// Un genre (ou plusieurs : « Autres genres », l'un OU l'autre).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub genre_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub years: Option<Vec<i32>>,
    /// Le titre de tri commence à cette lettre ou après (`NameStartsWithOrGreater`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name_from: Option<String>,
    /// … et avant celle-ci (`NameLessThan`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name_before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub min_rating: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct GroupCandidate {
    pub key: String,
    pub label: GroupLabel,
    pub query: GroupQuery,
}

/// Un palier de note : sa tranche de la liste triée par note décroissante.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupSlice {
    pub offset: u32,
    pub limit: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryGroup {
    pub key: String,
    pub label: GroupLabel,
    pub query: GroupQuery,
    /// Ses titres, d'après le comptage.
    pub count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub slice: Option<GroupSlice>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GenreRef {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryGroupContext {
    pub genres: Vec<GenreRef>,
    pub current_year: i32,
    pub genre_ids: Vec<String>,
    pub year_from: Option<i32>,
    pub year_to: Option<i32>,
    pub rating_min: Option<f64>,
}

/// La plus petite note qui compte : une note nulle ou absente n'est dans aucun palier.
const LOWEST_RATING: f64 = 0.1;

/// Les candidats d'un mode. `type` n'est pas un mode de bibliothèque : aucun.
pub fn library_group_candidates(mode: GroupMode, ctx: &LibraryGroupContext) -> Vec<GroupCandidate> {
    match mode {
        GroupMode::Genre => ctx
            .genres
            .iter()
            .filter(|genre| ctx.genre_ids.is_empty() || ctx.genre_ids.contains(&genre.id))
            .map(|genre| GroupCandidate {
                key: format!("genre:{}", genre.id),
                label: GroupLabel::Genre {
                    name: genre.name.clone(),
                },
                query: GroupQuery {
                    genre_ids: Some(vec![genre.id.clone()]),
                    ..GroupQuery::default()
                },
            })
            .collect(),
        GroupMode::Year => year_candidates(ctx),
        GroupMode::Alpha => alpha_candidates(),
        GroupMode::Rating => rating_candidates(ctx),
        GroupMode::Type => Vec::new(),
    }
}

fn years_query(from: i32, to: i32) -> Option<GroupQuery> {
    (from <= to).then(|| GroupQuery {
        years: Some((from..=to).collect()),
        ..GroupQuery::default()
    })
}

fn year_candidates(ctx: &LibraryGroupContext) -> Vec<GroupCandidate> {
    let from = ctx.year_from.unwrap_or(1900);
    let to = ctx.year_to.unwrap_or(ctx.current_year).min(ctx.current_year);
    let mut out = Vec::new();
    let mut decade = decade_of(ctx.current_year);
    while decade >= FIRST_DECADE {
        if let Some(query) = years_query(decade.max(from), (decade + 9).min(to)) {
            out.push(GroupCandidate {
                key: format!("year:{decade}"),
                label: GroupLabel::Decade { decade },
                query,
            });
        }
        decade -= 10;
    }
    if let Some(query) = years_query(from.max(1900), (FIRST_DECADE - 1).min(to)) {
        out.push(GroupCandidate {
            key: "year:before".to_owned(),
            label: GroupLabel::Before { year: FIRST_DECADE },
            query,
        });
    }
    out
}

fn alpha_candidates() -> Vec<GroupCandidate> {
    let mut out: Vec<GroupCandidate> = LETTER_RANGES
        .iter()
        .enumerate()
        .map(|(index, (from, _))| GroupCandidate {
            key: format!("alpha:{index}"),
            label: letter_label(index),
            query: GroupQuery {
                name_from: Some(from.to_ascii_lowercase().to_string()),
                name_before: LETTER_RANGES
                    .get(index + 1)
                    .map(|(next, _)| next.to_ascii_lowercase().to_string()),
                ..GroupQuery::default()
            },
        })
        .collect();
    out.push(GroupCandidate {
        key: format!("alpha:{}", LETTER_RANGES.len()),
        label: letter_label(LETTER_RANGES.len()),
        query: GroupQuery {
            name_before: Some("a".to_owned()),
            ..GroupQuery::default()
        },
    });
    out
}

/// Du plus haut au plus bas ; les paliers sous la note minimale filtrée tombent.
fn rating_candidates(ctx: &LibraryGroupContext) -> Vec<GroupCandidate> {
    let floor = ctx.rating_min.unwrap_or(LOWEST_RATING);
    let mut mins: Vec<f64> = RATING_STEPS.iter().copied().filter(|min| *min > floor).collect();
    mins.push(floor);
    mins.iter()
        .enumerate()
        .map(|(index, min)| {
            let label = match index.checked_sub(1).map(|above| mins[above]) {
                None => GroupLabel::RatingAtLeast { min: *min },
                Some(max) if ctx.rating_min.is_none() && index == mins.len() - 1 => GroupLabel::RatingBelow { max },
                Some(max) => GroupLabel::RatingBetween { min: *min, max },
            };
            GroupCandidate {
                key: format!("rating:{min}"),
                label,
                query: GroupQuery {
                    min_rating: Some(*min),
                    ..GroupQuery::default()
                },
            }
        })
        .collect()
}

/// Les rangées, une fois TOUS les comptes connus (`None` tant qu'il en manque :
/// l'ordre des genres en dépend). `counts[i]` : les titres du candidat `i` —
/// pour la note, le compte CUMULÉ « au moins N ».
pub fn library_groups_from_counts(
    mode: GroupMode,
    candidates: &[GroupCandidate],
    counts: &[Option<u32>],
) -> Option<Vec<LibraryGroup>> {
    let mut counted = Vec::with_capacity(candidates.len());
    for (index, candidate) in candidates.iter().enumerate() {
        let count = counts.get(index).copied().flatten()?;
        counted.push(LibraryGroup {
            key: candidate.key.clone(),
            label: candidate.label.clone(),
            query: candidate.query.clone(),
            count,
            slice: None,
        });
    }
    if mode == GroupMode::Rating {
        let cumulated: Vec<u32> = counted.iter().map(|group| group.count).collect();
        for (index, group) in counted.iter_mut().enumerate() {
            let above = if index == 0 { 0 } else { cumulated[index - 1] };
            let size = group.count.saturating_sub(above);
            group.count = size;
            group.slice = Some(GroupSlice {
                offset: above,
                limit: size,
            });
        }
        counted.retain(|group| group.count > 0);
        return Some(counted);
    }
    counted.retain(|group| group.count > 0);
    if mode != GroupMode::Genre {
        return Some(counted);
    }
    let (mut big, small): (Vec<_>, Vec<_>) = counted
        .into_iter()
        .partition(|group| group.count as usize >= SMALL_GENRE);
    big.sort_by_key(|group| std::cmp::Reverse(group.count));
    match small.len() {
        0 => {}
        // Un seul petit genre n'a pas besoin d'être « autre » : il garde son nom.
        1 => big.extend(small),
        _ => big.push(LibraryGroup {
            key: "genre:other".to_owned(),
            label: GroupLabel::OtherGenres,
            query: GroupQuery {
                genre_ids: Some(
                    small
                        .iter()
                        .flat_map(|group| group.query.genre_ids.clone().unwrap_or_default())
                        .collect(),
                ),
                ..GroupQuery::default()
            },
            count: small.iter().map(|group| group.count).sum(),
            slice: None,
        }),
    }
    Some(big)
}
