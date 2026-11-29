//! L'aperçu d'un pays (`RegionPreview`, `useAdminRegionProviders`) : les plateformes que TMDB y
//! référence, dans son ordre d'affichage (`GET /api/admin/metadata/regions/:code`) — assez pour
//! reconnaître un pays, pas au point d'en faire une grille. Le logo est l'adresse TMDB (`w92`) ;
//! sans logo, l'écran pose l'initiale.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::admin::user_sheet::exchange;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;

const TMDB_LOGO: &str = "https://image.tmdb.org/t/p/w92";
/// Les plateformes montrées ; au-delà, « +N ».
pub const REGION_PREVIEW_SHOWN: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminRegionPlatform")]
pub struct RegionPlatform {
    pub name: String,
    pub logo_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminRegionPreview")]
pub struct RegionPreview {
    /// Les premières plateformes, dans l'ordre de TMDB.
    pub shown: Vec<RegionPlatform>,
    /// Celles qui ne sont pas montrées.
    pub more: u32,
}

/// Le code d'un pays : deux lettres majuscules.
pub fn valid_region(code: &str) -> bool {
    code.len() == 2 && code.chars().all(|c| c.is_ascii_uppercase())
}

/// Ce que le serveur répond (`{ region, providers: [{ id, name, logoPath }] }`), mis en aperçu.
pub fn preview_of(body: &Value) -> RegionPreview {
    let providers = body
        .get("providers")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let shown = providers
        .iter()
        .filter_map(|provider| {
            let name = provider.get("name").and_then(Value::as_str)?.trim();
            (!name.is_empty()).then(|| RegionPlatform {
                name: name.to_owned(),
                logo_url: provider
                    .get("logoPath")
                    .and_then(Value::as_str)
                    .filter(|path| path.starts_with('/') && !path.contains(".."))
                    .map(|path| format!("{TMDB_LOGO}{path}")),
            })
        })
        .collect::<Vec<_>>();
    let more = shown.len().saturating_sub(REGION_PREVIEW_SHOWN);
    RegionPreview {
        shown: shown.into_iter().take(REGION_PREVIEW_SHOWN).collect(),
        more: u32::try_from(more).unwrap_or(u32::MAX),
    }
}

/// `admin.regionPreview`.
pub async fn read_region_preview(context: &CoreContext, region: &str) -> Result<RegionPreview, Refusal> {
    if !valid_region(region) {
        return Err(Refusal("invalid_region"));
    }
    let path = format!("/api/admin/metadata/regions/{region}");
    let (status, body) = exchange(context, HttpMethod::Get, &path, None).await?;
    if !(200..300).contains(&status) {
        return Err(Refusal("load_failed"));
    }
    Ok(preview_of(&body))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_first_ten_platforms_are_shown_with_their_tmdb_logo() {
        let providers: Vec<Value> = (0..13)
            .map(|n| json!({ "id": n, "name": format!("P{n}"), "logoPath": format!("/l{n}.png") }))
            .collect();
        let preview = preview_of(&json!({ "region": "FR", "providers": providers }));
        assert_eq!(preview.shown.len(), REGION_PREVIEW_SHOWN);
        assert_eq!(preview.more, 3);
        assert_eq!(
            preview.shown[0].logo_url.as_deref(),
            Some("https://image.tmdb.org/t/p/w92/l0.png")
        );
    }

    #[test]
    fn a_missing_or_odd_logo_leaves_the_initial_and_a_nameless_entry_is_dropped() {
        let preview = preview_of(&json!({ "providers": [
            { "id": 1, "name": "Sans logo", "logoPath": null },
            { "id": 2, "name": "Détour", "logoPath": "/../x.png" },
            { "id": 3, "name": " " },
        ] }));
        assert_eq!(preview.shown.len(), 2);
        assert!(preview.shown.iter().all(|platform| platform.logo_url.is_none()));
        assert_eq!(preview_of(&json!({})), RegionPreview::default());
    }

    #[test]
    fn only_a_two_letter_code_is_asked() {
        assert!(valid_region("FR"));
        assert!(!valid_region("fr"));
        assert!(!valid_region("FRA"));
        assert!(!valid_region("../"));
    }
}
