//! SOUS QUEL NOM un titre se note, et la page qu'on en partage : sa clé TMDB, celle de sa SÉRIE pour un épisode.

use serde_json::Value;

use super::personal::{PersonalIdentity, RatingMediaType};

fn number(item: &Value, field: &str) -> Option<f64> {
    item.get(field).and_then(Value::as_f64)
}

/// La clé TMDB d'un titre, telle qu'une note l'attend.
fn tmdb_of(item: &Value) -> Option<f64> {
    let raw = item.pointer("/ProviderIds/Tmdb")?.as_str()?;
    raw.trim()
        .parse::<f64>()
        .ok()
        .filter(|id| *id > 0.0 && id.fract() == 0.0)
}

/// L'identité de note d'un titre (`ratingIdentityForItem`, `episodeRatingIdentityFor`).
pub fn rating_identity(item: &Value, series: Option<&Value>) -> Option<PersonalIdentity> {
    let whole = |media_type, tmdb_id| PersonalIdentity {
        media_type,
        tmdb_id,
        season_number: None,
        episode_number: None,
    };
    match item.get("Type").and_then(Value::as_str)? {
        "Movie" => Some(whole(RatingMediaType::Movie, tmdb_of(item)?)),
        "Series" => Some(whole(RatingMediaType::Series, tmdb_of(item)?)),
        "Episode" => Some(PersonalIdentity {
            media_type: RatingMediaType::Episode,
            tmdb_id: tmdb_of(series?)?,
            season_number: Some(number(item, "ParentIndexNumber")?),
            episode_number: Some(number(item, "IndexNumber")?),
        }),
        _ => None,
    }
}

/// La page de TMDB d'un titre : elle s'ouvre partout, et ne dit rien du serveur de l'utilisateur.
pub fn share_url(item: &Value, series: Option<&Value>) -> Option<String> {
    let page = |kind: &str, id: f64| format!("https://www.themoviedb.org/{kind}/{id}");
    match item.get("Type").and_then(Value::as_str)? {
        "Movie" => Some(page("movie", tmdb_of(item)?)),
        "Series" => Some(page("tv", tmdb_of(item)?)),
        "Episode" => {
            let show = page("tv", tmdb_of(series?)?);
            Some(match (number(item, "ParentIndexNumber"), number(item, "IndexNumber")) {
                (Some(season), Some(episode)) => format!("{show}/season/{season}/episode/{episode}"),
                _ => show,
            })
        }
        _ => None,
    }
}
