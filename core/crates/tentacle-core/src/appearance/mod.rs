//! L'APPARENCE : la peau de l'app (cinq nombres, une palette), les thèmes prêts et leur code à partager, le
//! choix de chaque profil, les couleurs tirées d'une image, et le mélange entre le thème et le film.
//!
//! Tout est PUR, sauf `door` (la porte) et `picture::memory` (ce qui est retenu). Le bureau appelle les
//! mêmes règles en fonction, pendant le dessin ; un téléphone les demande par lot (`appearance.looks`) et
//! reçoit des couleurs sRGB prêtes : aucune app ne calcule une couleur.
mod action;
pub mod choice;
mod color;
mod colors;
mod door;
mod handheld;
mod look;
pub mod oklch;
mod paint;
mod palette;
pub mod picture;
mod skin;
pub mod themes;
mod views;

#[cfg(test)]
mod contrast_tests;
#[cfg(test)]
mod door_tests;
#[cfg(test)]
mod palette_tests;

pub use action::Action;
pub use color::Srgb;
pub use colors::{ActionFill, Colors, Material, Schemes};
pub use door::pixels_of;
pub use door::{AppearanceAnswer, AppearanceIntent, handle};
pub use handheld::Handheld;
pub use look::{FilmMode, Look, Place, scene_edge};
pub use palette::Palette;
pub use picture::memory::MIGRATIONS;
pub use skin::Skin;
pub use views::*;
