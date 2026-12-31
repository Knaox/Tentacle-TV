//! Ce que le domaine Watch Together dit de lui-même, sans qu'on le lui demande.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::chat::view::ChatView;
use super::drive::snapshot::PlayerCommand;
use super::model::{WtInvite, WtRoomState};
use super::playback_link::WtRemoteDismissal;
use super::room_state::{WtFollow, WtStateEffects, WtToastEffect};
use super::server::view::SessionView;

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum WatchTogetherEvent {
    /// Un ordre du moteur au lecteur du client — à exécuter tout de suite.
    PlayerCommand { command: PlayerCommand },
    /// Un message de séance à envoyer sur le canal (`wt:*`).
    ChannelSend {
        #[ts(type = "unknown")]
        message: Value,
    },
    /// Le moteur veut un échantillon d'horloge, maintenant.
    ClockSampleNow,
    /// La cadence d'échantillonnage d'horloge le temps de la séance (ms) ; `null` : retour au repos.
    ClockSampling { period_ms: Option<f64> },
    /// EN DIRECT : la salle a changé (`null` : l'appareil n'est plus dans un groupe). `own` : en
    /// réponse à une demande de cet appareil.
    Room {
        room: Option<Box<WtRoomState>>,
        cause: String,
        own: bool,
        /// Ce que ce nouvel état change à l'écran : messages à dire, titre à suivre (`null` : salle quittée).
        effects: Option<WtStateEffects>,
    },
    /// La séance de l'appareil a changé (les deux canaux) : sa vue, et ce qui change à l'écran — les
    /// messages à dire (déjà passés par l'anti-rafale), le titre à suivre, une invitation arrivée.
    Session {
        view: Box<SessionView>,
        toasts: Vec<WtToastEffect>,
        follow: Option<WtFollow>,
        invite: Option<WtInvite>,
    },
    /// Le chat de la séance tenue par le cœur a changé.
    Chat { view: Box<ChatView> },
    /// Un autre membre a refusé un passage ou la suite : la coquille de lecture s'aligne.
    RemoteDismiss { dismissal: WtRemoteDismissal },
    /// L'affinité a changé : sa vue, et les avis à montrer hors de sa modale.
    Affinity {
        view: Box<super::affinity::view::AffinityView>,
        toasts: Vec<super::affinity::store::Toast>,
    },
    /// La pile de l'affinité vient de s'ouvrir chez moi (lancée par un autre) : ce qui la
    /// couvrirait (la salle) se ferme.
    AffinityDeckOpened,
    /// Autour du film (`around`) : le message reçu, la ligne de l'accueil, ce que fait le groupe. `toasts` : à dire dans l'app,
    /// quand le lecteur n'est pas devant.
    Around {
        view: Box<super::around::Around>,
        toasts: Vec<super::around::RoomNotice>,
    },
    /// Les groupes de Jellyfin, relus tant qu'on les regarde.
    Lobby { list: super::around::lists::LobbyList },
    /// Les gens à inviter, relus tant que la feuille est ouverte.
    Candidates { list: super::around::lists::Candidates },
}
