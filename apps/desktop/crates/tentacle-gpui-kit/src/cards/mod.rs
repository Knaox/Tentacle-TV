//! Les cartes d'un titre et leur survol (plateau, marqueurs, mini-carte d'aperçu) — session `parcourir`.
//!
//! Toute carte d'un titre de la bibliothèque rend le MÊME modèle, celui du moteur (`CardModel`,
//! `CardOverlay`) : au repos les marqueurs, au survol le voile, les étoiles et le plateau dans
//! l'ordre partagé. Deux formats : l'affiche 2:3 (le clic ouvre la fiche) et la vignette 16:9 (le
//! clic lance la lecture). Dans une rangée, l'affiche S'OUVRE (`open`).
//!
//! ```ignore
//! use tentacle_gpui_kit::cards::{CardShape, TitleCard};
//! let card = cx.new(|cx| TitleCard::new(model, CardShape::Poster, cx));
//! card.update(cx, |card, cx| card.set_width(px(210.0), cx));
//! div().child(card.clone())
//! ```
pub mod ask;
pub(crate) mod away;
mod builders;
mod caption;
mod card;
pub mod clip;
mod context_menu;
mod engage;
pub mod external_tray;
mod face;
pub mod frame;
mod gestures;
pub mod hover;
mod hover_group;
pub mod keep_mark;
pub mod markers;
mod meta_chips;
pub mod open;
pub mod opening;
mod origin;
mod overlay_set;
mod pointer;
mod prefetch;
pub mod preview;
mod series;
pub mod shared;
pub mod sizes;
pub mod stars;
pub mod tip;
pub mod tray;
mod tray_button;
pub mod tween;
mod view;

pub use caption::card_title;
pub use card::{CardCaption, CardDismissed, CardShape, TitleCard};
pub use origin::{DetailOrigin, set_detail_origin, take_detail_origin};
pub use prefetch::keep_offline;
pub use sizes::CardSize;
pub use tween::Tween;
