//! TIRER un média dans son `.part` : ce que l'hôte prête au moteur pour les transferts du hors ligne.
//!
//! Le moteur décide de tout (quel titre, quelle reprise, quelle relance) ; un tireur mène UNE demande et
//! dit comment elle s'est arrêtée. L'hôte natif en a un (`tentacle-core-native`), le même sur le bureau
//! et sur Android. iOS n'en a pas l'usage : son système tire à la place de l'app, même endormie, et c'est
//! le module natif de l'app qui lui remet les demandes (évènements `offline/transfer`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use async_trait::async_trait;

/// Ce qu'il faut tirer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullRequest {
    pub url: String,
    /// ⚠️ Portent le JETON : jamais journalisés. Jamais `Range` : c'est le tireur qui la pose.
    pub headers: Vec<(String, String)>,
    /// Où l'écrire, tel que le volume des médias le nomme (`file://…` ou un chemin).
    pub part_path: String,
    /// `> 0` : reprendre à cet octet.
    pub resume_from: i64,
}

/// Pourquoi un tirage a échoué.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PullFailure {
    Network,
    DiskFull,
    Io,
}

/// Comment un tirage s'est arrêté ; `bytes` : le total écrit dans le `.part`, reprise comprise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PullEnd {
    /// La réponse est allée au bout, quel que soit son statut ; un refus n'a rien écrit.
    Done {
        status: u16,
        retry_after: Option<String>,
    },
    Paused {
        bytes: i64,
    },
    Canceled,
    Failed {
        failure: PullFailure,
        bytes: i64,
    },
}

/// Ce que le tireur dit en route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PullNews {
    /// La taille annoncée du fichier entier.
    Total(i64),
    /// Le total écrit jusqu'ici.
    Bytes(i64),
}

/// Les bascules d'un tirage en vol : le moteur les pose, le tireur les suit.
#[derive(Clone, Default)]
pub struct PullSwitch(Rc<SwitchState>);

/// Qui suit les bascules : le tireur.
type Follower = Box<dyn Fn(PullStop)>;

#[derive(Default)]
struct SwitchState {
    asked: Cell<PullStop>,
    follower: RefCell<Option<Follower>>,
}

/// Ce que le moteur demande à un tirage en vol. Une annulation l'emporte sur une pause.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PullStop {
    pub pause: bool,
    pub cancel: bool,
}

impl PullSwitch {
    pub fn set(&self, asked: PullStop) {
        self.0.asked.set(asked);
        if let Some(follower) = &*self.0.follower.borrow() {
            follower(asked);
        }
    }

    /// Le tireur suit les bascules, à commencer par celle déjà posée. Un seul à la fois.
    pub fn follow(&self, follower: impl Fn(PullStop) + 'static) {
        follower(self.0.asked.get());
        *self.0.follower.borrow_mut() = Some(Box::new(follower));
    }
}

#[async_trait(?Send)]
pub trait MediaPuller {
    /// Mène ce tirage jusqu'à sa fin ; une bascule posée pendant ce temps l'arrête. Le fil du moteur
    /// n'écrit jamais lui-même : le disque et le réseau sont ailleurs.
    async fn pull(&self, request: PullRequest, switch: PullSwitch, news: &dyn Fn(PullNews)) -> PullEnd;
}
