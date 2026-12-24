//! LE GESTE « DEMANDER » d'un titre hors bibliothèque (`useExternalTitleActions` › `request`) :
//!
//! - l'extension demande un CHOIX (les saisons d'une série, offre `open`) : on ouvre SA page, à
//!   l'adresse qu'elle donne ;
//! - sinon la demande part sur place, et la phrase de l'extension (« … est demandé — vous serez
//!   prévenu à son arrivée ») est dite par un avis ; sans phrase, les mots de l'app.
//!
//! Un refus de l'extension (quota, droits, déjà demandé) est un RÉSULTAT, dit avec ses mots —
//! jamais une panne.
use gpui::App;
use tentacle_client::{TitleRequestMode, TitleRequestOffer, TitleRequestOutcome, TitleState};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, i18n, route};

use super::ask;

/// Ce que le geste a changé : le nouvel état du titre quand l'extension le rend (« Demandé »).
pub type Settled = Box<dyn FnOnce(Option<TitleState>, &mut App)>;

/// Demande `key` selon `offer` ; `settled` est appelé quand la demande est revenue (jamais pour
/// une page ouverte).
pub fn request(key: String, offer: &TitleRequestOffer, settled: Settled, cx: &mut App) {
    if let (TitleRequestMode::Open, Some(href)) = (offer.mode, offer.href.as_deref()) {
        route::navigate(href, cx);
        return;
    }
    let client = engine::client(cx);
    let lang = i18n::current_lang().code();
    cx.spawn(async move |cx| {
        let outcome = ask::request(&client, key, lang, None).await;
        cx.update(|cx| match outcome {
            Some(TitleRequestOutcome::Open { href }) => route::navigate(href.as_str(), cx),
            Some(TitleRequestOutcome::Done { ok, message, state }) => {
                let fallback = if ok { "cards:requestSent" } else { "cards:requestFailed" };
                toast::show(cx, message.unwrap_or_else(|| i18n::tr(fallback)));
                settled(state, cx);
            }
            None => {
                toast::failed(cx, i18n::tr("cards:requestFailed"));
                settled(None, cx);
            }
        });
    })
    .detach();
}

/// Le geste « Demander » d'une carte lue dans la mémoire partagée des titres (`store`) : l'état
/// rendu par l'extension y remplace l'ancien, et toutes les cartes du titre le disent.
pub fn store_click(key: &str, offer: TitleRequestOffer) -> tentacle_gpui_kit::cards::tray::Click {
    let key = key.to_owned();
    Box::new(move |_, _, cx| {
        let settled_key = key.clone();
        let settled: Settled = Box::new(move |state, cx| super::store::settle(settled_key, state, cx));
        request(key.clone(), &offer, settled, cx);
    })
}
