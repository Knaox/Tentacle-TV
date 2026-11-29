//! Le DÉCOR d'une bannière (`HeroBillboard` de la référence, sans son contenu) — commun à l'accueil, à
//! « Pour vous » et à l'accueil hors ligne : le cadre, le halo flouté, le fond et son travelling, le fondu
//! enchaîné qui attend l'image suivante (`useLoadedSlide`), les voiles et le filet. Chaque page pose SON
//! contenu (sur-titre, logo ou titre, faits, synopsis, boutons) dans le cadre.
//!
//! ```ignore
//! use tentacle_gpui_kit::motion::billboard::{self, HeroStage, StageSlide};
//! let stage = cx.new(HeroStage::new);
//! stage.update(cx, |stage, cx| stage.show(StageSlide { key, image_url, halo_url }, cx));
//! let frame = billboard::frame_size(window);
//! billboard::section(stage.read(cx), frame, vec![contenu.into_any_element()], window)
//! ```
mod backdrop;
pub mod layers;
mod stage;
pub mod timing;

pub use stage::{HeroStage, StageSlide, TravelEnded, frame_size, section};
