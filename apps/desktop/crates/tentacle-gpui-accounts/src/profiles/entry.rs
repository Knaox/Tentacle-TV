//! D'OÙ « Qui regarde ? » s'ouvre : « Changer de profil » (la session), l'ouverture de l'app (le moteur
//! dit ce qu'il en est : l'appareil d'abord, le serveur ensuite), ou la réponse du serveur qui vient
//! d'imposer la question à l'app déjà ouverte (K-17).
use gpui::{Context, Task};
use tentacle_gpui_kit::{activity, engine};

use super::model::{Listing, listing_of};
use super::ops;
use super::screen::WhoIsWatching;

pub enum Entry {
    /// « Changer de profil », depuis une session.
    Switch,
    /// À l'ouverture d'une session, relue ou connectée ici.
    Launch,
    /// La réponse du serveur qui vient d'imposer la question.
    Fresh(Listing),
}

impl WhoIsWatching {
    /// La décision de l'ouverture : la question, ou l'app. Décidé d'après l'appareil, le serveur est
    /// redemandé en fond : il remplace la liste montrée, ou IMPOSE encore la question (`watch_late`).
    pub(super) fn decide(cx: &mut Context<Self>) -> Task<()> {
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let found = {
                let _flight = activity::track();
                ops::opening(&client, true).await
            };
            let follow = found.as_ref().is_ok_and(|opening| opening.follow);
            let asked = found.as_ref().is_ok_and(|opening| opening.asks);
            let _ = view.update(cx, |view, cx| view.launched(found, cx));
            if !follow {
                return;
            }
            if asked {
                let fresh = ops::fresh(&client).await.map(|fresh| listing_of(&fresh.board));
                let _ = view.update(cx, |view, cx| view.refreshed(fresh, cx));
            } else {
                cx.update(super::launch::watch_late);
            }
        })
    }
}
