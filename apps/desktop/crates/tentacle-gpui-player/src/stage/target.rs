//! Ce que « Lire » ouvre, lu dans l'adresse `/watch/<id>` : `?version=<MediaSourceId>`, la version
//! choisie sur la fiche (`VERSION_QUERY_PARAM` de CEF, `pickMediaSource`) ; pistes et départ s'y
//! ajouteront.
use tentacle_gpui_kit::route::{Params, Route};

#[derive(Clone, Debug, PartialEq)]
pub struct WatchTarget {
    pub item_id: String,
    /// La source choisie sur la fiche ; `None` : celle que Jellyfin lirait.
    pub version: Option<String>,
}

impl WatchTarget {
    pub(super) fn of(route: &Route, params: &Params) -> Self {
        Self {
            item_id: params["itemId"].clone(),
            version: route
                .query_value("version")
                .filter(|version| !version.is_empty())
                .map(str::to_owned),
        }
    }
}
