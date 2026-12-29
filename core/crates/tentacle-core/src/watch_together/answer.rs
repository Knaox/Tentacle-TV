//! Ce que le domaine Watch Together répond à ses intentions.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::direct::session::SyncPlayGroup;
use super::drive::seat::SeatView;
use super::model::WtRoomState;
use super::{affinity, around, chat, lobby, playback_link, server};

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum WatchTogetherAnswer {
    EngineMount,
    EngineUnmount,
    EngineRender(SeatView),
    PlayerMounted,
    PlayerSnapshot,
    PlayerPlayState,
    PlayerSeeked,
    PlayerBuffering,
    PlayerFatalError,
    AutoNextDismiss,
    SkipIntroDismiss,
    /// Vrai : le moteur demande une reprise commune — ne joue pas toi-même.
    RequestPlay(bool),
    ChannelMessage,
    ChannelStatus,
    ClockSample,
    SyncplayGroups(Vec<SyncPlayGroup>),
    SyncplayCreate,
    SyncplayJoin,
    SyncplayLeave,
    SyncplayRoom(Option<Box<WtRoomState>>),
    SyncplayLobby(Box<lobby::model::Lobby>),
    SyncplaySetItem,
    SyncplayStart,
    SessionOpen(Box<server::view::SessionView>),
    SessionClose,
    SessionView(Box<server::view::SessionView>),
    SessionCreate,
    /// Le nombre d'invitations parties.
    SessionInvite(u32),
    SessionRespond,
    SessionLeave,
    SessionKick,
    SessionJoinHere,
    SessionJoinPlayback,
    SessionProgram,
    SessionLaunch,
    /// Les invitations à présenter (vide : aucune nouvelle sur cet appareil).
    InboxClaim(Vec<String>),
    InvitableUsers(Vec<server::rest::InvitableUser>),
    InviteCandidates(Vec<server::actions::InviteCandidate>),
    ChatView(Box<chat::view::ChatView>),
    /// Faux : rien n'est parti (vide, au-delà du débit, canal fermé).
    ChatSend(bool),
    ChatReaction(bool),
    ChatGif(bool),
    ChatSetOpen,
    ChatTyping,
    ChatGifs(chat::gifs::GifsPayload),
    PlaybackFacts(playback_link::WtPlaybackFacts),
    /// Faux : rien n'est parti (pas de séance sur ce titre, canal fermé).
    OverlayEffect(bool),
    Affinity(Box<affinity::AffinityAnswer>),
    #[serde(untagged)]
    Around(around::AroundAnswer),
}
