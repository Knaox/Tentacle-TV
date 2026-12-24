//! D'OÙ « Qui regarde ? » s'ouvre, et où il lit ses profils : « Changer de profil » (la session),
//! l'ouverture de l'app (le miroir, puis le serveur), une connexion (le serveur seul), ou la
//! réponse du serveur qui vient d'imposer la question à l'app déjà ouverte (K-17).
use gpui::{Context, Task};
use tentacle_gpui_kit::{activity, engine};

use super::model::Listing;
use super::ops::{self, Mode};
use super::screen::WhoIsWatching;

/// D'où l'écran s'ouvre, et où il lit ses profils.
pub enum Entry {
    /// « Changer de profil », depuis une session.
    Switch,
    /// À l'ouverture de l'app : le miroir d'abord, le serveur en fond.
    Mirror,
    /// À l'ouverture d'une session connectée ici : le serveur seul.
    Server,
    /// La réponse du serveur qui vient d'imposer la question (l'app ouverte d'après le miroir).
    Fresh(Listing),
}

impl WhoIsWatching {
    /// La décision de l'ouverture : le miroir d'abord s'il vaut (`launchDecision.ts`) — la
    /// question, ou l'app, tout de suite ; puis le serveur, qui remplace la liste montrée, ou qui
    /// peut encore IMPOSER la question à l'app ouverte (`launch::watch_late`, K-17). Sans miroir,
    /// ou après une connexion : le serveur seul.
    pub(super) fn decide(mode: Mode, mirror: bool, cx: &mut Context<Self>) -> Task<()> {
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            if mirror && let Some(kept) = ops::kept_listing(&client, mode).await {
                let asked = kept.wanted_at_launch;
                let _ = view.update(cx, |view, cx| view.launched(Ok((kept, false)), cx));
                if asked {
                    let fresh = ops::listing(client, mode).await;
                    let _ = view.update(cx, |view, cx| view.refreshed(fresh, cx));
                } else {
                    cx.update(|cx| super::launch::watch_late(mode, cx));
                }
                return;
            }
            let _flight = activity::track();
            let found = ops::launch_listing(client, mode).await;
            let _ = view.update(cx, |view, cx| {
                if mode == Mode::Server {
                    super::refusal::heard(found.as_ref().err(), cx);
                }
                view.launched(found, cx);
            });
        })
    }
}
