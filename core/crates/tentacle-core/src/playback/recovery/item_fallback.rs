//! La fiche du lecteur quand Tentacle ne répond plus.
//!
//! Portage à l'identique de `player/playerItemFallback.ts` (tv-core). Le flux
//! attend la fiche complète : sans elle, ni conteneur, ni pistes, ni reprise.
//! Tentacle coupé, elle échouait au bout de 14 s (deux échelles de relances)
//! et le flux partait à l'aveugle — transcodage depuis 0:00, mesuré sur un
//! film à reprendre à 1:23 qui se lisait en direct une minute plus tôt.
//!
//! Deux recours, dans cet ordre, et seulement quand le serveur ne répond pas
//! (sa fiche porte la reprise la plus fraîche) :
//! 1. la fiche déjà en CACHE (cartes de l'accueil, épisodes d'une saison,
//!    Ma liste…), si elle est jouable ;
//! 2. sinon, la fiche lue EN DIRECT chez Jellyfin, avec le jeton de
//!    l'appareil — impossible en mode proxy (aucun jeton) : on en reste alors
//!    au comportement d'avant.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Le temps laissé à la fiche du serveur avant de demander si Tentacle répond.
pub const ITEM_FALLBACK_AFTER_MS: f64 = 1500.0;

/// Ce que la règle lit d'une fiche (`MediaItem`) : la première source et les
/// types de ses pistes. Les autres champs de Jellyfin sont ignorés.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields)]
pub struct FallbackItem {
    pub media_sources: Option<Vec<FallbackSource>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields)]
pub struct FallbackSource {
    pub media_streams: Option<Vec<FallbackStream>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields)]
pub struct FallbackStream {
    pub r#type: Option<String>,
}

/// Une fiche JOUABLE porte sa source et les pistes de celle-ci : c'est ce que
/// lit le flux (lecture directe, pistes, reprise). Les rangées qui demandent
/// `MediaSources` en donnent ; une carte sans source, non.
pub fn is_playable_item(item: Option<&FallbackItem>) -> bool {
    item.and_then(|item| item.media_sources.as_ref())
        .and_then(|sources| sources.first())
        .and_then(|source| source.media_streams.as_ref())
        .is_some_and(|streams| streams.iter().any(|stream| stream.r#type.as_deref() == Some("Video")))
}

/// Faut-il chercher la fiche ailleurs ? Jamais tant que le serveur l'a
/// rendue ; dès que sa requête a échoué, ou qu'une sonde le dit muet
/// (`None` : pas encore sondé).
pub fn needs_item_fallback(has_server_item: bool, server_failed: bool, tentacle_silent: Option<bool>) -> bool {
    if has_server_item {
        return false;
    }
    server_failed || tentacle_silent == Some(true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ItemFallbackPlan {
    Cache,
    Direct,
    None,
}

/// Le recours à prendre : le cache s'il est jouable, sinon la lecture directe
/// si le direct est configuré.
pub fn item_fallback_plan(cached: Option<&FallbackItem>, direct_available: bool) -> ItemFallbackPlan {
    if is_playable_item(cached) {
        ItemFallbackPlan::Cache
    } else if direct_available {
        ItemFallbackPlan::Direct
    } else {
        ItemFallbackPlan::None
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    fn with_streams(types: &[&str]) -> FallbackItem {
        let media_streams = types
            .iter()
            .map(|kind| FallbackStream {
                r#type: Some((*kind).to_owned()),
            })
            .collect();
        FallbackItem {
            media_sources: Some(vec![FallbackSource {
                media_streams: Some(media_streams),
            }]),
        }
    }

    #[test]
    fn a_card_without_a_source_or_without_a_video_track_is_not_playable() {
        assert!(!is_playable_item(None));
        assert!(!is_playable_item(Some(&FallbackItem::default())));
        let no_streams = FallbackItem {
            media_sources: Some(vec![FallbackSource::default()]),
        };
        assert!(!is_playable_item(Some(&no_streams)));
        assert!(!is_playable_item(Some(&with_streams(&["Audio"]))));
        assert!(is_playable_item(Some(&with_streams(&["Video", "Audio", "Subtitle"]))));
    }

    #[test]
    fn the_server_item_always_wins_and_a_failed_request_or_a_silent_tentacle_open_the_fallbacks() {
        assert!(!needs_item_fallback(true, true, Some(true)));
        assert!(!needs_item_fallback(false, false, Some(false)));
        assert!(!needs_item_fallback(false, false, None));
        assert!(needs_item_fallback(false, true, None));
        assert!(needs_item_fallback(false, false, Some(true)));
    }

    #[test]
    fn the_cache_first_when_playable_then_direct_when_configured() {
        let playable = with_streams(&["Video"]);
        assert_eq!(item_fallback_plan(Some(&playable), true), ItemFallbackPlan::Cache);
        assert_eq!(item_fallback_plan(Some(&playable), false), ItemFallbackPlan::Cache);
        assert_eq!(item_fallback_plan(None, true), ItemFallbackPlan::Direct);
        assert_eq!(
            item_fallback_plan(Some(&FallbackItem::default()), false),
            ItemFallbackPlan::None
        );
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        #[serde(default)]
        cached: Option<FallbackItem>,
        direct_available: bool,
        has_server_item: bool,
        server_failed: bool,
        tentacle_silent: Option<bool>,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.itemFallback.cases.json");
        assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let cached = input.cached.as_ref();
            let actual = json!({
                "playable": is_playable_item(cached),
                "needs": needs_item_fallback(input.has_server_item, input.server_failed, input.tentacle_silent),
                "plan": item_fallback_plan(cached, input.direct_available),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
