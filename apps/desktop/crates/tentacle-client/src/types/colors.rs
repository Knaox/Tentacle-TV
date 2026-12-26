//! Domaine `appearance` : la peau, les thèmes, les couleurs d'une image. Les couleurs se lisent PENDANT le
//! dessin, à chaque image d'un passage : le kit appelle ces règles en fonction (`theme/`), lui seul. Un client
//! qui n'est pas en Rust demande les mêmes par la porte (`appearance.looks`).
//!
//! Ce fichier ne porte pas le nom du domaine : il réexporte le MODULE `appearance`, et le sien le masquerait.

pub use tentacle_core::appearance;
pub use tentacle_core::appearance::{AppearanceAnswer, AppearanceIntent};
