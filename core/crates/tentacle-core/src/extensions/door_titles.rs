//! Ce que la porte rend du contrat `titles` (`extensions.*`) : une intention
//! par règle, du nom de la règle TypeScript qu'elle remplace.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::title_request::{TitleRequestBody, TitleRequestOrigin, is_title_origin, title_request_body};
use super::title_seasons::{TitleSeason, TitleSeasonsAnswer, read_title_gaps, read_title_seasons, requestable_gaps};
use super::title_state::{
    TitleRequestOutcome, TitleState, read_title_request_outcome, read_title_state, read_title_states,
};
use super::titles::{
    ParsedTitleKey, TitleMediaType, TitleProvider, my_titles_url, parse_title_key, series_title_key, title_gaps_url,
    title_key, title_media_type, title_provider, title_request_url, title_seasons_url, title_state_url,
    titles_access_url,
};
use super::titles_mine::{MyTitle, TitlesAccess, read_my_titles, read_titles_access, season_runs, with_my_title};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "ExtTitlesIntent")]
pub enum TitlesIntent {
    TitleKey {
        media_type: TitleMediaType,
        tmdb_id: i64,
    },
    TitleMediaType {
        kind: String,
    },
    ParseTitleKey {
        key: String,
    },
    /// La source des titres, d'après la liste de `/api/plugins/active`.
    TitleProvider {
        #[ts(type = "Array<unknown>")]
        plugins: Vec<Value>,
    },
    TitleStateUrl {
        provider: Box<TitleProvider>,
        keys: Vec<String>,
        lang: String,
    },
    TitleRequestUrl {
        provider: Box<TitleProvider>,
    },
    ReadTitleState {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
    },
    ReadTitleStates {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
        keys: Vec<String>,
    },
    ReadTitleRequestOutcome {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
    },
    /// Le corps du geste « demander » ; `null` si la clé ne se lit pas.
    TitleRequestBody {
        key: String,
        lang: String,
        #[serde(default)]
        #[ts(optional)]
        seasons: Option<Vec<i64>>,
        #[serde(default)]
        #[ts(optional)]
        origin: Option<TitleRequestOrigin>,
    },
    IsTitleOrigin {
        #[serde(default)]
        #[ts(type = "unknown")]
        value: Value,
    },
    TitlesAccessUrl {
        provider: Box<TitleProvider>,
    },
    MyTitlesUrl {
        provider: Box<TitleProvider>,
        lang: String,
        #[serde(default)]
        #[ts(optional)]
        origin: Option<String>,
    },
    ReadTitlesAccess {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
    },
    ReadMyTitles {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
    },
    WithMyTitle {
        list: Vec<MyTitle>,
        title: Box<MyTitle>,
    },
    SeasonRuns {
        seasons: Vec<i64>,
    },
    TitleSeasonsUrl {
        provider: Box<TitleProvider>,
        key: String,
        lang: String,
    },
    ReadTitleSeasons {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
    },
    TitleGapsUrl {
        provider: Box<TitleProvider>,
        keys: Vec<String>,
        lang: String,
    },
    ReadTitleGaps {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
        keys: Vec<String>,
    },
    RequestableGaps {
        seasons: Vec<TitleSeason>,
    },
    SeriesTitleKey {
        #[serde(default)]
        #[ts(type = "unknown")]
        item: Value,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "ExtTitlesAnswer")]
pub enum TitlesAnswer {
    TitleKey(String),
    TitleMediaType(TitleMediaType),
    ParseTitleKey(Option<ParsedTitleKey>),
    TitleProvider(Option<TitleProvider>),
    TitleStateUrl(String),
    TitleRequestUrl(Option<String>),
    ReadTitleState(Option<TitleState>),
    ReadTitleStates(BTreeMap<String, TitleState>),
    ReadTitleRequestOutcome(Option<TitleRequestOutcome>),
    TitleRequestBody(Option<TitleRequestBody>),
    IsTitleOrigin(bool),
    TitlesAccessUrl(Option<String>),
    MyTitlesUrl(Option<String>),
    ReadTitlesAccess(Option<TitlesAccess>),
    ReadMyTitles(Vec<MyTitle>),
    WithMyTitle(Vec<MyTitle>),
    SeasonRuns(Vec<String>),
    TitleSeasonsUrl(Option<String>),
    ReadTitleSeasons(TitleSeasonsAnswer),
    TitleGapsUrl(Option<String>),
    ReadTitleGaps(BTreeMap<String, Vec<TitleSeason>>),
    RequestableGaps(Vec<TitleSeason>),
    SeriesTitleKey(Option<String>),
}

pub fn handle(intent: TitlesIntent) -> TitlesAnswer {
    use TitlesAnswer as A;
    use TitlesIntent as I;
    match intent {
        I::TitleKey { media_type, tmdb_id } => A::TitleKey(title_key(media_type, tmdb_id)),
        I::TitleMediaType { kind } => A::TitleMediaType(title_media_type(&kind)),
        I::ParseTitleKey { key } => A::ParseTitleKey(parse_title_key(&key)),
        I::TitleProvider { plugins } => A::TitleProvider(title_provider(&plugins)),
        I::TitleStateUrl { provider, keys, lang } => A::TitleStateUrl(title_state_url(&provider, &keys, &lang)),
        I::TitleRequestUrl { provider } => A::TitleRequestUrl(title_request_url(&provider)),
        I::ReadTitleState { raw } => A::ReadTitleState(read_title_state(Some(&raw))),
        I::ReadTitleStates { raw, keys } => A::ReadTitleStates(read_title_states(Some(&raw), &keys)),
        I::ReadTitleRequestOutcome { raw } => A::ReadTitleRequestOutcome(read_title_request_outcome(Some(&raw))),
        I::TitleRequestBody {
            key,
            lang,
            seasons,
            origin,
        } => A::TitleRequestBody(
            parse_title_key(&key).map(|parsed| title_request_body(parsed, &lang, seasons, origin.as_ref())),
        ),
        I::IsTitleOrigin { value } => A::IsTitleOrigin(is_title_origin(&value)),
        I::TitlesAccessUrl { provider } => A::TitlesAccessUrl(titles_access_url(&provider)),
        I::MyTitlesUrl { provider, lang, origin } => A::MyTitlesUrl(my_titles_url(&provider, &lang, origin.as_deref())),
        I::ReadTitlesAccess { raw } => A::ReadTitlesAccess(read_titles_access(Some(&raw))),
        I::ReadMyTitles { raw } => A::ReadMyTitles(read_my_titles(Some(&raw))),
        I::WithMyTitle { list, title } => A::WithMyTitle(with_my_title(&list, *title)),
        I::SeasonRuns { seasons } => A::SeasonRuns(season_runs(&seasons)),
        I::TitleSeasonsUrl { provider, key, lang } => A::TitleSeasonsUrl(title_seasons_url(&provider, &key, &lang)),
        I::ReadTitleSeasons { raw } => A::ReadTitleSeasons(read_title_seasons(Some(&raw))),
        I::TitleGapsUrl { provider, keys, lang } => A::TitleGapsUrl(title_gaps_url(&provider, &keys, &lang)),
        I::ReadTitleGaps { raw, keys } => A::ReadTitleGaps(read_title_gaps(Some(&raw), &keys)),
        I::RequestableGaps { seasons } => A::RequestableGaps(requestable_gaps(&seasons)),
        I::SeriesTitleKey { item } => A::SeriesTitleKey(series_title_key(&item)),
    }
}
