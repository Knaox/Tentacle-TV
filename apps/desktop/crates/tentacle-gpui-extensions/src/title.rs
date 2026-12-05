//! Les gestes de l'APP sur un titre TMDB qu'une vue montre (`title`) — jamais une route de
//! l'extension. Le moteur dit où est le titre dans la bibliothèque du compte : l'app ouvre sa
//! fiche, sa lecture ou sa bande-annonce ; noter, Ma liste et « j'aime » s'écrivent par le moteur
//! (tout de suite pour un titre présent, « à son arrivée » pour un titre absent), puis la vue se
//! relit — ses libellés et ses pastilles suivent.
use gpui::Context;
use serde_json::json;
use tentacle_client::{MarkKind, ViewAction, ViewTitleAct};
use tentacle_gpui_kit::cards::ask::series_play;
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::{engine, i18n, t};

use crate::act::run_key;
use crate::pane::Pane;
use crate::{ask, rate_sheet, sheet};

impl Pane {
    pub(crate) fn title(
        &mut self,
        action: &ViewAction,
        scope: &str,
        act: ViewTitleAct,
        title: String,
        cx: &mut Context<Self>,
    ) {
        match act {
            ViewTitleAct::Watchlist => self.mark(run_key(scope, &action.id), title, MarkKind::Watchlist, cx),
            ViewTitleAct::Like => self.mark(run_key(scope, &action.id), title, MarkKind::Like, cx),
            ViewTitleAct::Rate => rate_sheet::open(cx.weak_entity(), title, action.label.clone(), cx),
            ViewTitleAct::Open | ViewTitleAct::Play | ViewTitleAct::Trailer => self.go_to_title(act, title, cx),
        }
    }

    /// Ma liste ou « j'aime » : le bouton dit « en cours » aussitôt, l'avis dit ce qui a été fait.
    fn mark(&mut self, key: String, title: String, kind: MarkKind, cx: &mut Context<Self>) {
        self.running.insert(key.clone());
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |pane, cx| {
            let outcome = ask::mark(&client, title, kind).await;
            let _ = pane.update(cx, |pane, cx| {
                pane.running.remove(&key);
                let said = match (&outcome, kind) {
                    (Ok(outcome), MarkKind::Watchlist) if outcome.on && outcome.pending => {
                        Some("cards:watchlistOnArrivalAdded")
                    }
                    (Ok(outcome), MarkKind::Watchlist) if outcome.on => Some("cards:watchlistAdded"),
                    (Ok(outcome), MarkKind::Like) if outcome.on && outcome.pending => {
                        Some("cards:favoriteOnArrivalAdded")
                    }
                    (Ok(outcome), MarkKind::Like) if outcome.on => Some("cards:favoriteAdded"),
                    (Ok(_), _) => None,
                    (Err(_), MarkKind::Watchlist) => Some("cards:watchlistFailed"),
                    (Err(_), MarkKind::Like) => Some("cards:favoriteFailed"),
                };
                if let Some(key) = said {
                    toast::show(cx, i18n::tr(key));
                }
                if outcome.is_ok() {
                    pane.refresh(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Ouvrir, lire, la bande-annonce : là où est le titre dans la bibliothèque du compte.
    fn go_to_title(&mut self, act: ViewTitleAct, title: String, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        let key = title.clone();
        cx.spawn(async move |_, cx| {
            let target = ask::title(&client, title).await.ok();
            // « Lire » une SÉRIE lance un épisode, jamais la série (M-5, depuis la fiche d'une extension :
            // `/watch/<id de série>` échouait) — l'épisode entamé ou le premier non vu, la règle des cartes
            // (`library.seriesWatch`).
            let series = target
                .as_ref()
                .filter(|target| act == ViewTitleAct::Play && target.media_type == "tv");
            let episode = match series.and_then(|target| target.item_id.clone()) {
                Some(id) => Some(series_play(&client, &id).await.and_then(|play| play.episode_id)),
                None => None,
            };
            cx.update(|cx| match (act, target.and_then(|target| target.item_id)) {
                (ViewTitleAct::Play, Some(id)) => {
                    sheet::close_all(cx);
                    route::navigate(play_route(&id, episode), cx);
                }
                (ViewTitleAct::Trailer, Some(id)) => {
                    let data = json!({ "item_id": id, "lang": i18n::current_lang().code() });
                    match cx.build_action("player::OpenTrailer", Some(data)) {
                        Ok(action) => cx.dispatch_action(action.as_ref()),
                        Err(_) => route::navigate(format!("/media/{id}"), cx),
                    }
                }
                (_, Some(id)) => {
                    sheet::close_all(cx);
                    route::navigate(format!("/media/{id}"), cx);
                }
                // Un titre ABSENT a quand même sa bande-annonce : celle que le serveur sert pour son
                // aperçu, par sa clé TMDB (la visionneuse du lecteur, au-dessus de la feuille).
                (ViewTitleAct::Trailer, None) => {
                    let data = json!({ "title": key, "lang": i18n::current_lang().code() });
                    match cx.build_action("player::OpenTrailer", Some(data)) {
                        Ok(action) => cx.dispatch_action(action.as_ref()),
                        Err(_) => toast::show(cx, t!("extensionViews:notInLibrary")),
                    }
                }
                (_, None) => toast::show(cx, t!("extensionViews:notInLibrary")),
            });
        })
        .detach();
    }
}

/// Où mène « Lire » d'un titre résolu : la lecture de l'épisode choisi pour une série (`Some(Some(…))`),
/// sa fiche quand elle n'en a aucun à lancer (vue en entier, sans épisode, état illisible : `Some(None)`),
/// la lecture du titre lui-même sinon (un film). PUR, testé.
fn play_route(item_id: &str, episode: Option<Option<String>>) -> String {
    match episode {
        Some(Some(episode)) => format!("/watch/{episode}"),
        Some(None) => format!("/media/{item_id}"),
        None => format!("/watch/{item_id}"),
    }
}

#[cfg(test)]
mod tests {
    use super::play_route;

    #[test]
    fn playing_a_series_launches_an_episode_never_the_series() {
        assert_eq!(play_route("serie", Some(Some("ep4".into()))), "/watch/ep4");
        // Rien à lancer : la fiche de la série, jamais `/watch/<série>`.
        assert_eq!(play_route("serie", Some(None)), "/media/serie");
        // Un film se lit lui-même.
        assert_eq!(play_route("film", None), "/watch/film");
    }
}
