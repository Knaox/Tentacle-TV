//! LES GESTES : ce que l'utilisateur demande à la séance. L'écran les transmet tels quels.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::seat::Seat;
use crate::playback::overlay::PlaybackOverlayGesture;
use crate::playback::problems::ProblemActionKey;
use crate::playback::quality::{QualityKey, TranscodeSeekRequest};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerGesture {
    /// Une piste, par l'`index` que l'écran a reçu (celui de Jellyfin ; le rang pour un titre gardé).
    Audio {
        index: f64,
    },
    /// Un sous-titre ; `null` : aucun.
    Subtitle {
        #[serde(default)]
        #[ts(type = "number | null")]
        index: Option<f64>,
    },
    /// Un palier du menu : « Auto » se désarme pour ce titre, « Originale » comprise.
    Quality {
        key: QualityKey,
    },
    /// Un geste d'un échec, ou d'une attente trop longue : réessayer, qualité réduite, sans sous-titres, autre version.
    /// Les autres (revenir, se connecter) sont à l'app.
    Problem {
        key: ProblemActionKey,
    },
    /// « Réessayer » du message de la panne : le flux rouvert, position gardée.
    OutageRetry,
    /// L'avis montré (`screen.advice`) a fini son temps, ou on l'a chassé.
    AdviceSeen,
    /// Le geste que cet avis propose.
    AdviceTaken,
    /// Le message de la panne a fini son temps, ou on l'a chassé.
    OutageSeen {
        #[serde(default)]
        #[ts(optional = nullable)]
        occasion: Option<String>,
    },
    /// Le bouton de saut, la carte de la suite.
    Overlay {
        gesture: PlaybackOverlayGesture,
    },
    /// Les commandes paraissent ou se retirent : le bouton de saut se replace, un décompte se tient.
    Controls {
        visible: bool,
    },
    /// Un geste qui prouve une présence (toucher, touche, molette).
    Presence,
    /// Le pointeur bouge : une présence, une fois par seconde, en lecture seulement.
    PointerMoved,
    /// « Vous regardez encore ? » : continuer, mettre en pause, reprendre.
    KeepWatching,
    PauseNow,
    Resume,
    /// Aller à un instant du film (`{ to }`), ou s'en écarter (`{ by }`) : des appuis rapprochés s'ajoutent, et ne font
    /// qu'un déplacement dans une conversion. La cible se lit dans `state.seekTarget`.
    Seek {
        request: TranscodeSeekRequest,
    },
    /// « Automatique » : le palier redevient l'affaire du lien.
    AutoQuality,
    /// « Ne plus afficher » du message « Qualité réduite » (`true`), et son annulation : un rappel du compte.
    QualityNoticeSeen {
        forever: bool,
    },
    /// iOS : le son part sur AirPlay, ou en revient — seul le lecteur du système y diffuse.
    AirPlay {
        active: bool,
    },
    /// Une télé (Google Cast) prend la main, ou la rend.
    Cast {
        active: bool,
    },
    /// Android : l'app part derrière sans que rien ne se regarde plus, ou revient.
    Away {
        active: bool,
    },
    /// « Lecture ». Dans une salle (`state.inRoom`), elle se DEMANDE : tous repartent au même instant. Le moteur répond par
    /// l'ordre `play` si elle n'a rien à planifier. Une pause, elle, se fait d'abord et se raconte ensuite.
    Play,
    /// « Pause », pour un lecteur que l'app ne tient pas elle-même ; avant le premier flux, il s'ouvrira en pause.
    Pause,
}

impl Seat {
    pub(super) fn gesture(&self, gesture: PlayerGesture) {
        use PlayerGesture as G;
        match gesture {
            G::Audio { index } => {
                self.remember_tracks(Some(index), None);
                self.choose_audio(index);
            }
            G::Subtitle { index } => {
                self.remember_tracks(None, Some(index));
                self.show_subtitle(index);
            }
            G::Quality { key } => self.choose_quality(key),
            G::Problem { key } => self.act_on_problem(key),
            G::OutageRetry => self.retry_from_notice(),
            G::AdviceSeen => self.advice_seen(),
            G::AdviceTaken => self.advice_taken(),
            G::OutageSeen { occasion } => self.outage_seen(occasion),
            G::Overlay { gesture } => self.overlay_step(Some(gesture)),
            G::Controls { visible } => self.controls(visible),
            G::Presence => self.presence(),
            G::PointerMoved => self.pointer_moved(),
            G::KeepWatching => self.keep_watching(),
            G::PauseNow => self.pause_now(),
            G::Resume => self.resume_watching(),
            G::Seek { request } => {
                if let Some(target) = self.seek(request) {
                    self.sought(target);
                }
            }
            G::AutoQuality => self.auto_quality(),
            G::QualityNoticeSeen { forever } => self.quality_notice_seen(forever),
            G::AirPlay { active } => self.air_play(active),
            G::Cast { active } => self.cast(active),
            G::Away { active } => self.away(active),
            G::Play => self.play_asked(),
            G::Pause => self.pause_asked(),
        }
    }
}
