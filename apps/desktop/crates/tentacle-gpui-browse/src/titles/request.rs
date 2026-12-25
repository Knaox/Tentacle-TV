//! LE GESTE « DEMANDER » d'un titre hors bibliothèque (`useExternalTitleActions` › `request`) :
//!
//! - une SÉRIE se demande par saisons : elles se choisissent ici (`seasons`) quand l'extension sait les dire ; sinon
//!   sur SA page, à l'adresse qu'elle donne ;
//! - un FILM part sur place : son bouton dit « Demandé » dans l'image du clic, et la phrase de l'extension (« … est
//!   demandé — vous serez prévenu à son arrivée ») est dite par un avis ; sans phrase, les mots de l'app.
//!
//! Un refus de l'extension (quota, droits, déjà demandé) est un RÉSULTAT, dit avec ses mots — jamais une panne ; le
//! bouton redevient ce qu'il était.
use std::rc::Rc;

use gpui::App;
use tentacle_client::{TitleRequestMode, TitleRequestOffer, TitleRequestOutcome};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, i18n, route};

use super::seasons::{self, SeasonTarget};
use super::{ask, live, store};

/// Demande le titre `key` selon l'offre de l'extension ; son état se tient dans la mémoire partagée (`store`), et
/// toutes les cartes du titre le disent.
pub fn request(key: &str, name: &str, offer: &TitleRequestOffer, cx: &mut App) {
    // Déjà parti : le même bouton, qui dit « Demandé ».
    if live::requested(key, cx) {
        return;
    }
    if key.starts_with("tv:") && store::picks_seasons(cx) {
        let asked = key.to_owned();
        let target = SeasonTarget {
            series_id: None,
            key: key.to_owned(),
            name: name.to_owned(),
            on_requested: Some(Rc::new(move |cx| live::settled(&asked, true, None, cx))),
        };
        seasons::open(target, cx);
        return;
    }
    if let (TitleRequestMode::Open, Some(href)) = (offer.mode, offer.href.as_deref()) {
        route::navigate(href, cx);
        return;
    }
    live::sent(key, cx);
    let (client, key) = (engine::client(cx), key.to_owned());
    let lang = i18n::current_lang().code();
    cx.spawn(async move |cx| {
        let outcome = ask::request(&client, key.clone(), lang, None).await;
        cx.update(|cx| match outcome {
            Some(TitleRequestOutcome::Open { href }) => {
                live::settled(&key, false, None, cx);
                route::navigate(href.as_str(), cx);
            }
            Some(TitleRequestOutcome::Done { ok, message, state }) => {
                let fallback = if ok { "cards:requestSent" } else { "cards:requestFailed" };
                toast::show(cx, message.unwrap_or_else(|| i18n::tr(fallback)));
                live::settled(&key, ok, state, cx);
            }
            None => {
                toast::failed(cx, i18n::tr("cards:requestFailed"));
                live::settled(&key, false, None, cx);
            }
        });
    })
    .detach();
}
