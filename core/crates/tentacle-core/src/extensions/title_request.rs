//! Le geste « demander » : son corps, et d'où il part quand le client le dit
//! (`pluginTitleOrigin.ts`). L'origine est facultative et additive : une
//! extension d'avant l'ignore.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::titles::{ParsedTitleKey, TitleMediaType};

/// Les origines qu'une demande peut porter : « tv », un téléviseur quel qu'il soit.
pub const TITLE_ORIGINS: &[&str] = &["tv"];

pub fn is_title_origin(value: &Value) -> bool {
    value.as_str().is_some_and(|origin| TITLE_ORIGINS.contains(&origin))
}

/// D'où part une demande, quand le client le dit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtTitleRequestOrigin")]
pub struct TitleRequestOrigin {
    pub origin: String,
    pub platform: String,
}

/// Le corps du geste « demander » : ses champs, dans l'ordre où les clients
/// d'aujourd'hui les écrivent, et l'origine quand le client la dit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtTitleRequestBody")]
pub struct TitleRequestBody {
    pub media_type: TitleMediaType,
    pub tmdb_id: i64,
    pub lang: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub seasons: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub origin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub platform: Option<String>,
}

pub fn title_request_body(
    parsed: ParsedTitleKey,
    lang: &str,
    seasons: Option<Vec<i64>>,
    origin: Option<&TitleRequestOrigin>,
) -> TitleRequestBody {
    TitleRequestBody {
        media_type: parsed.media_type,
        tmdb_id: parsed.tmdb_id,
        lang: lang.to_owned(),
        seasons,
        origin: origin.map(|origin| origin.origin.clone()),
        platform: origin.map(|origin| origin.platform.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_body_keeps_the_order_clients_write_today() {
        let parsed = ParsedTitleKey {
            media_type: TitleMediaType::Tv,
            tmdb_id: 1399,
        };
        let origin = TitleRequestOrigin {
            origin: "tv".to_owned(),
            platform: "appletv".to_owned(),
        };
        let body = title_request_body(parsed, "fr", Some(vec![1, 2]), Some(&origin));
        assert_eq!(
            serde_json::to_string(&body).ok().as_deref(),
            Some(r#"{"mediaType":"tv","tmdbId":1399,"lang":"fr","seasons":[1,2],"origin":"tv","platform":"appletv"}"#)
        );
        let plain = title_request_body(
            ParsedTitleKey {
                media_type: TitleMediaType::Movie,
                tmdb_id: 603,
            },
            "en",
            None,
            None,
        );
        assert_eq!(
            serde_json::to_string(&plain).ok().as_deref(),
            Some(r#"{"mediaType":"movie","tmdbId":603,"lang":"en"}"#)
        );
    }
}
