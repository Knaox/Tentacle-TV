//! Les AFFICHES de « Ce que vous aimez » et « À voir » (`TasteSection.tsx` › `lovedCard`,
//! `PotentialTile.tsx`) : l'affiche de la bibliothèque quand le titre y est (`jellyfinId`), sinon
//! celle de TMDB (`posterPath`) ; rien sinon. Hauteurs de la référence : 360 (qualité 85) pour le
//! goût, 150 (qualité 80) pour « À voir » ; TMDB `w342` et `w154`.

use serde_json::Value;

const TMDB: &str = "https://image.tmdb.org/t/p/";

/// Une famille d'affiches : la hauteur et la qualité demandées à Jellyfin, la taille TMDB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PosterKind {
    pub height: u32,
    pub quality: u32,
    pub tmdb: &'static str,
}

pub const LOVED: PosterKind = PosterKind {
    height: 360,
    quality: 85,
    tmdb: "w342",
};

pub const POTENTIAL: PosterKind = PosterKind {
    height: 150,
    quality: 80,
    tmdb: "w154",
};

/// L'adresse de l'affiche de chaque titre de `list`, dans son ordre ; `jellyfin` forme l'adresse
/// d'une image de la bibliothèque (identifiant, hauteur, qualité).
pub fn posters_of(list: &Value, kind: PosterKind, jellyfin: impl Fn(&str, u32, u32) -> String) -> Vec<Option<String>> {
    let text = |value: &Value| value.as_str().filter(|text| !text.is_empty()).map(str::to_owned);
    list.as_array()
        .into_iter()
        .flatten()
        .map(|title| match (text(&title["jellyfinId"]), text(&title["posterPath"])) {
            (Some(id), _) => Some(jellyfin(&id, kind.height, kind.quality)),
            (None, Some(path)) => Some(format!("{TMDB}{}{path}", kind.tmdb)),
            (None, None) => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn la_bibliotheque_d_abord_puis_tmdb_puis_rien() {
        let list = json!([
            { "jellyfinId": "abc", "posterPath": "/p.jpg" },
            { "jellyfinId": null, "posterPath": "/q.jpg" },
            { "jellyfinId": "", "posterPath": null },
        ]);
        let made = posters_of(&list, LOVED, |id, height, quality| {
            format!("J/{id}?h={height}&q={quality}")
        });
        assert_eq!(
            made,
            vec![
                Some("J/abc?h=360&q=85".to_owned()),
                Some("https://image.tmdb.org/t/p/w342/q.jpg".to_owned()),
                None,
            ]
        );
        let none = posters_of(&json!(null), POTENTIAL, |_, _, _| String::new());
        assert!(none.is_empty());
        let small = posters_of(&json!([{ "posterPath": "/r.jpg" }]), POTENTIAL, |_, _, _| String::new());
        assert_eq!(small, vec![Some("https://image.tmdb.org/t/p/w154/r.jpg".to_owned())]);
    }
}
