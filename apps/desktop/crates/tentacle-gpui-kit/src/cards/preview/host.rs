//! L'HÔTE d'un aperçu — ce qui porte la machine : la carte (`TitleCard`), que son titre soit dans la bibliothèque
//! ou non. Le pilote (`drive.rs`) et ce qu'un pas applique (`video.rs`) ne connaissent que ce contrat : UNE machine,
//! UN lecteur. Seuls changent le sujet (un titre Jellyfin, une clé TMDB) et la demande de son flux (`apply.rs`).
use gpui::Context;

use super::drive::PreviewDrive;
use crate::cards::Tween;

pub trait PreviewHost: Sized + 'static {
    /// Le pilote, s'il est né.
    fn preview_drive(&mut self) -> Option<&mut PreviewDrive>;
    /// Le nom de l'aperçu dans la trace (`TENTACLE_PREVIEW_TRACE`).
    fn preview_key(&self) -> String;
    /// La clé du titre dans la mémoire des réponses (`CardShared`) : un identifiant Jellyfin, ou
    /// la clé TMDB d'un titre hors bibliothèque (« movie:603 »).
    fn preview_subject(&self) -> String;
    /// Demande le flux de ce cycle (ou reprend la réponse gardée) ; la réponse revient au pilote.
    fn fetch_preview(&mut self, cycle: f64, retries: f64, at: f64, cx: &mut Context<Self>);
    /// Le bandeau et la place de la mini-carte, demandés au moteur (la carte a pu défiler).
    fn prepare_preview(&mut self, cx: &mut Context<Self>);
    /// La transition de la mini-carte (0 rangée, 1 montrée).
    fn preview_mini(&mut self) -> &mut Tween;
    /// Demandée par un geste : ni réglage du survol, ni délai.
    fn preview_asked(&self) -> bool {
        false
    }
    /// Un pas vient d'être appliqué (la carte relit ce que son survol montre).
    fn preview_stepped(&mut self) {}
    /// L'aperçu a été refusé (la souris n'est pas sur l'app) : l'hôte n'est plus engagé, un mouvement le relance.
    fn preview_refused(&mut self) {}
    /// Le lecteur ne voit plus la vidéo peinte (la porte a déjà rendu le ticket).
    fn preview_lost_sight(&mut self, cx: &mut Context<Self>);
}
