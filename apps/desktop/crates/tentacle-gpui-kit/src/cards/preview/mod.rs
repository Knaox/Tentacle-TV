//! L'APERÇU de bande-annonce au survol d'une carte — `components/cards/preview/` du web : après
//! le délai réglé (pointeur arrêté sur la carte), la mini-carte grandit depuis sa carte et joue
//! la bande-annonce DANS son cadre. QUAND demander, QUAND montrer : la machine du moteur
//! (`discovery::preview`) ; la vidéo : le lecteur d'aperçu, par la porte (`port`).
//!
//! - `drive` : le pilote (messages → machine du moteur → pas suivant, sa seule minuterie) ;
//! - `apply` : la carte de bibliothèque comme hôte (son sujet, son flux, son bandeau, sa place) ;
//! - `mini`, `panel`, `metrics`, `motion` : le dessin de la mini-carte, ses cotes, ses temps ;
//! - `view` : la mini-carte posée sur sa carte ;
//! - `host`, `video` : le contrat d'un HÔTE (carte de bibliothèque, case d'extension) et ce
//!   qu'un pas applique pour tout hôte ;
//! - `port` : la porte de la vidéo ;
//! - `external` : l'aperçu d'une case d'EXTENSION (un titre TMDB, `subject`) ;
//! - `controls` : les zones de commande (plateau, étoiles), où l'aperçu ne part jamais.
pub(super) mod apply;
pub mod ask;
mod card_sound;
pub mod controls;
pub mod drive;
pub mod external;
pub mod gates;
pub mod host;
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
mod video;
mod view;
pub mod volume;
pub mod warm;
