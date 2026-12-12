//! L'affinité côté client — le magasin (`affinityStore.ts`) : la séance de la salle
//! telle que le serveur l'a diffusée, la modale (le choix du type ou la pile), ce
//! que les autres viennent de faire (`notice`), la pilule masquée, et le suivi d'un
//! match lancé par un autre. Pur : l'horloge est donnée.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{AffinityKind, AffinityState};

/// Le temps laissé au lanceur pour résoudre et démarrer la lecture (`LAUNCH_FOLLOW_MS`).
pub const LAUNCH_FOLLOW_MS: i64 = 30_000;
/// Le temps d'un fait à l'écran (`NOTICE_MS`).
pub const NOTICE_MS: u64 = 4_000;

/// Les deux vues à soi de la modale ; le match, lui, se lit dans l'état.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityModalView")]
pub enum ModalView {
    #[default]
    Kinds,
    Deck,
}

/// Une phrase à dire (avis ou fait dans la modale), dans l'espace `watchTogether`. `kind` se dit
/// par son nom (`affinityKind*`) ; un `title` que le texte ne place pas se dit après lui.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinitySaid")]
pub struct Said {
    pub key: String,
    #[serde(default)]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub title: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub kind: Option<AffinityKind>,
}

impl Said {
    pub fn key(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            ..Self::default()
        }
    }
}

/// Un fait du groupe, dit dans la modale ; `userId` : son auteur (l'avatar).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityNotice")]
pub struct Notice {
    pub id: f64,
    pub user_id: Option<String>,
    pub said: Said,
}

/// Un avis hors de la modale : `"success"` ou `"info"`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityToast")]
pub struct Toast {
    pub tone: String,
    pub said: Said,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AffinityStore {
    pub state: Option<AffinityState>,
    pub last_seq: f64,
    /// Diffusions appliquées : une lecture REST partie avant l'une d'elles est périmée.
    pub push_count: u64,
    pub open: bool,
    pub view: ModalView,
    pub pill_dismissed: Option<f64>,
    /// La séance dont la modale est MASQUÉE (une carte ouverte) : une relecture ne la rouvre pas.
    pub hidden: Option<f64>,
    pub notice: Option<Notice>,
    notice_id: u64,
    follow_until: i64,
}

impl AffinityStore {
    /// Un état poussé par le socket (ou rendu par un geste) ; faux s'il est plus vieux que le dernier vu.
    pub fn apply_push(&mut self, state: Option<AffinityState>) -> bool {
        if state.as_ref().is_some_and(|state| state.seq <= self.last_seq) {
            return false;
        }
        self.push_count += 1;
        if let Some(state) = &state {
            self.last_seq = state.seq;
        }
        self.state = state;
        true
    }

    /// À prendre AVANT une lecture REST, à rendre avec sa réponse.
    pub fn fetch_mark(&self) -> u64 {
        self.push_count
    }

    /// La réponse d'une lecture REST : ignorée si le socket a parlé depuis.
    pub fn apply_fetch(&mut self, state: Option<AffinityState>, mark: u64) -> bool {
        if mark != self.push_count {
            return false;
        }
        self.last_seq = self.last_seq.max(state.as_ref().map_or(0.0, |state| state.seq));
        self.state = state;
        true
    }

    /// Ouvre la modale sur la vue qui convient : la pile s'il y a une séance.
    pub fn open(&mut self, view: Option<ModalView>) {
        self.open = true;
        self.hidden = None;
        self.view = view.unwrap_or(if self.state.is_some() {
            ModalView::Deck
        } else {
            ModalView::Kinds
        });
    }

    pub fn show_view(&mut self, view: ModalView) {
        if self.open {
            self.view = view;
        }
    }

    /// Masque la modale sans quitter la séance (la page d'une carte s'ouvre) : rien n'est dit au
    /// serveur, et une relecture (`reconcile`) ne la rouvre pas pour cette séance.
    pub fn hide(&mut self) {
        self.hidden = self.state.as_ref().map(|state| state.session_id);
        self.close();
    }

    /// Referme la modale sans rien dire au serveur.
    pub fn close(&mut self) {
        self.open = false;
        self.view = ModalView::Kinds;
        self.notice = None;
    }

    /// Dit dans la modale ce qu'un membre vient de faire ; remplace le précédent. Rend son numéro.
    pub fn show_notice(&mut self, user_id: Option<String>, said: Said) -> u64 {
        self.notice_id += 1;
        self.notice = Some(Notice {
            id: self.notice_id as f64,
            user_id,
            said,
        });
        self.notice_id
    }

    /// Efface ce fait-là — pas un plus récent arrivé entre-temps.
    pub fn clear_notice(&mut self, id: u64) -> bool {
        if self.notice.as_ref().is_some_and(|notice| notice.id == id as f64) {
            self.notice = None;
            return true;
        }
        false
    }

    pub fn dismiss_pill(&mut self, session_id: f64) {
        self.pill_dismissed = Some(session_id);
    }

    /// Un autre lance un match pendant que je swipais : je le suivrai.
    pub fn arm_launch_follow(&mut self, now: i64) {
        self.follow_until = now + LAUNCH_FOLLOW_MS;
    }

    /// Le lancement de groupe qui arrive doit-il m'emmener ? (consommé une fois)
    pub fn consume_launch_follow(&mut self, now: i64) -> bool {
        let follow = now < self.follow_until;
        self.follow_until = 0;
        follow
    }

    /// La salle quittée : plus de séance, plus de modale.
    pub fn reset(&mut self) {
        *self = Self {
            notice_id: self.notice_id,
            ..Self::default()
        };
    }

    pub fn is_participant(&self, self_id: &str) -> bool {
        self.state.as_ref().is_some_and(|state| state.has_participant(self_id))
    }
}
