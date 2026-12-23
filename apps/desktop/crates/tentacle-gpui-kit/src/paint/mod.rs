//! Ce que GPUI ne sait pas peindre et que plusieurs zones partagent, CALCULÉ en texture : la lueur
//! de raccord d'une scène (`glow`), le fond d'ambiance des pages (`ambient`).
pub mod action_fill;
pub mod ambient;
pub mod glow;
