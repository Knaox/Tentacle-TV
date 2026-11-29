//! Ce que le moteur de synchronisation DEMANDE à son environnement : un
//! lecteur (`PlayerPort`), l'heure et l'horloge du serveur (`Env`), et ce
//! qu'il en SORT (`EngineOutput`). Pendant de `playerPort.ts` (api-client).
//!
//! Toutes les positions sont en secondes « position FILM » (0 → durée),
//! jamais en PTS : un flux transcodé parti plus loin rend la position du
//! film, décalage du flux ajouté.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::messages::WtClientMessage;

/// Précision de `position_seconds` : `Coarse` = position extrapolée d'une
/// valeur étranglée (mpv, mobile) — la boucle de dérive élargit sa zone morte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Precision {
    #[default]
    Fine,
    Coarse,
}

/// La surface de commande que chaque lecteur implémente. Une méthode
/// FACULTATIVE du port d'origine rend `None` quand le lecteur ne l'a pas.
pub trait PlayerPort {
    fn precision(&mut self) -> Precision;
    fn play(&mut self);
    fn pause(&mut self);
    fn seek_to(&mut self, seconds: f64);
    fn position_seconds(&mut self) -> f64;
    fn is_paused(&mut self) -> bool;
    /// Rattrapage doux (0,95 → 1,05).
    fn set_rate(&mut self, rate: f64);
    /// Masque la carte « épisode suivant » (refus venu d'un autre membre).
    fn cancel_auto_next(&mut self);
    /// Média courant réellement prêt (première image décodée).
    fn is_media_ready(&mut self) -> Option<bool>;
    /// Seek en cours dans le lecteur : la boucle de dérive ne recorrige pas.
    fn is_seeking(&mut self) -> Option<bool>;
    /// Posé sur `target_seconds` : plus de seek en vol, données décodables,
    /// position à la cible. Lu par la barrière avant de confirmer « prêt ».
    fn is_settled_at(&mut self, target_seconds: f64) -> Option<bool>;
    /// Appelé DANS le geste de l'utilisateur quand la lecture est demandée au
    /// serveur au lieu d'être lancée (lecture automatique de WebKit).
    fn prime_gesture(&mut self);
}

/// L'instant d'un pas du moteur. L'heure ne vient JAMAIS du système : c'est
/// l'hôte (ou le test) qui la donne.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Env {
    /// Heure murale de l'appareil (ms) — le `Date.now()` d'origine.
    pub now: f64,
    /// Horloge monotone (ms) — le `performance.now()` d'origine.
    pub perf_now: f64,
    /// Le canal vers le serveur est-il ouvert ? Fermé, un envoi est PERDU.
    pub socket_open: bool,
    /// Décalage serveur − appareil et aller-retour du meilleur échantillon
    /// d'horloge à `now` ; rien tant que l'horloge n'est pas mesurée.
    pub clock_offset_ms: Option<f64>,
    pub clock_rtt_ms: Option<f64>,
}

impl Env {
    /// L'heure du serveur estimée (décalage 0 tant qu'il n'est pas mesuré).
    pub fn server_now(&self) -> f64 {
        self.now + self.clock_offset_ms.unwrap_or(0.0)
    }
}

/// Ce que le moteur demande à son transport.
#[derive(Clone, Debug, PartialEq)]
pub enum EngineOutput {
    /// Un message de séance à envoyer (`wt:*` sur le canal Tentacle ; traduit
    /// en appel SyncPlay en direct).
    Send(WtClientMessage),
    /// Un échantillon d'horloge, tout de suite.
    SampleClock,
    /// La cadence d'échantillonnage d'horloge le temps de la séance (ms) ;
    /// rien : retour au seul maintien de connexion.
    SetClockSampling(Option<f64>),
}

/// Un pas du moteur : son instant, le lecteur (absent tant qu'il n'est pas
/// monté) et ce qui en sort.
pub struct Step<'a> {
    pub env: Env,
    pub player: Option<&'a mut dyn PlayerPort>,
    pub out: &'a mut Vec<EngineOutput>,
}

/// Envoie un message : vrai s'il est parti (canal ouvert), faux s'il est perdu.
pub(super) fn send(env: &Env, out: &mut Vec<EngineOutput>, message: WtClientMessage) -> bool {
    if env.socket_open {
        out.push(EngineOutput::Send(message));
    }
    env.socket_open
}
