//! LES GESTES D'UNE LIGNE D'ÉPISODE, toujours visibles : garder hors ligne (ou retirer de l'appareil,
//! confirmé), puis « vu » — tenu par l'appareil hors ligne, rejoué au serveur au retour (J-5).
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::FicheCard;
use tentacle_gpui_kit::components::IconButton;
use tentacle_gpui_kit::{Icon, i18n};

use super::{MediaPage, state};

/// `kept` : le fichier gardé de l'épisode ; `in_flight` : il est en route.
pub fn gestures(
    page: &MediaPage,
    episode: &FicheCard,
    (kept, in_flight): (Option<i64>, bool),
    cx: &mut Context<MediaPage>,
) -> Div {
    let (id, name) = (episode.id.clone(), episode.name.clone());
    let keep = kept.is_none() && !in_flight && page.offline_shown(cx) && !state::offline(cx);
    let button = |kind: &str, glyph: Icon, title: &str| {
        IconButton::new(SharedString::from(format!("detail.episode-{kind}.{id}")), glyph).title(i18n::tr(title))
    };
    let device = match kept {
        Some(file_id) => {
            let (id, name) = (id.clone(), name.clone());
            Some(
                button("remove", Icon::Trash, "offline:remove").on_click(cx.listener(move |page, _, _, cx| {
                    // Le clic du bouton n'est pas celui de la ligne : il ne lance pas la lecture.
                    cx.stop_propagation();
                    page.remove_from_device(vec![(id.clone(), file_id)], Some(name.clone()), cx);
                })),
            )
        }
        None => keep.then(|| {
            let data = keep_data(page, episode);
            button("keep", Icon::DownloadSimple, "downloads:episodeDownload").on_click(move |_, _, cx| {
                cx.stop_propagation();
                if let Ok(action) = cx.build_action("offline::KeepOffline", Some(data.clone())) {
                    cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
                }
            })
        }),
    };
    let played = episode.watched;
    let (glyph, label) = if played {
        (Icon::CheckCircleFill, "cards:markUnwatched")
    } else {
        (Icon::CheckCircle, "cards:markWatched")
    };
    let watched = button("watched", glyph, label)
        .on(played)
        .on_click(cx.listener(move |page, _, _, cx| {
            cx.stop_propagation();
            page.set_played(id.clone(), !played, cx);
        }));
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.0))
        .children(device)
        .child(watched)
}

/// Ce que la feuille du hors ligne demande d'un épisode : lui, sa série, sa saison.
fn keep_data(page: &MediaPage, episode: &FicheCard) -> serde_json::Value {
    let view = page.view.get();
    let series = view.map(|view| view.series_name.clone().unwrap_or_else(|| view.name.clone()));
    let series_id = view.map(|view| view.series_id.clone().unwrap_or_else(|| view.id.clone()));
    let season = page.open_season_card();
    let title = match &series {
        Some(series) => format!("{series} — {}", episode.name),
        None => episode.name.clone(),
    };
    serde_json::json!({
        "item_id": episode.id, "title": title, "episode": true,
        "series_id": series_id, "season_id": page.seasons.open_season_id(),
        "season_number": season.and_then(|season| season.index_number), "series_name": series,
    })
}
