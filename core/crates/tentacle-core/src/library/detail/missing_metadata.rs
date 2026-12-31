//! UN TITRE QUE JELLYFIN N'A PAS (ENCORE) TROUVÉ : ni identifiant chez un fournisseur, ni résumé — et, pour une saison
//! ou un épisode, une série sans images non plus. Portage à l'identique de
//! `packages/shared/src/metadata/missingMetadata.ts`. La fiche le dit d'un mot discret et reste jouable.
//!
//! Faute de savoir, non : un titre lu sans `ProviderIds` (champ non demandé) n'est pas déclaré « sans métadonnées ».

use serde_json::{Value, json};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;

const RESCAN_PATH: &str = "/api/admin/library/rescan";

fn filled(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}

/// La série d'une saison ou d'un épisode a ses images : elle a été trouvée, l'épisode n'est qu'en retard.
fn parent_was_found(item: &Value) -> bool {
    filled(item.get("SeriesPrimaryImageTag"))
        || filled(item.get("ParentLogoImageTag"))
        || item
            .get("ParentBackdropImageTags")
            .and_then(Value::as_array)
            .is_some_and(|tags| !tags.is_empty())
}

pub fn lacks_metadata(item: &Value) -> bool {
    let kind = item.get("Type").and_then(Value::as_str).unwrap_or("");
    let Some(ids) = item.get("ProviderIds").and_then(Value::as_object) else {
        return false;
    };
    matches!(kind, "Movie" | "Series" | "Season" | "Episode")
        && !ids.values().any(|id| filled(Some(id)))
        && !filled(item.get("Overview"))
        && !(matches!(kind, "Season" | "Episode") && parent_was_found(item))
}

/// « Réanalyser maintenant » (administration, serveur qui déclare `admin.libraryRescan`) : le titre, ou la série
/// d'une saison et d'un épisode.
pub async fn rescan(context: &CoreContext, item_id: &str, series_id: Option<&str>) -> Result<bool, Refusal> {
    let server = context.tentacle()?;
    let body = json!({ "itemId": series_id.unwrap_or(item_id) });
    let request = server.request(HttpMethod::Post, RESCAN_PATH, &[]).json(&body);
    server.send(request, RESCAN_PATH).await?;
    crate::freshness::stale::follow_title(context, item_id);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_title_known_to_be_unknown_says_so() {
        let bare = |kind: &str| json!({ "Type": kind, "ProviderIds": {} });
        assert!(lacks_metadata(&bare("Movie")) && lacks_metadata(&bare("Episode")));
        assert!(
            !lacks_metadata(&bare("BoxSet")),
            "une collection n'a pas de fournisseur"
        );
        assert!(
            !lacks_metadata(&json!({ "Type": "Movie" })),
            "champ non demandé : on se tait"
        );
        assert!(!lacks_metadata(
            &json!({ "Type": "Movie", "ProviderIds": { "Tmdb": "603" } })
        ));
        assert!(!lacks_metadata(
            &json!({ "Type": "Movie", "ProviderIds": { "Tmdb": " " }, "Overview": "Neo" })
        ));
        assert!(lacks_metadata(
            &json!({ "Type": "Movie", "ProviderIds": { "Tmdb": " " } })
        ));
        let found = json!({ "Type": "Episode", "ProviderIds": {}, "SeriesPrimaryImageTag": "p" });
        assert!(
            !lacks_metadata(&found),
            "sa série a été trouvée : il n'est qu'en retard"
        );
    }
}
