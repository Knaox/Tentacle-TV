//! LA CARTE QUI S'OUVRE (« Mue ») : dans une rangée, l'affiche survolée s'ouvre en 16:9 à sa hauteur —
//! son image, puis son titre, ses faits, son résumé, ses gestes, aux couleurs de SON film — et ses
//! voisines s'écartent vraiment : elle prend sa place dans la rangée, elle ne recouvre rien. Puis sa
//! bande-annonce s'y joue en pleine carte (`preview`).
//!
//! - `geometry` : sa largeur (UNE constante), le défilement qui la montre entière. Pur.
//! - `turn` : laquelle est ouverte. Une seule dans l'app, et le relais de l'une à l'autre d'un trait.
//! - `setting` : « Ouvrir la carte au survol », gardé sur l'appareil. Coupé, l'affiche garde son plateau.
//! - `flap` : le volet. `gestures` : ses boutons, ceux de la vidéo, ceux d'une affiche de grille.
//!
//! - `line` : dans une grille, la ligne se déroule de même, sur des colonnes entières.
//!
//! Ailleurs (un mur aux lignes décalées, le réglage éteint), l'affiche se lève et montre son plateau.
mod card;
pub use card::open_index;
pub mod flap;
pub mod geometry;
pub mod gestures;
pub mod line;
pub mod setting;
pub mod turn;

use std::time::Duration;

/// Le pointeur posé tant de temps sur une affiche l'ouvre.
pub const DWELL: Duration = Duration::from_millis(240);
/// Dans une grille, un peu plus : on la traverse sans tout faire bouger.
pub const GRID_DWELL: Duration = Duration::from_millis(400);
/// Une carte déjà ouverte : la voisine prend le relais plus vite.
pub const RELAY: Duration = Duration::from_millis(140);
pub const GRID_RELAY: Duration = Duration::from_millis(240);
/// Le pointeur parti, elle se referme après ce répit (l'écart entre deux cartes se traverse).
pub const GRACE: Duration = Duration::from_millis(120);
/// L'ouverture (`.card`, `transition: width .42s`).
pub const OPENING: Duration = Duration::from_millis(420);
