//! L'APERÇU de bande-annonce au survol d'une carte — `components/cards/preview/` du web : après
//! le délai réglé (pointeur arrêté sur la carte), la mini-carte grandit depuis sa carte et joue
//! la bande-annonce DANS son cadre. QUAND demander, QUAND montrer : la machine du moteur
//! (`discovery::preview`) ; la vidéo : le lecteur d'aperçu, par la porte (`port`).
//!
//! - `drive` : le pilote (messages → machine du moteur → pas suivant, sa seule minuterie) ;
//! - `apply` : ce que la carte applique d'un pas (flux, bandeau, place, vidéo, mini-carte) ;
//! - `mini`, `panel`, `metrics`, `motion` : le dessin de la mini-carte, ses cotes, ses temps ;
//! - `view` : la mini-carte posée sur sa carte ;
//! - `port` : la porte de la vidéo.
mod apply;
pub mod ask;
pub mod drive;
pub mod gates;
mod leave;
pub mod lines;
pub mod metrics;
pub mod mini;
pub mod motion;
pub mod panel;
pub mod port;
pub mod sound;
mod still;
pub mod subject;
pub mod trace;
mod view;
pub mod volume;
pub mod warm;
