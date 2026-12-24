//! L'HABILLAGE du lecteur, celui de la « Mue » : le retour et le titre en haut, la barre de lecture et les
//! ronds d'encre en bas, un seul style de panneau, les témoins, l'attente, la fin, les pannes. La scène
//! (`stage/`) tient l'état et les gestes ; ici, seulement ce qui se DESSINE et les règles pures de
//! présentation. Tout est en graphite (`tokens.rs`) : jamais du violet sur une vidéo.

pub mod buttons;
pub mod chapters;
pub mod drawn;
pub mod episodes;
pub mod final_card;
pub mod flash;
pub mod format;
pub mod loading;
pub mod media_missing;
pub mod overlay;
pub mod panel;
pub mod peek;
pub mod poster;
pub mod presence;
pub mod problem_details;
pub mod problem_screen;
pub mod quality;
pub mod row;
pub mod scrim;
pub mod season_strip;
pub mod spinner;
pub mod stars;
pub mod still;
pub mod still_watching;
pub mod timeline;
pub mod tip;
pub mod tokens;
pub mod top;
pub mod track;
pub mod volume;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{Bounds, Pixels, Size};

pub use presence::Presence;

/// Ce que l'habillage montre : l'état du lecteur et de la séance, lu une fois par image. Ce qui ne
/// change qu'avec le titre (son nom, ses chapitres) est à part (`stage/film.rs`).
#[derive(Clone, Debug)]
pub struct View {
    /// L'aire du lecteur, en points.
    pub size: Size<Pixels>,
    pub paused: bool,
    pub position: f64,
    pub duration: f64,
    /// La fin de la plage chargée autour de la position, en fraction de la durée.
    pub buffered: f32,
    pub volume: f64,
    pub muted: bool,
    pub fullscreen: bool,
    /// Lu depuis un fichier gardé sur l'appareil.
    pub local: bool,
    pub has_previous: bool,
    pub has_next: bool,
    pub has_settings: bool,
    pub has_episodes: bool,
    pub subtitles_on: bool,
    pub pip: bool,
    pub rate: f64,
}

impl View {
    /// La fraction lue (0 à 1) ; pendant un glisser, celle du doigt.
    pub fn progress(&self, scrub: Option<f32>) -> f32 {
        if let Some(scrub) = scrub {
            return scrub.clamp(0.0, 1.0);
        }
        if self.duration > 0.0 {
            (self.position / self.duration).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }
}

/// Un panneau ouvert au-dessus des ronds de droite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Settings,
    Episodes,
    Speed,
}

/// L'état de l'habillage (ce que la scène retient d'une image à l'autre).
pub struct ChromeState {
    pub presence: Presence,
    /// Chaque geste réarme le masquage : un minuteur dépassé s'écarte.
    pub wake_epoch: u64,
    pub panel: Option<Panel>,
    /// Le pointeur est sur la barre de progression : la fraction survolée.
    pub hover: Option<f32>,
    /// La dernière fraction visée : la barre s'affine d'où elle était quand le pointeur s'en va.
    pub last_aim: Option<f32>,
    /// Un glisser est en cours sur la barre : la fraction du doigt, et si la lecture jouait.
    pub scrub: Option<(f32, bool)>,
    /// Le curseur du volume est déplié.
    pub volume_open: bool,
    /// Un glisser est en cours sur le curseur du volume.
    pub volume_drag: bool,
    /// Le cadre du curseur du volume, relevé à chaque image dessinée (le glisser s'y repère).
    pub volume_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// La règle des témoins de lecture, le témoin en cours (genre, naissance), la pilule de saut
    /// (cumul, dernière frappe).
    pub flash_rule: flash::FlashState,
    pub flash: Option<(flash::FlashKind, Instant)>,
    pub skip: Option<(f64, Instant)>,
    /// La vignette de survol : la seconde demandée au moteur, la case qu'il a rendue.
    pub trick_second: Option<i64>,
    pub trick_frame: Option<peek::TrickFrame>,
    /// Les planches du titre lu (sa clé, la première case de chacune), gardées décodées (H-24).
    pub trick_sheets: Option<(String, Vec<peek::TrickFrame>)>,
    /// Le menu dessiné à l'image d'avant, et celui qui s'efface (depuis quand) : sa sortie.
    pub panel_shown: std::cell::Cell<Option<Panel>>,
    pub panel_leaving: std::cell::Cell<Option<(Panel, Instant)>>,
    /// Le dernier état du lecteur dessiné : un pas qui ne se voit pas ne redessine rien.
    pub drawn: drawn::Drawn,
}

impl ChromeState {
    pub fn new(now: Instant) -> Self {
        Self {
            presence: Presence::new(true, now),
            wake_epoch: 0,
            panel: None,
            hover: None,
            last_aim: None,
            scrub: None,
            volume_open: false,
            volume_drag: false,
            volume_bounds: Rc::default(),
            flash_rule: flash::FlashState::default(),
            flash: None,
            skip: None,
            trick_second: None,
            trick_frame: None,
            trick_sheets: None,
            panel_shown: std::cell::Cell::new(None),
            panel_leaving: std::cell::Cell::new(None),
            drawn: drawn::Drawn::default(),
        }
    }
}
