//! La PARITÉ des règles de liste et de rang des bandes-annonces avec le
//! TypeScript d'origine (`trailerList.ts`, `trailerCatalogRank.ts`) : les cas
//! communs de `core/parity/discovery/trailerList*` et `trailerRank*`.

use serde::Deserialize;
use serde_json::{Value, json};

use super::trailer_catalog::{TrailerEntry, TrailerScope};
use super::trailer_list::{
    LangFit, TrailerKind, has_subtitle_mark, parse_youtube_id, trailer_kind, trailer_lang_fit, trailer_ordinal,
};
use super::trailer_rank::{
    CatalogTarget, MAX_ENTRIES, catalog_scopes, played_trailer_version, rank_catalog_entries, trailer_version_of,
};
use crate::parity::{assert_same_json, load};

#[derive(Deserialize)]
struct Named {
    name: Option<String>,
    r#type: Option<String>,
    #[serde(default)]
    titles: Vec<String>,
    tagged: Option<String>,
    lang: Option<String>,
    url: Option<String>,
}

fn cases(file: &str, at_least: usize) -> Vec<crate::parity::Case<Named, Value>> {
    let cases = load::<Named, Value>(&format!("discovery/{file}.cases.json"));
    assert!(cases.len() >= at_least, "{file} : {} cas", cases.len());
    cases
}

#[test]
fn a_youtube_address_gives_the_same_video() {
    for case in cases("trailerListYouTubeId", 25) {
        let id = parse_youtube_id(case.input.url.as_deref());
        assert_same_json(&id, &case.expected, &case.name);
    }
}

#[test]
fn a_label_says_the_same_kind() {
    for case in cases("trailerListKind", 100) {
        let input = &case.input;
        let kind = match trailer_kind(input.name.as_deref(), input.r#type.as_deref(), &input.titles) {
            TrailerKind::Trailer => "trailer",
            TrailerKind::Teaser => "teaser",
            TrailerKind::Other => "other",
        };
        assert_same_json(kind, &case.expected, &case.name);
    }
}

#[test]
fn a_label_fits_a_language_the_same_way() {
    for case in cases("trailerListLangFit", 100) {
        let input = &case.input;
        let fit = match trailer_lang_fit(input.name.as_deref(), input.tagged.as_deref(), input.lang.as_deref()) {
            LangFit::Dubbed => "dubbed",
            LangFit::Subtitled => "subtitled",
            LangFit::Other => "other",
        };
        assert_same_json(fit, &case.expected, &case.name);
    }
}

#[test]
fn a_label_has_the_same_subtitle_mark_and_ordinal() {
    for case in cases("trailerListMarks", 40) {
        let name = case.input.name.as_deref();
        let marks = json!({ "subtitled": has_subtitle_mark(name), "ordinal": trailer_ordinal(name) });
        assert_same_json(&marks, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Target {
    Movie,
    Series { seasons: Vec<f64> },
    Season { season: f64, seasons: Vec<f64> },
}

#[test]
fn a_fiche_orders_its_scopes_the_same_way() {
    let cases = load::<Target, Value>("discovery/trailerRankScopes.cases.json");
    assert!(cases.len() >= 10);
    for case in cases {
        let target = match case.input {
            Target::Movie => CatalogTarget::Movie,
            Target::Series { seasons } => CatalogTarget::Series { seasons },
            Target::Season { season, seasons } => CatalogTarget::Season { season, seasons },
        };
        assert_same_json(&catalog_scopes(&target), &case.expected, &case.name);
    }
}

#[test]
fn a_video_has_the_same_version() {
    for case in cases("trailerRankVersion", 15) {
        let input = &case.input;
        let version = trailer_version_of(input.name.as_deref(), input.tagged.as_deref(), input.lang.as_deref());
        assert_same_json(version, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Played {
    claimed: String,
    audio_lang: Option<String>,
    lang: Option<String>,
}

#[test]
fn what_is_heard_corrects_the_version_the_same_way() {
    let cases = load::<Played, Value>("discovery/trailerRankPlayed.cases.json");
    assert!(cases.len() >= 30);
    for case in cases {
        let input = &case.input;
        let version = played_trailer_version(&input.claimed, input.audio_lang.as_deref(), input.lang.as_deref());
        assert_same_json(&version, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct Ranking {
    entries: Vec<TrailerEntry>,
    scopes: Vec<TrailerScope>,
    limit: Option<usize>,
}

#[test]
fn a_catalog_is_ranked_the_same_way() {
    let cases = load::<Ranking, Value>("discovery/trailerRankEntries.cases.json");
    assert!(cases.len() >= 10);
    for case in cases {
        let input = &case.input;
        let ranked = rank_catalog_entries(&input.entries, &input.scopes, input.limit.unwrap_or(MAX_ENTRIES));
        assert_same_json(&ranked, &case.expected, &case.name);
    }
}
