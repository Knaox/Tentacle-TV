//! Ce que « Lire » ouvre, lu dans l'adresse `/watch/<id>` : `?version=<MediaSourceId>`, la version
//! choisie sur la fiche (`VERSION_QUERY_PARAM` de CEF, `pickMediaSource`) ; `?start=<secondes>`,
//! l'instant cliqué dans le ruban ou les chapitres de la fiche.
use gpui::Context;
use tentacle_gpui_kit::route::{self, Params, Route};

use super::PlayerStage;
use crate::session::Detour;

#[derive(Clone, Debug, PartialEq)]
pub struct WatchTarget {
    pub item_id: String,
    /// La source choisie sur la fiche ; `None` : celle que Jellyfin lirait.
    pub version: Option<String>,
    /// Où commencer, en secondes ; `None` : la reprise du compte.
    pub start: Option<f64>,
}

/// Un instant lisible : un nombre fini, jamais négatif. PUR.
fn start_of(raw: &str) -> Option<f64> {
    raw.parse::<f64>()
        .ok()
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
}

impl WatchTarget {
    pub(super) fn of(route: &Route, params: &Params) -> Self {
        Self {
            item_id: params["itemId"].clone(),
            version: route
                .query_value("version")
                .filter(|version| !version.is_empty())
                .map(str::to_owned),
            start: route.query_value("start").and_then(start_of),
        }
    }

    /// Un titre lancé par l'app elle-même : sa version et sa reprise d'office.
    pub(super) fn title(item_id: String) -> Self {
        Self {
            item_id,
            version: None,
            start: None,
        }
    }

    /// La même lecture : l'instant demandé n'en fait pas une autre.
    pub(super) fn same_title(&self, other: &Self) -> bool {
        self.item_id == other.item_id && self.version == other.version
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
            Detour::Episode(item_id) if in_pip => self.play_in_pip(WatchTarget::title(item_id), cx),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instant_that_cannot_be_read_is_none() {
        assert_eq!(start_of("754.25"), Some(754.25));
        assert_eq!(start_of("0"), Some(0.0));
        for raw in ["", "-3", "NaN", "inf", "3:19", "bientôt"] {
            assert_eq!(start_of(raw), None, "{raw}");
        }
    }

    #[test]
    fn the_same_film_at_another_instant_is_the_same_playback() {
        let film = WatchTarget::title("a".into());
        let later = WatchTarget {
            start: Some(90.0),
            ..film.clone()
        };
        assert!(film.same_title(&later));
        assert!(!film.same_title(&WatchTarget::title("b".into())));
    }
}
