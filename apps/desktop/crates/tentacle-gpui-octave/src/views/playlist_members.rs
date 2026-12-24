//! Les PERSONNES d'une playlist partagée entre comptes — `playlists/members/PlaylistMembersDialog.tsx` (capacité
//! `music.playlistMembers`) : le propriétaire y donne la playlist à un compte du serveur avec un droit (Lire · Lire et
//! ajouter · Lire, ajouter et retirer), le change, le retire ; un membre y voit qui y a accès et peut la QUITTER.
//! Le serveur décide de tout : la boîte ne montre que ce qu'il rend (`playlistMembers`, `setPlaylistMember`,
//! `removePlaylistMember`, `leavePlaylist`, `playlistMemberCandidates`). Le rendu : `playlist_members_view.rs`.

use gpui::{App, AppContext, Context};
use serde_json::Value;
use tentacle_client::MusicCall;
use tentacle_gpui_kit::components::{self, ConfirmSpec, modal};
use tentacle_gpui_kit::{engine, route, t};

use crate::data::models::Playlist;
use crate::data::{music, playlist_add};
use crate::paths;

/// Les droits, dans l'ordre du choix (`MUSIC_PLAYLIST_MEMBER_RIGHTS`).
pub(super) const RIGHTS: [&str; 3] = ["read", "add", "remove"];

pub struct PlaylistMembers {
    pub(super) playlist: Playlist,
    /// `MusicPlaylistSharing` (`role`, `owner`, `members`) ; `None` : pas encore lu.
    pub(super) sharing: Option<Value>,
    pub(super) unreadable: bool,
    /// Les comptes à qui la donner (le propriétaire seulement).
    pub(super) candidates: Option<Vec<Value>>,
    /// Le droit de la prochaine personne ajoutée (« Lire et ajouter » d'abord).
    pub(super) new_right: &'static str,
    pub(super) busy: bool,
    pub(super) failed: bool,
}

pub fn open(playlist: Playlist, cx: &mut App) {
    modal::open(cx, 520.0, move |_, cx| {
        cx.new(|cx| PlaylistMembers::new(playlist, cx)).into()
    });
}

impl PlaylistMembers {
    fn new(playlist: Playlist, cx: &mut Context<Self>) -> Self {
        let view = Self {
            playlist,
            sharing: None,
            unreadable: false,
            candidates: None,
            new_right: "add",
            busy: false,
            failed: false,
        };
        let id = view.playlist.jellyfin_id.clone();
        view.call(MusicCall::PlaylistMembers { id }, cx);
        view
    }

    pub(super) fn owner(&self) -> bool {
        self.sharing.as_ref().is_some_and(|sharing| sharing["role"] == "owner")
    }

    /// Un appel dont la réponse est le partage tel qu'il est maintenant.
    pub(super) fn call(&self, call: MusicCall, cx: &mut Context<Self>) {
        let write = !matches!(call, MusicCall::PlaylistMembers { .. });
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let told = music::music(&client, call).await;
            view.update(cx, |view, cx| {
                view.busy = false;
                match told {
                    Ok(sharing) => {
                        view.sharing = Some(sharing);
                        view.failed = false;
                        if write {
                            playlist_add::notify_changed(cx);
                        }
                    }
                    Err(_) if write => view.failed = true,
                    Err(_) => view.unreadable = true,
                }
                if view.owner() && view.candidates.is_none() {
                    view.load_candidates(cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn load_candidates(&mut self, cx: &mut Context<Self>) {
        self.candidates = Some(Vec::new());
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let told = music::music(&client, MusicCall::PlaylistMemberCandidates).await;
            view.update(cx, |view, cx| {
                view.candidates = Some(told.ok().and_then(|list| list.as_array().cloned()).unwrap_or_default());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn set_right(&mut self, user_id: String, right: &'static str, cx: &mut Context<Self>) {
        self.busy = true;
        let id = self.playlist.jellyfin_id.clone();
        self.call(
            MusicCall::SetPlaylistMember {
                id,
                user_id,
                right: right.to_owned(),
            },
            cx,
        );
        cx.notify();
    }

    pub(super) fn remove(&mut self, user_id: String, cx: &mut Context<Self>) {
        self.busy = true;
        let id = self.playlist.jellyfin_id.clone();
        self.call(MusicCall::RemovePlaylistMember { id, user_id }, cx);
        cx.notify();
    }
}

/// « Quitter la playlist » (`LeavePlaylistConfirm`) : confirmé, la playlist disparaît des siennes ; on revient aux
/// playlists. `owner` : son nom, s'il est connu.
pub fn confirm_leave(playlist: Playlist, owner: Option<String>, cx: &mut App) {
    let owner = owner
        .or_else(|| {
            playlist
                .sharing
                .as_ref()
                .and_then(|sharing| sharing["owner"]["name"].as_str().map(str::to_owned))
        })
        .unwrap_or_default();
    let (id, name) = (playlist.jellyfin_id.clone(), playlist.name.clone());
    components::confirm_dialog(
        cx,
        ConfirmSpec {
            title: t!("musicPlaylistMembers:leaveTitle", name = name).into(),
            message: t!("musicPlaylistMembers:leaveMessage", owner = owner).into(),
            confirm: t!("musicPlaylistMembers:leaveConfirm").into(),
            cancel: t!("musicPlaylistMembers:cancel").into(),
            danger: true,
        },
        move |dialog, _, cx| {
            let _ = dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx));
            let (dialog, id) = (dialog.clone(), id.clone());
            let client = engine::client(cx);
            cx.spawn(async move |cx| {
                let done = music::music(&client, MusicCall::LeavePlaylist { id }).await.is_ok();
                cx.update(|cx| {
                    if done {
                        modal::close(cx);
                        playlist_add::notify_changed(cx);
                        engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
                        route::navigate(paths::PLAYLISTS, cx);
                    } else {
                        let _ = dialog.update(cx, |dialog, cx| dialog.set_pending(false, cx));
                        components::toast::failed(cx, t!("musicPlaylistMembers:failed"));
                    }
                });
            })
            .detach();
        },
    );
}
