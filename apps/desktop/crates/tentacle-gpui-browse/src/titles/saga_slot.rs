//! UN VOLET ABSENT de la saga d'une fiche — la page est à la fiche, le dessin est ici : fourni par l'emplacement
//! `SAGA_ABSENT_SLOT` du kit (`view_slot`), sans que l'une dépende de l'autre. C'est la carte des titres hors
//! bibliothèque (`card.rs`) : elle s'ouvre dans la rangée de la saga comme celles de la bibliothèque.
use gpui::{App, IntoElement, SharedString};
use tentacle_client::{ExternalCardVariant, ExternalSearchItem, title_key, title_media_type};
use tentacle_gpui_kit::view_slot;

use super::card::{AbsentTitle, absent_card};
use super::store;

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
        let title = AbsentTitle {
            // La même clé que celle que la saga cherche parmi les cartes ouvertes (`cards::open::turn::opened`).
            id: SharedString::from(format!("detail-saga.absent.{}", item.id)),
            name: &item.title,
            series: false,
            year: item.year,
            subtitle: item.subtitle.as_deref(),
            poster: item.image_url.as_deref(),
            vote: None,
            key: key.as_deref(),
            href: Some(&item.href),
            badge: item.badge.as_ref(),
            variant: ExternalCardVariant::Poster,
            dismiss: None,
            width: *width,
            in_rail: true,
            unrolls: false,
        };
        Some(absent_card(title, window, cx).into_any_element())
    });
}
