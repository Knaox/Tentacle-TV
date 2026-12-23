//! WATCH TOGETHER — où et comment s'OUVRE le lecteur d'un membre qui rejoint le titre de sa salle
//! (`useGroupPlaybackHandlers.ts`) : à la position de la salle — celle de sa pause, ou celle où elle
//! en est —, jamais à sa reprise personnelle (c'était « l'hôte recule » du 20/10) ; et EN PAUSE
//! quand la salle est en pause ou attend : il repartira avec elle. Le moteur le dit
//! (`playbackFacts`) ; hors d'une séance sur ce titre, rien : la reprise du membre vaut.

use tentacle_client::{Client, WatchTogetherAnswer, WatchTogetherIntent};

use super::WatchSession;

/// L'ouverture demandée par la salle pour ce titre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct GroupStart {
    pub seconds: f64,
    pub paused: bool,
}

pub(super) async fn group_start(client: &Client, item_id: &str) -> Option<GroupStart> {
    let intent = WatchTogetherIntent::PlaybackFacts {
        item_id: item_id.to_owned(),
        position_seconds: None,
    };
    let Ok(WatchTogetherAnswer::PlaybackFacts(facts)) = client.ask(intent).await else {
        return None;
    };
    Some(GroupStart {
        seconds: facts.join_start_seconds.filter(|seconds| seconds.is_finite())?.max(0.0),
        paused: facts.join_paused,
    })
}

/// L'instant demandé, s'il est DANS le film ; au-delà, la reprise ordinaire. PUR.
pub(super) fn asked_start(asked: Option<f64>, runtime: Option<f64>) -> Option<f64> {
    asked.filter(|start| runtime.is_none_or(|runtime| *start < runtime))
}

impl WatchSession {
    /// Au titre chargé : l'instant de l'adresse est retenu s'il est dans le film, oublié sinon.
    pub(super) fn keep_start(&mut self, runtime: Option<f64>) -> Option<f64> {
        self.start = asked_start(self.start, runtime);
        self.start
    }

    /// D'où part ce titre : l'instant demandé, sinon la reprise du compte. Un échec avant la première
    /// image y revient, et une salle qui prend ce titre l'apprend.
    pub fn first_seconds(&self) -> Option<f64> {
        let known = self.watch.as_ref().and_then(|watch| watch.as_ref().ok());
        self.start.or(known.and_then(|watch| watch.resume_seconds))
    }
}
