//! UNE RECOMMANDATION HORS BIBLIOTHÈQUE — `RecoCard` d'un titre sans `jellyfinItemId` : la carte des
//! titres absents (`titles::card`), variante `reco` : « À la demande » (ou l'état que l'extension
//! en donne), la note de la communauté, et au survol les étoiles, « Demander », Ma liste à
//! l'arrivée, J'aime et « Ne plus me proposer » ; le clic ouvre la page du titre chez l'extension.
//! Sans page connue (l'extension ne sait pas le montrer, ou son état n'est pas lisible), la carte
//! ne promet rien : ni survol, ni clic, et sa ligne dit « indisponible ».
use std::rc::Rc;

use gpui::{AnyElement, App, ClickEvent, SharedString, Window};
use tentacle_client::{ExternalCardVariant, RecoCard};
use tentacle_gpui_kit::cards::tray::Click;

use crate::titles::card::{ExternalCard, external_card};
use crate::titles::preview::{PreviewArgs, with_preview};
use crate::titles::{request, store};

/// « Ne plus me proposer » d'une page qui sait le faire (la clé de reco du titre).
pub(crate) type Dismiss = Rc<dyn Fn(String, &mut App)>;

/// La carte d'un titre absent de la rangée `row`.
pub(crate) fn absent_card(
    row: &str,
    card: &RecoCard,
    width: f32,
    dismiss: Option<&Dismiss>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let key = card.key.as_str();
    let state = store::state(key, cx).cloned();
    let href = state
        .as_ref()
        .and_then(|state| state.page.as_ref())
        .map(|page| page.href.clone());
    let offer = state.as_ref().and_then(|state| state.request.clone());
    let click = offer.as_ref().map(|offer| request::store_click(key, offer.clone()));
    // « Ne plus me proposer » : sur la carte, et dans la mini-carte de l'aperçu.
    let dismiss_mini = dismiss.map(|dismiss| {
        let (dismiss, key) = (dismiss.clone(), key.to_owned());
        Rc::new(move |cx: &mut App| dismiss(key.clone(), cx)) as crate::titles::preview::Dismiss
    });
    let dismiss = dismiss.map(|dismiss| {
        let (dismiss, key) = (dismiss.clone(), key.to_owned());
        Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            dismiss(key.clone(), cx);
        }) as Click
    });
    let year = card.year.map(|year| format!("{}", year as i64));
    let id = SharedString::from(format!("reco.{row}.{key}"));
    let tile = ExternalCard {
        id: id.clone(),
        title: &card.title,
        subtitle: year.as_deref(),
        image_url: card.poster_url.as_deref(),
        href: href.as_deref(),
        badge: state.as_ref().and_then(|state| state.badge.as_ref()),
        request: offer.as_ref().zip(click),
        key: Some(key),
        variant: ExternalCardVariant::Reco,
        rating: card.vote_average,
        dismiss,
        width,
    };
    let tile = external_card(tile, window, cx);
    // L'aperçu de la bande-annonce, seulement pour une carte qui mène quelque part (`disabled: !openable`).
    let Some(href) = href else {
        return tile;
    };
    let args = PreviewArgs {
        id: &id,
        key,
        name: &card.title,
        still: card.poster_url.clone(),
        year,
        width,
        href,
        offer,
        dismiss: dismiss_mini,
    };
    with_preview(tile, args, cx)
}
