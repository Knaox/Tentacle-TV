//! Les gestes du CHOIX d'une playlist pour un titre (`usePlaylistGestures` d'api-client) : y ajouter — à
//! sa place (en tête quand le serveur date l'ajout, `octave.addOnTop`, sur une playlist non partagée ; sinon
//! à la fin) ou « En tête » (position 0) —, après avoir demandé si le titre y est DÉJÀ (« Déjà dans la
//! playlist — l'ajouter quand même ? », `askDuplicate` ; « déjà » : la règle « même morceau » du moteur,
//! `bulk_add.rs`) ; en créer une avec le titre dedans (« Nouvelle
//! playlist… ») ; l'en retirer (« Retirer d'une playlist »). Un avis dit la fin.

use gpui::App;
use tentacle_client::MusicCall;
use tentacle_gpui_kit::components::{self, ConfirmSpec};
use tentacle_gpui_kit::{engine, t};

use super::models::{Playlist, Track};
use super::music;

fn refresh(cx: &mut App, id: &str) {
    engine::invalidate(cx, &engine::QueryKey::new("octave.playlist", &id.to_owned()));
    engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
}

/// Le geste « Changer » de l'avis d'un ajout rapide (`QuickAddButton` : choisir une autre playlist).
pub type OnChange = std::rc::Rc<dyn Fn(&mut App)>;

fn insert(items: Vec<String>, playlist: Playlist, position: Option<f64>, cx: &mut App) {
    insert_with(items, playlist, position, None, cx);
}

/// `position` : `Some(-1)` = « En tête », imposé au-dessus du réglage de la playlist (`place`, vague 4L).
fn insert_with(items: Vec<String>, playlist: Playlist, position: Option<f64>, change: Option<OnChange>, cx: &mut App) {
    let count = items.len();
    let first = position == Some(FIRST);
    let call = MusicCall::InsertEntries {
        id: playlist.jellyfin_id.clone(),
        item_ids: items,
        position: if first { Some(0.0) } else { position },
        place: first.then(|| "top".to_owned()),
    };
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let done = music::music(&client, call).await.is_ok();
        cx.update(|cx| {
            if done {
                // La cible du « + » rapide (`rememberPlaylist`).
                tentacle_gpui_kit::device::set(
                    crate::components::quick_add::LAST_PLAYLIST_KEY,
                    &playlist.jellyfin_id,
                    cx,
                );
                refresh(cx, &playlist.jellyfin_id);
                super::playlist_add::notify_changed(cx);
                super::offline_sync::playlist_changed(&playlist.jellyfin_id, cx);
                let said = if count == 1 {
                    t!("music:playlist.added", name = playlist.name.clone())
                } else {
                    t!("music:selection.added", count = count, name = playlist.name.clone())
                };
                match change.clone() {
                    Some(change) => {
                        components::toast::show_with_action(cx, said, t!("music:playlist.change"), move |cx| change(cx))
                    }
                    None => components::toast::show(cx, said),
                }
            } else {
                components::toast::show(cx, t!("music:common.error"));
            }
        });
    })
    .detach();
}

/// « En tête » d'un menu : la tête IMPOSÉE (jamais le réglage « nouveaux titres en bas » de la playlist).
const FIRST: f64 = -1.0;

/// La place d'un ajout : en tête quand le serveur date l'ajout (`addPlace`), hors partage et hors playlist réglée
/// « nouveaux titres en bas » (`music.newTracksPlace` : le serveur l'applique aussi) ; sinon à la fin.
fn place(playlist: &Playlist, cx: &App) -> Option<f64> {
    (super::playlist_add::adds_on_top(cx)
        && !playlist.shared()
        && playlist.new_tracks != Some(super::playlist_models::NewTracks::Bottom))
    .then_some(0.0)
}

/// Ajoute ce titre ; `first` : « En tête ». Déjà dedans : la question d'abord.
pub fn add_to(track: &Track, playlist: &Playlist, first: bool, cx: &mut App) {
    add_to_with(track, playlist, first, None, cx);
}

/// La même chose ; `change` : l'avis offre « Changer » (l'ajout rapide du « + »).
pub fn add_to_with(track: &Track, playlist: &Playlist, first: bool, change: Option<OnChange>, cx: &mut App) {
    let Some(item) = track.jellyfin_id.clone() else {
        add_external(track, playlist, first, cx);
        return;
    };
    let position = if first { Some(FIRST) } else { place(playlist, cx) };
    let (client, playlist, title, track) = (engine::client(cx), playlist.clone(), track.title.clone(), track.clone());
    cx.spawn(async move |cx| {
        let already = super::bulk_add::plan(&client, &playlist.jellyfin_id, &[track])
            .await
            .duplicates()
            > 0;
        cx.update(|cx| {
            if !already {
                insert_with(vec![item], playlist, position, change, cx);
                return;
            }
            components::confirm_dialog(
                cx,
                ConfirmSpec {
                    title: t!("music:playlist.duplicateTitle").into(),
                    message: t!(
                        "music:playlist.duplicateMessage",
                        title = title.clone(),
                        name = playlist.name.clone()
                    )
                    .into(),
                    confirm: t!("music:playlist.duplicateConfirm").into(),
                    cancel: t!("music:playlist.duplicateCancel").into(),
                    danger: false,
                },
                move |_, _, cx| {
                    components::modal::close(cx);
                    insert_with(vec![item.clone()], playlist.clone(), position, change.clone(), cx);
                },
            );
        });
    })
    .detach();
}

/// Un titre de l'EXTENSION de musique ajouté à une playlist (`playlistAdd`) : il y paraît « en attente », à sa place
/// (`mergePlaylist`), jusqu'à son arrivée dans la bibliothèque ; l'avis le dit, un refus aussi. Déjà dans la playlist
/// (une entrée ou une attente, M-19) : la même question qu'un titre de la bibliothèque, `duplicate` s'il est confirmé.
fn add_external(track: &Track, playlist: &Playlist, first: bool, cx: &mut App) {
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
                send_external(external, playlist, position, false, cx);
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
                    send_external(external.clone(), playlist.clone(), position, true, cx);
                },
            );
        });
    })
    .detach();
}

fn send_external(external: String, playlist: Playlist, position: f64, duplicate: bool, cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let call = serde_json::json!({ "type": "extension", "call": "playlistAdd", "externalId": external,
            "playlistId": playlist.jellyfin_id, "position": position, "duplicate": duplicate });
        let told = super::door::ask(&client, call).await.unwrap_or_default();
        cx.update(|cx| {
            if told["ok"] != true {
                components::toast::show(cx, t!("music:common.error"));
                return;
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

/// Tous ces titres (« Ajouter tous les titres à une playlist », une sélection) : sans doublon, aussitôt, dans
/// l'ordre ; tous doublons, la question ; quelques-uns, le choix — tout (les nouveaux puis les doublons,
/// `tracksToAdd`), sans les doublons, ou rien (`duplicate_many`).
pub fn add_many_to(tracks: &[Track], playlist: &Playlist, cx: &mut App) {
    if tracks.iter().all(|track| track.jellyfin_id.is_none()) {
        return;
    }
    let position = place(playlist, cx);
    let (client, playlist, tracks) = (engine::client(cx), playlist.clone(), tracks.to_vec());
    cx.spawn(async move |cx| {
        let plan = super::bulk_add::plan(&client, &playlist.jellyfin_id, &tracks).await;
        cx.update(|cx| {
            if plan.duplicates() == 0 {
                insert(plan.all, playlist, position, cx);
            } else {
                crate::views::duplicate_many::ask(plan.all, plan.fresh, playlist, position, cx);
            }
        });
    })
    .detach();
}

/// Ce que la question des doublons groupés décide (tout, ou sans les doublons).
pub fn insert_chosen(items: Vec<String>, playlist: Playlist, position: Option<f64>, cx: &mut App) {
    if !items.is_empty() {
        insert(items, playlist, position, cx);
    }
}

/// « Nouvelle playlist… » : la playlist naît avec le(s) titre(s) dedans ; `done(true)` : la boîte se referme.
pub fn create_and_add(tracks: &[Track], name: String, done: impl FnOnce(bool, &mut App) + 'static, cx: &mut App) {
    let name: String = name.trim().chars().take(200).collect();
    if name.is_empty() {
        return;
    }
    let call = MusicCall::CreatePlaylist {
        name,
        item_ids: tracks.iter().filter_map(|track| track.jellyfin_id.clone()).collect(),
    };
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let created = music::music(&client, call).await.ok();
        cx.update(|cx| match created {
            Some(created) => {
                let name = created.get("name").and_then(|name| name.as_str()).unwrap_or_default();
                engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
                super::playlist_add::notify_changed(cx);
                components::toast::show(cx, t!("music:playlist.added", name = name));
                done(true, cx);
            }
            None => {
                components::toast::show(cx, t!("music:refusal.failed"));
                done(false, cx);
            }
        });
    })
    .detach();
}

/// « Retirer d'une playlist » : l'entrée de ce titre part ; s'il n'y est pas, l'avis le dit.
pub fn remove_from(track: &Track, playlist: &Playlist, cx: &mut App) {
    let Some(item) = track.jellyfin_id.clone() else { return };
    let (client, playlist, title) = (engine::client(cx), playlist.clone(), track.title.clone());
    cx.spawn(async move |cx| {
        let detail = music::playlist(client, playlist.jellyfin_id.clone()).await.ok();
        let entry = detail.and_then(|detail| {
            detail
                .entries
                .into_iter()
                .find(|entry| entry.track.jellyfin_id.as_deref() == Some(item.as_str()))
                .map(|entry| entry.entry_id)
        });
        cx.update(|cx| match entry {
            Some(entry) => super::playlist_add::remove(&playlist.jellyfin_id, &entry, playlist.name.clone(), cx),
            None => components::toast::show(
                cx,
                t!("music:playlist.notIn", title = title, name = playlist.name.clone()),
            ),
        });
    })
    .detach();
}
