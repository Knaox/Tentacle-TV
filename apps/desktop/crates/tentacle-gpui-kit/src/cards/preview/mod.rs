//! L'APERÇU de bande-annonce au survol d'une carte : après le délai réglé (pointeur arrêté sur la carte), l'IMAGE de
//! la carte devient la vidéo, et rien d'autre ne change (`view`). QUAND demander, QUAND montrer : la machine du moteur
//! (`discovery::preview`) ; la vidéo : le lecteur d'aperçu, par la porte (`port`).
//!
//! - `drive` : le pilote (messages → machine du moteur → pas suivant, sa seule minuterie) ;
//! - `apply` : la carte comme hôte (son sujet — un titre Jellyfin, ou une clé TMDB —, son flux, sa place) ;
//! - `view` : la vidéo sur sa carte ; `mute`, `metrics`, `volume` : le bouton du son ; `motion` : les temps ;
//!   `panel` : le rond d'un geste ;
//! - `card_sound` : son son ;
//! - `host`, `video` : ce qu'un pas de la machine applique, et le contrat de qui la porte ;
//! - `port` : la porte de la vidéo ;
//! - `controls` : les zones de commande (plateau, étoiles), où l'aperçu ne part jamais.
pub(super) mod apply;
pub mod ask;
mod card_sound;
pub mod controls;
pub mod drive;
pub mod gates;
pub mod host;
mod idle;
mod leave;
pub mod metrics;
pub mod motion;
mod mute;
pub mod panel;
pub mod port;
pub mod sound;
pub mod subject;
pub mod trace;
mod video;
mod view;
pub mod volume;
pub mod warm;
