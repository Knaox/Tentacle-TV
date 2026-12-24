//! Ce que GPUI ne sait pas peindre et que plusieurs zones partagent, CALCULÉ en texture : la lueur
//! de raccord d'une scène (`glow`), les lumières du fond des pages (`ambient`) ; ou PEINT en tranches : le
//! dégradé d'un geste principal (`action_fill`), la matière d'une plaque sans verre (`frost`).
pub mod action_fill;
pub mod ambient;
pub mod frost;
pub mod glow;
pub mod scene_veil;
pub mod shore;
pub(crate) mod slices;
