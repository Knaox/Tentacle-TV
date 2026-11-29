//! UN VOLET ABSENT de la saga d'une fiche (`SagaColumn` › `ExternalResultCard`) — la page est à la
//! fiche, le dessin est ici : fourni par l'emplacement `SAGA_ABSENT_SLOT` du kit (`view_slot`), sans
//! que l'une dépende de l'autre. La carte des titres hors bibliothèque, variante affiche : son
//! état et son offre lus à l'extension (`store`), « Demander » si elle déclare `titles`, le clic
//! vers la page du titre chez elle.
use gpui::{App, SharedString};
use tentacle_client::{ExternalCardVariant, ExternalSearchItem, title_key, title_media_type};
use tentacle_gpui_kit::view_slot;

use super::card::{ExternalCard, external_card};
use super::preview::{PreviewArgs, with_preview};
use super::{request, store};

/// L'emplacement : ce que la saga d'une fiche demande (`tentacle-gpui-detail`).
pub const SAGA_ABSENT_SLOT: &str = "sagaAbsentCard";

/// Les arguments de l'emplacement — le MÊME type des deux côtés : le volet, la largeur d'une carte.
pub type SagaAbsentArgs = (ExternalSearchItem, f32);

pub fn install(cx: &mut App) {
    view_slot::provide(cx, SAGA_ABSENT_SLOT, |(item, width): &SagaAbsentArgs, window, cx| {
        let key = item
            .tmdb_id
            .map(|id| title_key(title_media_type(item.kind.as_str()), id));
        if let Some(key) = &key {
            store::want([key.clone()], cx);
        }
        let state = key.as_deref().and_then(|key| store::state(key, cx)).cloned();
        let offer = state.as_ref().and_then(|state| state.request.clone());
        let click = key
            .as_deref()
            .zip(offer.clone())
            .map(|(key, offer)| request::store_click(key, offer));
        let id = SharedString::from(format!("detail-saga.absent.{}", item.id));
        let card = ExternalCard {
            id: id.clone(),
            title: &item.title,
            subtitle: item.subtitle.as_deref(),
            image_url: item.image_url.as_deref(),
            href: Some(&item.href),
            badge: state
                .as_ref()
                .and_then(|state| state.badge.as_ref())
                .or(item.badge.as_ref()),
            request: offer.as_ref().zip(click),
            key: key.as_deref(),
            variant: ExternalCardVariant::Poster,
            rating: None,
            dismiss: None,
            width: *width,
        };
        let card = external_card(card, window, cx);
        // L'aperçu de la bande-annonce, par l'identité TMDB du volet.
        let Some(key) = key else {
            return Some(card);
        };
        let args = PreviewArgs {
            id: &id,
            key: &key,
            name: &item.title,
            still: item.image_url.clone(),
            year: item.year.map(|year| format!("{year:.0}")),
            width: *width,
            href: item.href.clone(),
            offer,
            dismiss: None,
        };
        Some(with_preview(card, args, cx))
    });
}
