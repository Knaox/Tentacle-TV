//! Domaine `watch_together` : regarder ensemble.

pub use tentacle_core::watch_together::affinity::model::{
    AffinityKind as WtAffinityKind, AffinityKinds as WtAffinityKinds, AffinityMatch as WtAffinityMatch,
    AffinityState as WtAffinityState, AffinityVerdict as WtAffinityVerdict,
};
pub use tentacle_core::watch_together::affinity::store::{
    ModalView as WtAffinityModalView, Notice as WtAffinityNotice, Said as WtAffinitySaid, Toast as WtAffinityToast,
};
pub use tentacle_core::watch_together::affinity::view::{
    AffinityMember as WtAffinityMember, AffinityPill as WtAffinityPill, AffinityScreen as WtAffinityScreen,
    AffinityView as WtAffinityView,
};
pub use tentacle_core::watch_together::affinity::{
    AffinityAnswer as WtAffinityAnswer, AffinityIntent as WtAffinityIntent, Answering as WtAffinityAnswering,
    LaunchTarget as WtAffinityLaunchTarget,
};
pub use tentacle_core::watch_together::chat::gifs::{GifItem as WtGifItem, GifsPayload as WtGifsPayload};
pub use tentacle_core::watch_together::chat::press::{WtChatPress, WtChatPressEnd};
pub use tentacle_core::watch_together::chat::view::ChatView;
pub use tentacle_core::watch_together::drive::seat::SeatView as WtSeatView;
pub use tentacle_core::watch_together::drive::snapshot::{
    PlayerCommand as WtPlayerCommand, PlayerSnapshot as WtPlayerSnapshot,
};
pub use tentacle_core::watch_together::engine::{EngineProps as WtEngineProps, Precision as WtPrecision};
pub use tentacle_core::watch_together::hall::WtPlace;
pub use tentacle_core::watch_together::lobby::model::{
    Lobby as WtLobby, LobbyGroup as WtLobbyGroup, LobbyPhase as WtLobbyPhase,
};
pub use tentacle_core::watch_together::model::{WtChatMessage, WtElsewhere, WtInvite, WtMember, WtRoomState};
pub use tentacle_core::watch_together::playback_link::{
    WtGroupSkip, WtOverlayEffect, WtPlaybackFacts, WtRemoteDismissal,
};
pub use tentacle_core::watch_together::presentation::{WtAccess, WtAvatarFace, WtMemberStatus, WtTypingLabel};
pub use tentacle_core::watch_together::reaction_bursts::WtGifRef;
pub use tentacle_core::watch_together::room_state::{WtFollow, WtToastEffect};
pub use tentacle_core::watch_together::server::actions::InviteCandidate as WtInviteCandidate;
pub use tentacle_core::watch_together::server::rest::InvitableUser;
pub use tentacle_core::watch_together::server::state::PendingInvite as WtPendingInvite;
pub use tentacle_core::watch_together::server::view::{SessionView as WtSessionView, Transport as WtTransport};
pub use tentacle_core::watch_together::title_action::WtTitleAction;
pub use tentacle_core::watch_together::ui_model::{WtLabel, WtMemberRow};
pub use tentacle_core::watch_together::{WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent};
