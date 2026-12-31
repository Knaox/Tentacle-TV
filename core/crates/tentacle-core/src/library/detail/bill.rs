//! LE GÉNÉRIQUE EN TOUTES LETTRES, comme au bas d'une affiche : « un film de … avec … musique … ». Qui signe, qui joue, et
//! combien de noms ; la distribution entière (`cast_credits`) se déplie dessous. PUR.
//!
//! Deux affiches, deux mesures : celle d'une grande fenêtre nomme huit acteurs, et la maison d'une série ; celle qu'on tient en
//! main en nomme cinq, et dit qui a écrit un film que quelqu'un d'autre réalise.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::cast_credits::{CastCredit, CastCredits};
use crate::library::search::nfd::nfd;

/// Ce que dit une mention, avant ses noms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BillMention {
    /// « un film de ».
    Film,
    /// « une série de ».
    Series,
    /// « un épisode de ».
    Episode,
    /// « avec ».
    Cast,
    /// « musique ».
    Music,
    /// « scénario ».
    Writing,
    /// « production » : le studio d'une série.
    Producer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BillName {
    /// La personne ; `null` : un studio.
    pub id: Option<String>,
    pub name: String,
    /// Le métier par lequel on atteint sa page.
    pub link_role: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BillLine {
    pub mention: BillMention,
    /// Le premier nom commence par une voyelle : « un film d'Agnès Varda ».
    pub elided: bool,
    pub names: Vec<BillName>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BillShape {
    /// Une grande fenêtre.
    Wide,
    /// Un téléphone, une tablette.
    Handheld,
}

/// Un nom qui commence par une voyelle, accents compris. Le H reste entier : muet ou non, un nom ne le dit pas.
fn elides(name: &str) -> bool {
    let first = nfd(name).chars().next();
    first.is_some_and(|letter| matches!(letter.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y'))
}

fn role<'a>(cast: &'a CastCredits, wanted: &[&str], most: usize) -> Vec<&'a CastCredit> {
    let does = |credit: &&CastCredit| credit.crew_roles.iter().any(|role| wanted.contains(&role.as_str()));
    cast.crew.iter().filter(does).take(most).collect()
}

fn line(mention: BillMention, people: &[&CastCredit]) -> BillLine {
    BillLine {
        mention,
        elided: people.first().is_some_and(|first| elides(&first.name)),
        names: (people.iter())
            .map(|credit| BillName {
                id: Some(credit.id.clone()),
                name: credit.name.clone(),
                link_role: credit.link_role.clone(),
            })
            .collect(),
    }
}

/// Ce que l'affiche mentionne, dans son ordre ; une mention sans nom n'y est pas.
pub fn bill(kind: &str, cast: &CastCredits, studios: &[String], shape: BillShape) -> Vec<BillLine> {
    let signed = match kind {
        "Series" => BillMention::Series,
        "Episode" => BillMention::Episode,
        _ => BillMention::Film,
    };
    let actors = |most: usize| -> Vec<&CastCredit> { cast.actors.iter().take(most).collect() };
    let music = role(cast, &["Composer"], 2);
    let mut lines = match shape {
        BillShape::Wide => {
            let creators = role(cast, &["Creator"], 3);
            let by = if kind == "Series" && !creators.is_empty() {
                creators
            } else {
                role(cast, &["Director"], 3)
            };
            // Personne ne le signe : ceux qui l'écrivent.
            let writers = if by.is_empty() {
                role(cast, &["Writer"], 3)
            } else {
                Vec::new()
            };
            vec![
                line(signed, &by),
                line(BillMention::Writing, &writers),
                line(BillMention::Cast, &actors(8)),
                line(BillMention::Music, &music),
            ]
        }
        BillShape::Handheld => {
            let directors = role(cast, &["Director"], 2);
            let mut writers = role(cast, &["Writer", "Creator"], 2);
            writers.retain(|writer| !directors.iter().any(|director| std::ptr::eq(*director, *writer)));
            // Une série a rarement un réalisateur : ceux qui l'écrivent la signent.
            let (by, writing) = if directors.is_empty() {
                (writers, Vec::new())
            } else {
                (directors, writers)
            };
            vec![
                line(signed, &by),
                line(BillMention::Cast, &actors(5)),
                line(BillMention::Music, &music),
                line(BillMention::Writing, &writing),
            ]
        }
    };
    lines.retain(|line| !line.names.is_empty());
    // Une série dit qui la produit : son studio.
    if let Some(studio) = studios.first().filter(|_| shape == BillShape::Wide && kind == "Series") {
        lines.push(BillLine {
            mention: BillMention::Producer,
            elided: false,
            names: vec![BillName {
                id: None,
                name: studio.clone(),
                link_role: String::new(),
            }],
        });
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(name: &str, roles: &[&str]) -> CastCredit {
        CastCredit {
            id: name.to_owned(),
            name: name.to_owned(),
            initials: String::new(),
            image_url: None,
            link_role: roles.first().copied().unwrap_or("Actor").to_owned(),
            crew_roles: roles.iter().map(|role| (*role).to_owned()).collect(),
            character: None,
        }
    }

    fn cast(crew: Vec<CastCredit>, actors: usize) -> CastCredits {
        CastCredits {
            crew,
            actors: (0..actors).map(|n| person(&format!("A{n}"), &[])).collect(),
        }
    }

    fn said(lines: &[BillLine]) -> Vec<(BillMention, usize)> {
        lines.iter().map(|line| (line.mention, line.names.len())).collect()
    }

    #[test]
    fn each_shape_names_its_own_and_who_writes_a_film_someone_else_directs() {
        let film = cast(
            vec![
                person("Agnès", &["Director", "Writer"]),
                person("M", &["Composer"]),
                person("W", &["Writer"]),
            ],
            12,
        );
        let wide = bill("Movie", &film, &[], BillShape::Wide);
        assert_eq!(
            said(&wide),
            [(BillMention::Film, 1), (BillMention::Cast, 8), (BillMention::Music, 1)]
        );
        let held = bill("Movie", &film, &[], BillShape::Handheld);
        assert_eq!(
            said(&held),
            [
                (BillMention::Film, 1),
                (BillMention::Cast, 5),
                (BillMention::Music, 1),
                (BillMention::Writing, 1)
            ]
        );
        assert!(held[0].elided, "un film d'Agnès");
        assert!(!held[2].elided);
        assert!(elides("Élise") && elides("Yves") && !elides("Hélène") && !elides(""));
    }

    #[test]
    fn a_series_is_signed_by_who_writes_it_and_a_large_window_names_its_studio() {
        let series = cast(vec![person("D", &["Director"]), person("C", &["Creator"])], 0);
        let studios = ["Blender Foundation".to_owned()];
        let wide = bill("Series", &series, &studios, BillShape::Wide);
        assert_eq!(wide[0].names[0].name, "C");
        assert_eq!((wide[1].mention, &wide[1].names[0].id), (BillMention::Producer, &None));
        let alone = cast(vec![person("W", &["Writer"])], 0);
        assert_eq!(
            said(&bill("Series", &alone, &studios, BillShape::Handheld)),
            [(BillMention::Series, 1)]
        );
        assert_eq!(
            said(&bill("Movie", &alone, &[], BillShape::Wide)),
            [(BillMention::Writing, 1)]
        );
        assert!(bill("Movie", &CastCredits::default(), &[], BillShape::Wide).is_empty());
    }
}
