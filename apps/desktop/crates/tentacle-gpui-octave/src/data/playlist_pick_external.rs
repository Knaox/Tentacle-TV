//! L'ajout d'un titre de l'EXTENSION de musique à une playlist (`playlistAdd`), sorti de `playlist_pick.rs` (300
//! lignes) : la même question des doublons, le même avis, et `accepted` joué seulement sur une réponse acceptée
//! (`enrich::accepted_by`).

use gpui::App;
use tentacle_gpui_kit::components::{self, ConfirmSpec};
use tentacle_gpui_kit::{engine, t};

use super::models::{Playlist, Track};
use super::playlist_pick::{OnChange, place};

/// Un titre de l'EXTENSION de musique ajouté à une playlist (`playlistAdd`) : il y paraît « en attente », à sa place
/// (`mergePlaylist`), jusqu'à son arrivée dans la bibliothèque ; l'avis le dit, un refus aussi. Déjà dans la playlist
/// (une entrée ou une attente, M-19) : la même question qu'un titre de la bibliothèque, `duplicate` s'il est confirmé.
pub(super) fn add_external(track: &Track, playlist: &Playlist, first: bool, accepted: Option<OnChange>, cx: &mut App) {
    let Some(external) = track
        .raw
        .pointer("/external/id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
    else {
        return;
    };
    // En tête (« En tête », ou un serveur qui date l'ajout), sinon à la fin.
    let position = if first || place(playlist, cx).is_some() {
        0.0
    } else {
        playlist.track_count.unwrap_or(0.0)
    };
    let (client, playlist, track) = (engine::client(cx), playlist.clone(), track.clone());
    cx.spawn(async move |cx| {
        let already = super::bulk_add::external_duplicate(&client, &playlist.jellyfin_id, &track).await;
        cx.update(|cx| {
            if !already {
                send_external(external, playlist, position, false, accepted, cx);
                return;
            }
            let message = t!(
                "music:playlist.duplicateMessage",
                title = track.title.clone(),
                name = playlist.name.clone()
            );
            components::confirm_dialog(
                cx,
                ConfirmSpec {
                    title: t!("music:playlist.duplicateTitle").into(),
                    message: message.into(),
                    confirm: t!("music:playlist.duplicateConfirm").into(),
                    cancel: t!("music:playlist.duplicateCancel").into(),
                    danger: false,
                },
                move |_, _, cx| {
                    components::modal::close(cx);
                    send_external(external.clone(), playlist.clone(), position, true, accepted.clone(), cx);
                },
            );
        });
    })
    .detach();
}

fn send_external(
    external: String,
    playlist: Playlist,
    position: f64,
    duplicate: bool,
    accepted: Option<OnChange>,
    cx: &mut App,
) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let call = serde_json::json!({ "type": "extension", "call": "playlistAdd", "externalId": external,
            "playlistId": playlist.jellyfin_id, "position": position, "duplicate": duplicate });
        let told = super::door::ask(&client, call).await.unwrap_or_default();
        cx.update(|cx| {
            if !super::enrich::accepted_by(&told) {
                components::toast::failed(cx, t!("music:common.error"));
                return;
            }
            if let Some(accepted) = accepted.clone() {
                accepted(cx);
            }
            let said = if told["state"] == "pending" {
                "music:playlist.addedPending"
            } else {
                "music:playlist.added"
            };
            components::toast::show(cx, t!(said, name = playlist.name.clone()));
            engine::invalidate(cx, &engine::QueryKey::new("octave.playlist", &playlist.jellyfin_id));
            super::playlist_add::notify_changed(cx);
            // Un titre de l'extension ajouté à une playlist GARDÉE se garde aussi (K-4) : relue avec ses attentes.
            super::offline_sync::playlist_changed(&playlist.jellyfin_id, cx);
        });
    })
    .detach();
}
