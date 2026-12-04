//! Le MENU d'actions d'un album, d'un artiste ou d'une playlist (clic droit,
//! « … ») — `shared/octave/actions/collectionActions.ts`, décrit une fois pour
//! toutes les plateformes. Ordre fixe, par groupes (un séparateur entre deux) :
//!   1. `favorite` / `unfavorite` ;
//!   2. `moveTop`, `reorder` — l'ordre de la rubrique (là où il existe) ; puis `newTracksTop`,
//!      `newTracksBottom` — où entrent les nouveaux titres d'une playlist à soi (un seul coché,
//!      `music.newTracksPlace`, vague 4L) ;
//!   3. `edit`, `duplicate`, `shareWith`, `shareLink`, `members` — la playlist ;
//!   4. `delete` (propriétaire) ou `leave` (playlist reçue), en rouge.
//!
//! Rien ne s'offre que le serveur ne sait pas faire (capacités lues par l'appelant).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Où entrent les nouveaux titres d'une playlist (`music.newTracksPlace`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveNewTracksPlace")]
pub enum NewTracksPlace {
    Top,
    Bottom,
}

/// Ce que le compte peut faire d'une playlist.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveCollectionPlaylistRights")]
pub struct PlaylistRights {
    pub editable: bool,
    pub is_member: bool,
    /// `music.playlistMembers` et le droit de partager.
    pub can_share_with: bool,
    /// `music.playlistShare` et le droit « Partage public ».
    pub can_share_link: bool,
    /// Où entrent ses nouveaux titres ; absent : pas de réglage (serveur d'avant, playlist partagée).
    #[serde(default)]
    #[ts(optional)]
    pub new_tracks: Option<NewTracksPlace>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveCollectionActionContext")]
pub struct CollectionActionContext {
    /// « album », « artist », « playlist ».
    pub kind: String,
    /// L'état du favori ; absent : inconnu (serveur d'avant) — aucun geste de favori.
    #[serde(default)]
    pub favorite: Option<bool>,
    /// Le serveur garde-t-il ce favori ?
    pub can_favorite: bool,
    /// Montré dans une section ORDONNÉE de la bibliothèque : l'ordre s'y règle.
    pub ordered: bool,
    /// Déjà en tête de sa section : « Mettre en haut » ne s'offre pas.
    pub at_top: bool,
    /// Plus d'un élément dans la section : « Réordonner » a un sens.
    pub can_reorder: bool,
    #[serde(default)]
    pub playlist: Option<PlaylistRights>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveCollectionAction")]
pub struct CollectionAction {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub id: crate::wire::FixedStr,
    /// « favorite », « order », « manage », « danger ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub group: crate::wire::FixedStr,
    /// En rouge, et confirmé par la vue (supprimer, quitter).
    pub destructive: bool,
    /// Un choix : coché quand il est celui en vigueur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub checked: Option<bool>,
}

const fn action(id: &'static str, group: &'static str, destructive: bool) -> CollectionAction {
    CollectionAction {
        id,
        group,
        destructive,
        checked: None,
    }
}

fn choice(id: &'static str, checked: bool) -> CollectionAction {
    CollectionAction {
        checked: Some(checked),
        ..action(id, "newTracks", false)
    }
}

pub fn collection_actions(context: &CollectionActionContext) -> Vec<CollectionAction> {
    let mut out = Vec::new();
    if let (true, Some(favorite)) = (context.can_favorite, context.favorite) {
        out.push(action(
            if favorite { "unfavorite" } else { "favorite" },
            "favorite",
            false,
        ));
    }
    if context.ordered && !context.at_top {
        out.push(action("moveTop", "order", false));
    }
    if context.ordered && context.can_reorder {
        out.push(action("reorder", "order", false));
    }
    match context.playlist.filter(|_| context.kind == "playlist") {
        Some(rights) if rights.is_member => {
            out.push(action("members", "manage", false));
            out.push(action("leave", "danger", true));
        }
        Some(rights) if rights.editable => {
            if let Some(place) = rights.new_tracks {
                out.push(choice("newTracksTop", place == NewTracksPlace::Top));
                out.push(choice("newTracksBottom", place == NewTracksPlace::Bottom));
            }
            out.push(action("edit", "manage", false));
            out.push(action("duplicate", "manage", false));
            if rights.can_share_with {
                out.push(action("shareWith", "manage", false));
            }
            if rights.can_share_link {
                out.push(action("shareLink", "manage", false));
            }
            out.push(action("delete", "danger", true));
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{CollectionActionContext, NewTracksPlace, PlaylistRights, collection_actions};

    fn ids(context: &CollectionActionContext) -> Vec<&'static str> {
        collection_actions(context).iter().map(|action| action.id).collect()
    }

    fn playlist(rights: PlaylistRights) -> CollectionActionContext {
        CollectionActionContext {
            kind: "playlist".to_owned(),
            playlist: Some(rights),
            ..CollectionActionContext::default()
        }
    }

    #[test]
    fn an_album_offers_its_heart_only_when_the_server_keeps_it() {
        let album = CollectionActionContext {
            kind: "album".to_owned(),
            favorite: Some(false),
            can_favorite: true,
            ..CollectionActionContext::default()
        };
        assert_eq!(ids(&album), ["favorite"]);
        assert_eq!(
            ids(&CollectionActionContext {
                favorite: Some(true),
                ..album.clone()
            }),
            ["unfavorite"]
        );
        assert!(
            ids(&CollectionActionContext {
                favorite: None,
                ..album.clone()
            })
            .is_empty()
        );
        assert!(
            ids(&CollectionActionContext {
                can_favorite: false,
                ..album
            })
            .is_empty()
        );
    }

    #[test]
    fn the_order_is_offered_where_it_exists() {
        let ordered = CollectionActionContext {
            kind: "album".to_owned(),
            ordered: true,
            can_reorder: true,
            ..CollectionActionContext::default()
        };
        assert_eq!(ids(&ordered), ["moveTop", "reorder"]);
        assert_eq!(
            ids(&CollectionActionContext {
                at_top: true,
                ..ordered.clone()
            }),
            ["reorder"]
        );
        assert_eq!(
            ids(&CollectionActionContext {
                can_reorder: false,
                ..ordered
            }),
            ["moveTop"]
        );
    }

    #[test]
    fn an_owner_manages_a_member_leaves() {
        let owner = playlist(PlaylistRights {
            editable: true,
            can_share_with: true,
            can_share_link: true,
            ..PlaylistRights::default()
        });
        assert_eq!(ids(&owner), ["edit", "duplicate", "shareWith", "shareLink", "delete"]);
        let plain = playlist(PlaylistRights {
            editable: true,
            ..PlaylistRights::default()
        });
        assert_eq!(ids(&plain), ["edit", "duplicate", "delete"]);
        let member = playlist(PlaylistRights {
            is_member: true,
            editable: true,
            ..PlaylistRights::default()
        });
        assert_eq!(ids(&member), ["members", "leave"]);
        let actions = collection_actions(&member);
        assert!(
            actions
                .last()
                .is_some_and(|action| action.destructive && action.group == "danger")
        );
        // Les droits d'une playlist ne valent pas pour un album.
        let album = CollectionActionContext {
            kind: "album".to_owned(),
            ..owner
        };
        assert!(ids(&album).is_empty());
    }

    #[test]
    fn my_playlist_says_where_its_new_tracks_go_one_choice_checked() {
        let owner = playlist(PlaylistRights {
            editable: true,
            new_tracks: Some(NewTracksPlace::Bottom),
            ..PlaylistRights::default()
        });
        let choices: Vec<(&str, Option<bool>)> = collection_actions(&owner)
            .iter()
            .filter(|action| action.group == "newTracks")
            .map(|action| (action.id, action.checked))
            .collect();
        assert_eq!(
            choices,
            [("newTracksTop", Some(false)), ("newTracksBottom", Some(true))]
        );
        assert_eq!(
            ids(&owner),
            ["newTracksTop", "newTracksBottom", "edit", "duplicate", "delete"]
        );
    }
}
