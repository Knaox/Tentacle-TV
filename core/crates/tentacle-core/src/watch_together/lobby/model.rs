//! Le MODÈLE du salon en direct — ce que l'écran « Regarder ensemble » montre
//! sans serveur Tentacle : les groupes SyncPlay du Jellyfin, celui où est
//! l'appareil, et ce que le compte a le droit d'y faire. Règles PURES.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::direct::session::SyncPlayGroup;
use super::super::model::WtRoomState;
use super::super::presentation::{WtAccess, may_create, may_join};

/// L'état d'un groupe, tel que l'écran le dit. Jellyfin en connaît quatre ;
/// un mot nouveau d'un Jellyfin plus récent vaut `other` (jamais un refus).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtLobbyPhase")]
pub enum LobbyPhase {
    Idle,
    Waiting,
    Paused,
    Playing,
    Other,
}

impl LobbyPhase {
    pub fn of(state: &str) -> Self {
        match state {
            "Idle" => Self::Idle,
            "Waiting" => Self::Waiting,
            "Paused" => Self::Paused,
            "Playing" => Self::Playing,
            _ => Self::Other,
        }
    }

    /// La clé i18n (espace `watchTogether`) du mot qui dit l'état.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Idle => "direct.phaseIdle",
            Self::Waiting => "direct.phaseWaiting",
            Self::Paused => "direct.phasePaused",
            Self::Playing => "direct.phasePlaying",
            Self::Other => "direct.phaseIdle",
        }
    }
}

/// Un groupe du salon, prêt à afficher.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtLobbyGroup")]
pub struct LobbyGroup {
    pub group_id: String,
    /// Le nom donné par son créateur ; vide : l'écran dit « Groupe sans nom ».
    pub name: String,
    pub phase: LobbyPhase,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub phase_label_key: crate::wire::FixedStr,
    /// Les noms des participants, dans l'ordre de Jellyfin.
    pub participants: Vec<String>,
    /// L'appareil est dans ce groupe.
    pub mine: bool,
    /// « Rejoindre » s'offre : le compte en a le droit et n'y est pas déjà.
    pub joinable: bool,
}

/// Le salon entier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtLobby")]
pub struct Lobby {
    pub access: WtAccess,
    /// « Créer un groupe » s'offre (droit « créer et rejoindre », et pas déjà dans un groupe).
    pub may_create: bool,
    pub may_join: bool,
    /// Le groupe de l'appareil d'abord, puis ceux qui jouent, puis les autres — l'ordre de Jellyfin dans chaque part.
    pub groups: Vec<LobbyGroup>,
    /// La salle de l'appareil, s'il est dans un groupe.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room: Option<WtRoomState>,
}

/// Le rang d'un groupe dans la liste : le sien, puis ceux qui jouent ou attendent, puis les autres.
fn rank(group: &LobbyGroup) -> u8 {
    if group.mine {
        0
    } else if matches!(
        group.phase,
        LobbyPhase::Playing | LobbyPhase::Paused | LobbyPhase::Waiting
    ) {
        1
    } else {
        2
    }
}

/// Le salon : les groupes de Jellyfin, l'accès du compte, la salle de l'appareil.
pub fn lobby_of(access: WtAccess, groups: Vec<SyncPlayGroup>, room: Option<WtRoomState>) -> Lobby {
    let own_group = room.as_ref().map(|room| room.group_id.clone());
    let joining = may_join(access);
    let mut listed: Vec<LobbyGroup> = groups
        .into_iter()
        .filter(|group| !group.group_id.is_empty())
        .map(|group| {
            let phase = LobbyPhase::of(&group.state);
            let mine = own_group.as_deref() == Some(group.group_id.as_str());
            LobbyGroup {
                name: group.group_name.trim().to_owned(),
                phase,
                phase_label_key: phase.label_key(),
                participants: group.participants,
                joinable: joining && !mine,
                mine,
                group_id: group.group_id,
            }
        })
        .collect();
    // Tri STABLE : l'ordre de Jellyfin tient dans chaque part.
    listed.sort_by_key(rank);
    Lobby {
        access,
        may_create: may_create(access) && room.is_none(),
        may_join: joining,
        groups: if joining { listed } else { Vec::new() },
        room,
    }
}
