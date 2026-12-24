//! Les gestes qui GÈRENT une playlist (`usePlaylistManageGestures` d'api-client, `usePlaylistManagement` du
//! web) : modifier ses détails, la dupliquer, la supprimer. Le serveur fait foi (il refuse une playlist que le
//! compte ne peut pas modifier) ; un avis dit la fin. Supprimer ne supprime que l'OBJET playlist Jellyfin
//! (règle de Damien), et la page de la playlist supprimée ramène à « Playlists » ; sur l'appareil, seule part
//! la copie gardée à cause de cette playlist (`offlineRelease.ts`).

use gpui::App;
use serde_json::Value;
use tentacle_client::MusicCall;
use tentacle_gpui_kit::{components, engine, route, t};

use super::music;
use crate::paths;

/// La longueur d'un nom (`NAME_MAX` de `PlaylistDetailsDialog`).
pub const NAME_MAX: usize = 200;
/// La longueur d'une description (`DESCRIPTION_MAX`).
pub const DESCRIPTION_MAX: usize = 1000;

/// Ce qui part au serveur (`detailsChange`) : seulement ce qui a changé ; `None` si rien, ou un nom vide.
pub fn details_change(
    before: (&str, &str),
    after: (&str, &str),
    with_description: bool,
) -> Option<(Option<String>, Option<String>)> {
    let name = after.0.trim();
    if name.is_empty() {
        return None;
    }
    let description = after.1.trim();
    let name = (name != before.0).then(|| name.to_owned());
    let description = (with_description && description != before.1.trim()).then(|| description.to_owned());
    (name.is_some() || description.is_some()).then_some((name, description))
}

/// Les listes d'Octave qui montrent cette playlist (rail, page « Playlists », sa page, l'accueil).
fn invalidate(cx: &mut App, id: &str) {
    engine::invalidate(cx, &engine::QueryKey::new("octave.playlist", &id.to_owned()));
    engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
    engine::invalidate(cx, &engine::QueryKey::new("octave.home", &()));
    // Les vues ouvertes (la playlist, la page « Playlists », le rail) se relisent.
    super::playlist_add::notify_changed(cx);
}

/// « Enregistrer » des détails ; `done(true)` : la boîte se referme.
pub fn save_details(
    id: String,
    change: (Option<String>, Option<String>),
    done: impl FnOnce(bool, &mut App) + 'static,
    cx: &mut App,
) {
    let call = MusicCall::UpdatePlaylist {
        id: id.clone(),
        name: change.0,
        description: change.1,
    };
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let told = music::music(&client, call).await;
        cx.update(|cx| match told {
            Ok(detail) => {
                invalidate(cx, &id);
                let name = detail
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                components::toast::show(cx, t!("music:playlistManage.saved", name = name));
                done(true, cx);
            }
            Err(_) => {
                components::toast::failed(cx, t!("music:refusal.failed"));
                done(false, cx);
            }
        });
    })
    .detach();
}

/// « Supprimer » (confirmé par la vue) ; `done(true)` : la boîte se referme.
pub fn delete(id: String, name: String, done: impl FnOnce(bool, &mut App) + 'static, cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let told = music::music(&client, MusicCall::DeletePlaylist { id: id.clone() }).await;
        cx.update(|cx| match told {
            Ok(_) => {
                invalidate(cx, &id);
                // La page de la playlist supprimée n'a plus rien à montrer : retour à « Playlists ».
                if route::current(cx).path == paths::playlist(&id) {
                    route::replace(paths::PLAYLISTS, cx);
                }
                super::offline_release::release_playlist(&id, cx);
                components::toast::show(cx, t!("music:playlistManage.deleted", name = name));
                done(true, cx);
            }
            Err(_) => {
                components::toast::failed(cx, t!("music:refusal.failed"));
                done(false, cx);
            }
        });
    })
    .detach();
}

/// « Dupliquer » : une playlist NEUVE du compte, « <nom> (copie) », les titres de la bibliothèque dans le même
/// ordre (composé par le moteur) ; l'avis le dit, la page reste où elle est.
pub fn duplicate(id: String, name: String, cx: &mut App) {
    let copy: String = t!("music:playlistManage.copyName", name = name)
        .chars()
        .take(NAME_MAX)
        .collect();
    let call = MusicCall::DuplicatePlaylist { id, name: copy.clone() };
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let told = music::music(&client, call).await;
        cx.update(|cx| match told {
            Ok(_) => {
                engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
                super::playlist_add::notify_changed(cx);
                components::toast::show(cx, t!("music:playlistManage.duplicated", name = copy));
            }
            Err(_) => components::toast::failed(cx, t!("music:refusal.failed")),
        });
    })
    .detach();
}

/// Où entrent les nouveaux titres de la playlist (`music.newTracksPlace`, vague 4L) : « top » | « bottom ».
pub fn set_new_tracks(id: String, place: &'static str, cx: &mut App) {
    let client = engine::client(cx);
    let call = MusicCall::SetPlaylistNewTracks {
        id: id.clone(),
        place: place.to_owned(),
    };
    cx.spawn(async move |cx| {
        let told = music::music(&client, call).await;
        cx.update(|cx| match told {
            Ok(_) => invalidate(cx, &id),
            Err(_) => components::toast::failed(cx, t!("music:refusal.failed")),
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::details_change;

    #[test]
    fn only_what_changed_leaves_and_an_empty_name_never() {
        assert_eq!(details_change(("A", ""), ("A", ""), true), None);
        assert_eq!(details_change(("A", ""), ("  ", "x"), true), None);
        assert_eq!(
            details_change(("A", ""), (" B ", ""), true),
            Some((Some("B".to_owned()), None))
        );
        assert_eq!(
            details_change(("A", "d"), ("A", " e "), true),
            Some((None, Some("e".to_owned())))
        );
        // Sans description gardée par le serveur, elle ne part jamais.
        assert_eq!(details_change(("A", "d"), ("A", "e"), false), None);
    }
}
