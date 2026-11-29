//! Le rangement des parutions d'un artiste (`groupReleases`, `@tentacle-tv/shared/octave` ›
//! `pages/artistModel.ts`) : par type — albums, singles et EP, compilations, live, le reste —,
//! chacun de la plus récente à la plus ancienne (date de sortie, sinon l'année).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Une parution telle que la page la connaît : son type et sa date.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseFacts")]
pub struct ReleaseFacts {
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub year: Option<f64>,
}

/// Un groupe : sa clé (`albums`, `singles`, `compilations`, `live`, `other`) et les rangs des
/// parutions (dans la liste reçue), dans l'ordre d'affichage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseGroup")]
pub struct ReleaseGroup {
    pub group: String,
    pub indices: Vec<usize>,
}

const ORDER: [&str; 5] = ["albums", "singles", "compilations", "live", "other"];

fn group_of(kind: Option<&str>) -> &'static str {
    match kind {
        Some("album") | None => "albums",
        Some("single" | "ep") => "singles",
        Some("compilation") => "compilations",
        Some("live") => "live",
        Some(_) => "other",
    }
}

pub fn group_releases(releases: &[ReleaseFacts]) -> Vec<ReleaseGroup> {
    let date = |facts: &ReleaseFacts| {
        facts
            .release_date
            .clone()
            .unwrap_or_else(|| facts.year.map(|year| format!("{}", year as i64)).unwrap_or_default())
    };
    ORDER
        .iter()
        .filter_map(|group| {
            let mut indices: Vec<usize> = releases
                .iter()
                .enumerate()
                .filter(|(_, facts)| group_of(facts.kind.as_deref()) == *group)
                .map(|(index, _)| index)
                .collect();
            if indices.is_empty() {
                return None;
            }
            // Tri STABLE, du plus récent au plus ancien (`localeCompare` sur des dates ISO).
            indices.sort_by(|a, b| date(&releases[*b]).cmp(&date(&releases[*a])));
            Some(ReleaseGroup {
                group: (*group).to_owned(),
                indices,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(kind: &str, date: &str) -> ReleaseFacts {
        ReleaseFacts {
            kind: Some(kind.to_owned()),
            release_date: Some(date.to_owned()),
            year: None,
        }
    }

    #[test]
    fn les_parutions_se_rangent_par_type_puis_de_la_plus_recente() {
        let releases = [
            facts("single", "2020-01-01"),
            facts("album", "2001-05-01"),
            facts("ep", "2022-03-01"),
            facts("album", "2019-09-09"),
            facts("soundtrack", "2010-01-01"),
        ];
        assert_eq!(
            group_releases(&releases),
            vec![
                ReleaseGroup {
                    group: "albums".into(),
                    indices: vec![3, 1]
                },
                ReleaseGroup {
                    group: "singles".into(),
                    indices: vec![2, 0]
                },
                ReleaseGroup {
                    group: "other".into(),
                    indices: vec![4]
                },
            ]
        );
    }
}
