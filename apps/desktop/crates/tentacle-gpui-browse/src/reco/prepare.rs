//! D'AVANCE : la ligne « Pour vous » visée dans la colonne, la page se demande — et, dès qu'elle répond, la
//! carte et le décor du titre à la une. Au clic, la scène est entière à la première image.
use gpui::App;
use tentacle_client::{CardModel, RecoPageView};
use tentacle_gpui_kit::{engine, images};

use super::{FRESH, card_key, page_key, reco_view};

pub(crate) fn prepare(cx: &mut App) {
    engine::prefetch_then(cx, page_key(), FRESH, reco_view, |view: &RecoPageView, cx| {
        let Some(first) = view.spotlight.as_ref().and_then(|spotlight| spotlight.choices.first()) else {
            return;
        };
        if let Some(url) = &first.backdrop_url {
            images::fetch_ahead(url.clone(), cx);
        }
        if let Some(id) = first.jellyfin_item_id.clone()
            && engine::recall::<CardModel>(&card_key(&id)).is_none()
        {
            let key = card_key(&id);
            engine::prefetch(cx, key, FRESH, move |client| crate::ask::card_of(client, id));
        }
    });
}
