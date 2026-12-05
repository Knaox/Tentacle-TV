//! Ce que « Lire » ouvre, lu dans l'adresse `/watch/<id>` : `?version=<MediaSourceId>`, la version
//! choisie sur la fiche (`VERSION_QUERY_PARAM` de CEF, `pickMediaSource`) ; pistes et départ s'y
//! ajouteront.
use gpui::Context;
use tentacle_gpui_kit::route::{self, Params, Route};

use super::PlayerStage;
use crate::session::Detour;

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

impl PlayerStage {
    /// La cible n'a pas de flux (M-5 : une série, un conteneur) : le lecteur va à l'épisode à lire,
    /// sinon à la fiche — jamais à un écran d'échec. En PiP, l'épisode s'y joue ; la fiche, elle,
    /// s'ouvre dans la page et la fenêtre PiP se ferme (sa lecture d'avant est déjà relâchée).
    pub(super) fn follow_detour(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let Some(detour) = playing.session.update(cx, |session, _| session.detour.take()) else {
            return;
        };
        crate::video::mpv::trace::line("stage", || serde_json::json!({ "detour": format!("{detour:?}") }));
        let in_pip = self.in_pip();
        match detour {
            Detour::Episode(item_id) if in_pip => self.play_in_pip(WatchTarget { item_id, version: None }, cx),
            Detour::Episode(item_id) => route::replace(format!("/watch/{item_id}"), cx),
            Detour::Page(item_id) => {
                self.close_because("nothing-to-play", cx);
                let page = format!("/media/{item_id}");
                if in_pip {
                    route::navigate(page, cx);
                } else {
                    route::replace(page, cx);
                }
            }
        }
    }
}
