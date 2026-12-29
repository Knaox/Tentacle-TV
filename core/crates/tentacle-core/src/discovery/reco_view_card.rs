//! Une CARTE de « Pour vous » (`RecoCard`) et l'adresse de son affiche (`recoPosterUrl`) : Jellyfin
//! pour un titre de la bibliothèque, TMDB sinon ; sa raison historique et sa raison structurée.
use serde_json::Value;

use super::reco_view::{RecoCard, flag};
use crate::library::search::search_labels::SearchText;

pub(super) const TMDB_IMG: &str = "https://image.tmdb.org/t/p";

/// `recoPosterUrl` : Jellyfin en bibliothèque, TMDB `w342` sinon.
pub fn reco_poster_url(item: &Value, jellyfin_image: impl Fn(&str) -> String) -> Option<String> {
    reco_poster_url_sized(item, jellyfin_image, "w342")
}

/// `recoPosterUrl` à une taille TMDB donnée (`w500` : la pile d'« Affiner »).
pub fn reco_poster_url_sized(item: &Value, jellyfin_image: impl Fn(&str) -> String, size: &str) -> Option<String> {
    if let Some(id) = item
        .get("jellyfinItemId")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
    {
        return Some(jellyfin_image(id));
    }
    let path = item
        .get("posterPath")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())?;
    Some(format!("{TMDB_IMG}/{size}{path}"))
}

/// Ce qui se dit d'une recommandation : `(correspondance, raison, raison structurée)`.
type Said = (
    Option<f64>,
    Option<super::reco_reason::ReasonText>,
    Option<super::reco_why::Phrase>,
);

/// Ce que la bannière dit d'un titre de la page, montré hors de sa rangée : la raison de la rangée en est une.
pub fn hero_facts(item: &Value, row: &Value) -> Said {
    let seed = row.get("seedTitle").and_then(Value::as_str);
    (
        super::reco_spotlight::match_of(item),
        super::reco_reason::reco_reason_text(item.get("reasons"), seed),
        super::reco_why::item_why_phrase(item, None),
    )
}

fn line(item: &Value) -> Option<SearchText> {
    item.get("jellyfinItemId").and_then(Value::as_str)?;
    if let Some(percent) = super::reco_spotlight::match_of(item) {
        return Some(SearchText::key(
            "reco:spotlightMatch",
            &[("match", format!("{percent:.0}"))],
        ));
    }
    if flag(item, "exploration") {
        return Some(SearchText::key("reco:explorationBadge", &[]));
    }
    let year = item.get("year").and_then(Value::as_f64).filter(|year| *year > 0.0)?;
    Some(SearchText::text(format!("{year:.0}")))
}

pub(super) fn card(
    item: &Value,
    (seed, row_why): (Option<&str>, Option<&Value>),
    image: &impl Fn(&str) -> String,
) -> Option<RecoCard> {
    Some(RecoCard {
        key: item.get("key")?.as_str()?.to_owned(),
        title: item.get("title").and_then(Value::as_str).unwrap_or("").to_owned(),
        year: item.get("year").and_then(Value::as_f64),
        jellyfin_item_id: item.get("jellyfinItemId").and_then(Value::as_str).map(str::to_owned),
        poster_url: reco_poster_url(item, image),
        vote_average: item.get("voteAverage").and_then(Value::as_f64),
        exploration: flag(item, "exploration"),
        reason: super::reco_reason::reco_reason_text(item.get("reasons"), seed),
        why: super::reco_why::item_why_phrase(item, row_why),
        match_percent: super::reco_spotlight::match_of(item),
        line: line(item),
    })
}
