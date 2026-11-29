//! Ce que la fiche PEINT elle-même, faute de l'avoir dans GPUI ou dans le kit : les voiles à
//! plusieurs arrêts (`gradient`, `scrim`) et ses images cadrées (`art`). La lueur de raccord est au kit
//! (`tentacle_gpui_kit::paint::glow`), partagée avec la bannière d'une bibliothèque.
pub mod art;
pub mod gradient;
#[cfg(test)]
mod gradient_tests;
pub mod scrim;
