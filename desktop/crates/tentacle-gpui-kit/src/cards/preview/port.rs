//! La PORTE de la vidéo d'aperçu, vue du kit : le lecteur d'aperçu vit dans une autre crate
//! (`tentacle-gpui-player`, que le kit ne connaît pas). Qui le connaît (`tentacle-gpui-browse`)
//! pose ici de quoi demander une vidéo, la montrer, la rendre. Sans porte posée, la mini-carte
//! montre son image fixe, sans vidéo.
use std::rc::Rc;

use gpui::{AnyElement, App, Corners, Global, Pixels, Size, Window};

/// Le droit d'une carte sur le lecteur d'aperçu, pour UNE source.
pub type VideoTicket = u64;

/// Ce qu'une carte demande : l'adresse et les en-têtes que le MOTEUR donne, où commencer, le
/// son, et la taille FINALE du cadre vidéo avec ses coins.
pub struct VideoRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub start_seconds: f64,
    pub muted: bool,
    pub volume: f64,
    pub size: Size<Pixels>,
    pub corners: Corners<Pixels>,
}

/// Ce que le lecteur dit à la carte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoEvent {
    /// La source est OUVERTE (le premier fragment est lu) : la mini-carte peut se montrer sur son
    /// image fixe, la vidéo la rejoindra (`VideoFragment` de la machine, D-5).
    Loaded,
    /// La première image de cette source est là.
    FirstFrame,
    Ended,
    Failed,
    /// Une autre carte a pris le lecteur.
    Preempted,
    /// La vidéo n'est plus peinte (sa carte n'est plus dessinée, la fenêtre est cachée) : la porte
    /// a rendu le ticket d'elle-même.
    Unseen,
}

/// L'écouteur d'une demande : les avis du lecteur pour ce ticket.
pub type VideoListener = Box<dyn Fn(VideoEvent, &mut App)>;

/// Ce que la porte sait faire. Une demande rend son ticket ; les avis reviennent par `on_event`.
pub trait PreviewPort {
    /// Préchauffe le lecteur (au premier survol, avant le délai) : rien ne joue.
    fn warm(&self, cx: &mut App);
    fn request(&self, request: VideoRequest, on_event: VideoListener, window: &Window, cx: &mut App) -> VideoTicket;
    /// L'élément vidéo (il remplit son parent) ; `None` si la carte n'est plus propriétaire.
    fn element(&self, ticket: VideoTicket, cx: &mut App) -> Option<AnyElement>;
    fn set_muted(&self, ticket: VideoTicket, muted: bool, cx: &mut App);
    /// Une vraie pause (la vidéo préchargée tenue sur sa première image avant d'être montrée).
    fn set_paused(&self, ticket: VideoTicket, paused: bool, cx: &mut App);
    fn set_volume(&self, ticket: VideoTicket, volume: f64, cx: &mut App);
    /// Rend le lecteur : la vidéo s'arrête, plus rien n'est peint.
    fn release(&self, ticket: VideoTicket, cx: &mut App);
}

struct InstalledPort(Rc<dyn PreviewPort>);

impl Global for InstalledPort {}

/// Pose la porte (une fois, par la crate qui connaît le lecteur d'aperçu).
pub fn install(port: Rc<dyn PreviewPort>, cx: &mut App) {
    cx.set_global(InstalledPort(port));
}

/// La porte posée, s'il y en a une.
pub fn port(cx: &App) -> Option<Rc<dyn PreviewPort>> {
    cx.try_global::<InstalledPort>().map(|installed| installed.0.clone())
}
