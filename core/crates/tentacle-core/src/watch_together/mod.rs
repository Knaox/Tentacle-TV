//! WATCH TOGETHER — axe 5 : la synchronisation (horloge, dérive, commandes datées) sur les deux transports.
//!
//! La précision vient du LECTEUR : décalage d'horloge estimé (`clock_sync`),
//! commandes exécutées à une heure convenue (`schedule`), correction continue
//! de la dérive (`drift`). Ce moteur est porté à l'identique du TypeScript
//! (`packages/shared/src/watchTogether/`, `packages/api-client/src/watchTogether/`)
//! et sert DEUX transports : le canal du serveur Tentacle (messages `wt:*`,
//! contrat gelé) et SyncPlay de Jellyfin en direct.

pub mod affinity;
pub mod chat;
pub mod chat_rate;
pub mod clock_sync;
pub mod constants;
pub mod direct;
pub mod drift;
pub mod drive;
pub mod engine;
mod event;
mod features;
pub mod inbox_shown;
pub mod journal;
pub mod js_num;
pub mod lobby;
pub mod messages;
pub mod model;
pub mod playback_link;
pub mod position;
pub mod presentation;
pub mod reaction_bursts;
pub mod ready_gate;
mod room_notices;
pub mod room_state;
mod route;
pub mod schedule;
pub mod seek_token;
pub mod server;
pub(crate) mod session_change;
#[cfg(test)]
mod session_change_tests;
pub mod session_rules;
#[cfg(test)]
mod sim;
pub mod syncplay;
pub mod transport;
pub mod ui_model;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use direct::session::SyncPlayGroup;
use drive::seat::SeatView;
use drive::snapshot::PlayerSnapshot;
use engine::EngineProps;
use engine::Precision;
use model::WtRoomState;

pub use event::WatchTogetherEvent;
pub use features::FEATURES;
pub use room_notices::playback_presence_toasts;
pub use route::handle;
pub(crate) use session_change::session_changed;

/// Ce qu'un client demande à ce domaine : tenir le moteur de synchronisation
/// de son appareil (`drive`). Le client garde son lecteur — il en pousse des
/// instantanés et en rapporte les évènements — et, pour l'instant, sa socket.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum WatchTogetherIntent {
    /// Installe le moteur. `device` : l'appareil des jetons de seek (un tirage par chargement).
    EngineMount {
        device: String,
        #[serde(default)]
        precision: Precision,
    },
    EngineUnmount,
    /// Un « rendu » : la séance de l'appareil ou le titre joué a peut-être changé.
    EngineRender {
        props: Box<EngineProps>,
    },
    /// Le lecteur du client est monté (le moteur peut lui parler) ou démonté.
    PlayerMounted {
        mounted: bool,
    },
    /// Ce que le lecteur est à cet instant — à chacun de ses évènements, et de loin en loin en lecture.
    PlayerSnapshot {
        snapshot: PlayerSnapshot,
    },
    /// Le lecteur est passé en pause ou en lecture ; `echo` : en réponse à un ordre du moteur.
    PlayerPlayState {
        paused: bool,
        #[serde(default)]
        echo: bool,
        #[serde(default)]
        #[ts(optional)]
        snapshot: Option<PlayerSnapshot>,
    },
    /// Le lecteur a sauté ; `explicit` : un geste de l'utilisateur.
    PlayerSeeked {
        seconds: f64,
        #[serde(default)]
        explicit: bool,
        #[serde(default)]
        #[ts(optional)]
        snapshot: Option<PlayerSnapshot>,
    },
    /// Le lecteur charge, ou est prêt ; `freezeAtSeconds` : où geler la salle (un rechargement).
    PlayerBuffering {
        buffering: bool,
        #[serde(default)]
        #[ts(optional)]
        freeze_at_seconds: Option<f64>,
        #[serde(default)]
        #[ts(optional)]
        snapshot: Option<PlayerSnapshot>,
    },
    /// Le titre est illisible sur cet appareil.
    PlayerFatalError,
    AutoNextDismiss,
    SkipIntroDismiss {
        segment_type: String,
    },
    /// L'utilisateur demande la lecture : la réponse dit si le moteur s'en charge.
    RequestPlay {
        #[serde(default)]
        #[ts(optional)]
        snapshot: Option<PlayerSnapshot>,
    },
    /// Un message du canal de séance, tel que reçu.
    ChannelMessage {
        #[ts(type = "unknown")]
        message: Value,
    },
    ChannelStatus {
        open: bool,
    },
    /// Un échantillon d'horloge : parti à `sentAt`, le serveur disait `serverTime`, revenu à `receivedAt`.
    ClockSample {
        sent_at: f64,
        server_time: f64,
        received_at: f64,
    },
    /// EN DIRECT (SyncPlay de Jellyfin) : les groupes que le compte peut rejoindre.
    SyncplayGroups,
    /// En direct : crée un groupe et y entre — le canal s'ouvre, la salle arrive par l'évènement `room`.
    SyncplayCreate {
        group_name: String,
    },
    SyncplayJoin {
        group_id: String,
    },
    SyncplayLeave,
    /// En direct : la salle telle que le cœur la connaît à cet instant.
    SyncplayRoom,
    /// En direct : le salon — groupes du Jellyfin, accès du compte, salle de l'appareil.
    SyncplayLobby,
    /// En direct : lance ce titre pour tout le groupe de l'appareil.
    SyncplaySetItem {
        item_id: String,
        #[serde(default)]
        #[ts(optional)]
        start_position_ticks: Option<f64>,
    },
    /// En direct : « Regarder ensemble » d'une fiche — crée un groupe à ce nom (si l'appareil n'en a pas) et y lance le titre.
    SyncplayStart {
        group_name: String,
        item_id: String,
    },
    /// La séance de l'appareil, quel que soit son canal : ouverte (le cœur lit le canal du serveur),
    /// relue, fermée. Un client qui tient encore sa propre socket ne l'ouvre pas.
    SessionOpen,
    SessionClose,
    SessionView,
    /// Crée un groupe ; `groupName` : son nom chez Jellyfin (en direct).
    SessionCreate {
        #[serde(default)]
        #[ts(optional)]
        item_id: Option<String>,
        #[serde(default)]
        group_name: String,
    },
    SessionInvite {
        users: Vec<server::rest::InvitableUser>,
    },
    SessionRespond {
        invite_id: String,
        accept: bool,
    },
    SessionLeave,
    SessionKick {
        user_id: String,
    },
    SessionJoinHere,
    SessionJoinPlayback,
    /// La boîte des invitations va s'ouvrir d'elle-même : celles de `inviteIds` jamais présentées sur
    /// cet APPAREIL, désormais retenues (`inbox_shown`, clé `tentacle_wt_invites_shown`).
    InboxClaim {
        invite_ids: Vec<String>,
    },
    /// Les comptes qu'on peut inviter (avec un serveur).
    InvitableUsers,
    /// La liste « Inviter des membres » : filtrée par `query`, en ligne d'abord, déjà invités grisés.
    InviteCandidates {
        #[serde(default)]
        query: String,
    },
    /// Le chat de la séance tenue par le cœur : sa vue, un message, une réaction, un GIF, le panneau, une frappe.
    ChatView,
    ChatSend {
        text: String,
    },
    ChatReaction {
        emoji: String,
    },
    ChatGif {
        gif: reaction_bursts::WtGifRef,
    },
    ChatSetOpen {
        open: bool,
    },
    ChatTyping,
    /// Les GIF du relais du serveur : `query` vide = les tendances ; `language` : celle de l'interface.
    ChatGifs {
        query: String,
        language: String,
    },
    /// Ce que la coquille de lecture lit de la séance pour CE titre (`positionSeconds` : secondes film).
    PlaybackFacts {
        item_id: String,
        #[serde(default)]
        #[ts(optional)]
        position_seconds: Option<f64>,
    },
    /// Un effet de la coquille de lecture qui regarde la salle (saut proposé, refus d'un passage, de la suite).
    OverlayEffect {
        item_id: String,
        effect: playback_link::WtOverlayEffect,
    },
    /// L'AFFINITÉ, le swipe de groupe (avec un serveur) : ses gestes et sa vue.
    Affinity {
        intent: affinity::AffinityIntent,
    },
}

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
}

#[cfg(test)]
mod parity_eq;
#[cfg(test)]
pub(crate) use parity_eq::{close, parity_eq};
