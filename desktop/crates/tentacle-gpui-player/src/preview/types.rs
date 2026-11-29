//! Ce qu'une carte demande au lecteur d'aperçu, et ce qu'il lui dit.

use gpui::{Corners, Pixels, Size};

use crate::contract::StreamHeader;

/// Le droit d'une carte sur le lecteur d'aperçu, pour UNE source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PreviewTicket(pub(crate) u64);

pub struct PreviewRequest {
    /// L'adresse que le MOTEUR donne (le relais du serveur), et ses en-têtes.
    pub url: String,
    pub headers: Vec<StreamHeader>,
    pub start_seconds: f64,
    /// Le réglage « Son des aperçus » ; un banc est toujours muet.
    pub muted: bool,
    /// 0 à 1.
    pub volume: f64,
    /// La taille FINALE du cadre vidéo, en points (mpv rend à cette taille × l'échelle de l'écran).
    pub size: Size<Pixels>,
    /// Les coins du cadre vidéo.
    pub corners: Corners<Pixels>,
    /// > 1 : zoom centré qui rogne les bandes noires incrustées (`--pv-video-crop`).
    pub crop: f32,
}

/// Ce que le lecteur d'aperçu dit à la carte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvent {
    /// La première image de CETTE source est là (peinte à la prochaine image de la fenêtre).
    FirstFrame {
        ticket: PreviewTicket,
    },
    Ended {
        ticket: PreviewTicket,
    },
    /// Adresse refusée, format illisible, libmpv absente.
    Failed {
        ticket: PreviewTicket,
    },
    /// Une autre carte a pris le lecteur.
    Preempted {
        ticket: PreviewTicket,
    },
}

/// mpv a OUVERT la source de ce ticket (`MPV_EVENT_FILE_LOADED` après NOTRE `loadfile` : le
/// démultiplexeur a lu le premier segment) — le `VideoFragment` de la machine du moteur (D-5).
/// Un avis À PART de `PreviewEvent` (`cx.subscribe` sur ce type) : il s'ajoute sans casser les
/// `match` des cartes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreviewLoaded {
    pub ticket: PreviewTicket,
}

/// Bancs : ce que le lecteur d'aperçu a fait depuis sa naissance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreviewStats {
    /// Cœurs de mpv créés (1 tant que le lecteur reste chaud).
    pub cores_created: u64,
    /// Images rendues par mpv (porte ouverte), reçues par l'interface, peintes par GPUI.
    pub rendered: u64,
    pub received: u64,
    pub painted: u64,
    pub alive: bool,
}

pub(super) struct Owner {
    pub ticket: PreviewTicket,
    pub corners: Corners<Pixels>,
    /// mpv a pris NOTRE `loadfile` (ce qui arrive ensuite concerne cette source).
    pub accepted: bool,
    pub showing: bool,
    pub position: Option<f64>,
}
