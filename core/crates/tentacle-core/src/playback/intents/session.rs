//! Sur la porte : LA SÉANCE DE LECTURE (`playback::session`), tenue par le cœur. L'app l'ouvre, exécute les ordres que
//! dit l'évènement `session`, raconte ce que fait son lecteur, transmet les gestes, la ferme.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::health::outage::JellyfinHealthState;
use crate::playback::session::{
    self, PlayerGesture, PlayerNativeNews, PlayerNeighbours, PlayerReport, PlayerSessionReading, PlayerSetup,
    PlayerTarget,
};
use crate::playback::watch::WatchItem;

/// Aucune séance ouverte sous ce numéro.
pub const REFUSAL_SESSION_CLOSED: &str = "playback_session_closed";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlaybackSessionIntent {
    /// On VISE « Lire » (le pointeur s'y pose, le doigt appuie, la carte « À suivre » paraît) : le titre et sa réponse
    /// de lecture se demandent d'avance. Rend le titre dès qu'il est là ; `null` : gardé, sans flux, ou illisible.
    AimSession {
        target: PlayerTarget,
        setup: PlayerSetup,
    },
    /// Ouvre un titre. Rend son numéro tout de suite ; la suite arrive par l'évènement `session`. Fermer la séance
    /// d'avant est à l'app (`closeSession`), avant ou après.
    OpenSession {
        target: PlayerTarget,
        setup: PlayerSetup,
        /// Une soirée, une file : ses voisins remplacent ceux de la série.
        #[serde(default)]
        #[ts(optional = nullable)]
        neighbours: Option<PlayerNeighbours>,
    },
    /// Ce que fait le lecteur. Ne répond rien d'utile : les ordres viennent par l'évènement.
    SessionReport {
        session: u32,
        report: PlayerReport,
    },
    /// Ce que dit un lecteur tenu en natif (`PlayerSetup.native`) : il parle de lui-même au moteur.
    PlayerNews {
        session: u32,
        news: PlayerNativeNews,
    },
    SessionGesture {
        session: u32,
        gesture: PlayerGesture,
    },
    /// Relit tout ce qui vaut encore (une app gelée en arrière-plan a pu manquer des nouvelles). Refus :
    /// `playback_session_closed`.
    ReadSession {
        session: u32,
    },
    /// Ferme la séance ; répond quand le dernier rapport est remis à Jellyfin. `next` : un autre titre s'ouvre dans ce
    /// même lecteur, une salle « Regarder ensemble » ne le voit pas partir.
    CloseSession {
        session: u32,
        #[serde(default)]
        next: bool,
    },
    /// Au lancement d'un téléphone : libère la conversion d'une app tuée en pleine lecture. Vrai si Jellyfin l'a prise.
    FreeLeftover,
    /// Banc, menu de débogage : cette séance voit Jellyfin passer à cet état.
    SimulateSessionHealth {
        session: u32,
        state: JellyfinHealthState,
    },
}

/// Une séance ouverte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerSessionHandle {
    pub session: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackSessionAnswer {
    AimSession(Option<Box<WatchItem>>),
    OpenSession(PlayerSessionHandle),
    SessionReport(()),
    PlayerNews(()),
    SessionGesture(()),
    ReadSession(Box<PlayerSessionReading>),
    CloseSession(()),
    FreeLeftover(bool),
    SimulateSessionHealth(()),
}

pub async fn handle(context: &CoreContext, intent: PlaybackSessionIntent) -> Result<PlaybackSessionAnswer, Refusal> {
    use PlaybackSessionAnswer as A;
    use PlaybackSessionIntent as I;
    Ok(match intent {
        I::AimSession { target, setup } => A::AimSession(session::aim(context, target, setup).await),
        I::OpenSession {
            target,
            setup,
            neighbours,
        } => A::OpenSession(PlayerSessionHandle {
            session: session::open(context, target, setup, neighbours),
        }),
        I::SessionReport { session, report } => {
            session::report(context, session, report);
            A::SessionReport(())
        }
        I::PlayerNews { session, news } => {
            session::player_news(context, session, news);
            A::PlayerNews(())
        }
        I::SessionGesture { session, gesture } => {
            session::gesture(context, session, gesture);
            A::SessionGesture(())
        }
        I::ReadSession { session } => {
            let reading = session::read(context, session).ok_or(Refusal(REFUSAL_SESSION_CLOSED))?;
            A::ReadSession(Box::new(reading))
        }
        I::CloseSession { session, next } => {
            session::close(context, session, next).await;
            A::CloseSession(())
        }
        I::FreeLeftover => A::FreeLeftover(session::free_leftover(context).await),
        I::SimulateSessionHealth { session, state } => {
            session::simulate_health(context, session, state);
            A::SimulateSessionHealth(())
        }
    })
}
