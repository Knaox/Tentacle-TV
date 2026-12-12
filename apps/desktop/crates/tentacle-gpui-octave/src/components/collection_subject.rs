//! Ce sur quoi porte le menu d'une collection — un album, un artiste ou une playlist de la bibliothèque
//! (`MusicShelfSubject`) : sa rubrique, son contexte pour la règle du moteur (`collectionActions`), le libellé
//! et l'icône de chaque action (`COLLECTION_ACTION_LABELS`) et les gestes qu'elles font.

use gpui::App;
use serde_json::{Value, json};
use tentacle_gpui_kit::components::{self, ConfirmSpec};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;

use super::cards::CardItem;
use crate::data::models::Playlist;
use crate::data::{playlist_manage, shelves};

#[derive(Clone)]
pub enum Subject {
    Album { id: String, name: String },
    Artist { id: String, name: String },
    Playlist(Playlist),
}

impl Subject {
    /// Le sujet d'une carte : un album ou un artiste de la bibliothèque, une playlist ; rien pour un mix.
    pub fn of_card(item: &CardItem) -> Option<Self> {
        match item {
            CardItem::Album(album) => album.jellyfin_id.clone().map(|id| Self::Album {
                id,
                name: album.title.clone(),
            }),
            CardItem::Artist(artist) => artist.jellyfin_id.clone().map(|id| Self::Artist {
                id,
                name: artist.name.clone(),
            }),
            CardItem::Playlist(playlist) => Some(Self::Playlist(playlist.clone())),
            CardItem::Mix(_) => None,
        }
    }

    pub fn section(&self) -> &'static str {
        match self {
            Self::Album { .. } => "albums",
            Self::Artist { .. } => "artists",
            Self::Playlist(_) => "playlists",
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Self::Album { id, .. } | Self::Artist { id, .. } => id,
            Self::Playlist(playlist) => &playlist.jellyfin_id,
        }
    }

    pub fn name(&self) -> String {
        match self {
            Self::Album { name, .. } | Self::Artist { name, .. } => name.clone(),
            Self::Playlist(playlist) => playlist.name.clone(),
        }
    }

    /// Le nom du bouton « … ».
    pub fn label(&self) -> String {
        match self {
            Self::Playlist(playlist) => t!("music:playlistManage.more", name = playlist.name.clone()),
            other => t!("musicFavorites:more", name = other.name()),
        }
    }

    /// Le contexte de la règle (`useCollectionMenu`) ; `None` : le menu n'a rien à offrir
    /// (`useCollectionMenuShown` : le favori gardé par le serveur, ou une playlist modifiable).
    pub fn context(&self, cx: &mut App) -> Option<Value> {
        let favorite = shelves::favorite(self.section(), self.id(), cx);
        let (kind, playlist) = match self {
            Self::Album { .. } => ("album", None),
            Self::Artist { .. } => ("artist", None),
            Self::Playlist(playlist) => ("playlist", Some(playlist)),
        };
        let editable = playlist.is_some_and(|playlist| playlist.editable);
        if favorite.is_none() && !editable {
            return None;
        }
        let mut context = json!({ "kind": kind, "favorite": favorite, "canFavorite": favorite.is_some(),
            "ordered": false, "atTop": true, "canReorder": false });
        if let Some(playlist) = playlist {
            let share_link = crate::data::playlist_sharing::share_link(cx);
            let share_with = crate::data::playlist_sharing::members(cx);
            context["playlist"] = json!({ "editable": playlist.editable, "isMember": playlist.member(),
                "canShareWith": share_with, "canShareLink": share_link });
            // Où entrent ses nouveaux titres : ma playlist, non partagée, serveur qui le sait (vague 4L).
            // Ma playlist, partagée ou non (12/12 : la partagée suit aussi le réglage).
            if playlist.editable && crate::data::playlist_add::knows_new_tracks_place(cx) {
                let bottom = playlist.new_tracks == Some(crate::data::playlist_models::NewTracks::Bottom);
                context["playlist"]["newTracks"] = json!(if bottom { "bottom" } else { "top" });
            }
        }
        Some(context)
    }
}

/// Le libellé et l'icône d'une action ; `None` : non portée ici (ordre de la rubrique).
pub fn label_of(id: &str) -> Option<(Icon, String)> {
    Some(match id {
        "favorite" => (Icon::Heart, t!("musicFavorites:actions.favorite")),
        "unfavorite" => (Icon::HeartBreak, t!("musicFavorites:actions.unfavorite")),
        "newTracksTop" => (Icon::ArrowLineUp, t!("musicFavorites:actions.newTracksTop")),
        "newTracksBottom" => (Icon::ArrowLineDown, t!("musicFavorites:actions.newTracksBottom")),
        "edit" => (Icon::PencilSimple, t!("music:playlistManage.editDetails")),
        "duplicate" => (Icon::Copy, t!("music:playlistManage.duplicate")),
        "shareLink" => (Icon::Link, t!("musicFavorites:actions.shareLink")),
        "shareWith" => (Icon::UserPlus, t!("musicFavorites:actions.shareWith")),
        "members" => (Icon::Users, t!("musicFavorites:actions.members")),
        "leave" => (Icon::SignOut, t!("musicFavorites:actions.leave")),
        "delete" => (Icon::Trash, t!("music:playlistManage.delete")),
        _ => return None,
    })
}

fn confirm_delete(playlist: &Playlist, cx: &mut App) {
    let (id, name) = (playlist.jellyfin_id.clone(), playlist.name.clone());
    components::confirm_dialog(
        cx,
        ConfirmSpec {
            title: t!("music:playlistManage.deleteTitle", name = name.clone()).into(),
            message: t!("music:playlistManage.deleteMessage").into(),
            confirm: t!("music:playlistManage.deleteConfirm").into(),
            cancel: t!("music:playlistManage.cancel").into(),
            danger: true,
        },
        move |dialog, _, cx| {
            let _ = dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx));
            let dialog = dialog.clone();
            playlist_manage::delete(
                id.clone(),
                name.clone(),
                move |done, cx| {
                    if done {
                        components::modal::close(cx);
                    } else {
                        let _ = dialog.update(cx, |dialog, cx| dialog.set_pending(false, cx));
                    }
                },
                cx,
            );
        },
    );
}

/// Le geste d'une action.
pub fn run(id: &str, subject: &Subject, cx: &mut App) {
    match (id, subject) {
        ("favorite" | "unfavorite", subject) => {
            shelves::toggle(subject.section(), subject.id().to_owned(), id == "favorite", cx);
        }
        ("edit", Subject::Playlist(playlist)) => crate::views::playlist_details::open(playlist.clone(), cx),
        ("duplicate", Subject::Playlist(playlist)) => {
            playlist_manage::duplicate(playlist.jellyfin_id.clone(), playlist.name.clone(), cx)
        }
        ("delete", Subject::Playlist(playlist)) => confirm_delete(playlist, cx),
        ("newTracksTop" | "newTracksBottom", Subject::Playlist(playlist)) => {
            let place = if id == "newTracksTop" { "top" } else { "bottom" };
            playlist_manage::set_new_tracks(playlist.jellyfin_id.clone(), place, cx)
        }
        ("shareLink", Subject::Playlist(playlist)) => crate::views::share_playlist::open(playlist.clone(), cx),
        ("shareWith" | "members", Subject::Playlist(playlist)) => {
            crate::views::playlist_members::open(playlist.clone(), cx)
        }
        ("leave", Subject::Playlist(playlist)) => {
            crate::views::playlist_members::confirm_leave(playlist.clone(), None, cx)
        }
        _ => {}
    }
}
