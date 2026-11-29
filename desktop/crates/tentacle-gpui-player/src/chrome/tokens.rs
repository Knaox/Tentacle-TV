//! Les JETONS du lecteur de la référence (`--lg-player-*`, `components/player/glass/playerGlass.css`
//! et `playerGlassDim.css`) : mesures, encre, voiles, mouvements. Le lecteur est une surface
//! SOMBRE dans les deux schémas (posé sur la vidéo) : ces valeurs ne suivent pas le thème — ce
//! sont celles que la feuille du composant écrit en dur.

use std::time::Duration;

use std::sync::Arc;

use gpui::{FontFeatures, Pixels, Rgba, px};
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};

/// `--lg-player-edge` : la marge haute et basse de l'habillage.
pub const EDGE: Pixels = px(20.0);
/// `--lg-player-inline` : la marge de côté.
pub const INLINE: Pixels = px(24.0);
/// `--lg-player-gap` : entre le rond de sortie et le titre.
pub const GAP: Pixels = px(12.0);
/// `--lg-player-row-gap` : entre la barre et la rangée, entre les capsules.
pub const ROW_GAP: Pixels = px(10.0);
/// `--lg-player-orb` : le rond de sortie.
pub const ORB: Pixels = px(44.0);
/// `--lg-player-caps-height`, `-caps-button`, `-caps-pad`, `-caps-gap` : une capsule.
pub const CAPS_HEIGHT: Pixels = px(50.0);
pub const CAPS_BUTTON: Pixels = px(40.0);
pub const CAPS_PAD: Pixels = px(5.0);
pub const CAPS_GAP: Pixels = px(2.0);
/// `--lg-player-timeline-height`, `-track-height`, `-track-hover-scale` : la barre de progression.
pub const TIMELINE_HEIGHT: Pixels = px(18.0);
pub const TRACK_HEIGHT: f32 = 4.0;
pub const TRACK_HOVER_SCALE: f32 = 1.7;
/// `.lgp-scrub__thumb` : 14 px.
pub const THUMB: f32 = 14.0;
/// `--lg-player-scrim-top`, `-scrim-bottom` : la hauteur des voiles.
pub const SCRIM_TOP: Pixels = px(160.0);
pub const SCRIM_BOTTOM: Pixels = px(260.0);
/// `--lg-player-scrim-0/1/2` : l'opacité du voile au bord, à 42 %, à 72 % (0 au bout).
pub const SCRIM_STOPS: [(f32, f32); 4] = [(0.0, 0.78), (0.42, 0.72), (0.72, 0.3), (1.0, 0.0)];
/// `--lg-player-radius-panel`, `-radius-row` : un menu, une de ses lignes.
pub const RADIUS_PANEL: Pixels = px(22.0);
pub const RADIUS_ROW: Pixels = px(12.0);

/// `--lg-player-mat-enter-ms`, `-mat-exit-ms` : l'apparition et la sortie des formes.
pub const ENTER: Duration = Duration::from_millis(340);
pub const EXIT: Duration = Duration::from_millis(180);
/// `--lg-player-stagger-ms` : le décalage d'une forme à la suivante (`--lgp-order`).
pub const STAGGER: Duration = Duration::from_millis(30);
/// `--lg-player-mat-start` : `calc(20ms + 8ms)`.
pub const ENTER_START: Duration = Duration::from_millis(28);
/// `--lg-player-nude-shift` : la montée d'une forme à l'apparition.
pub const NUDE_SHIFT: f32 = 6.0;
/// `--lg-player-settle-ms` : la barre qui s'épaissit, la poignée qui paraît.
pub const SETTLE: Duration = Duration::from_millis(275);
/// `--lg-duration-hover` (jetons du verre) : le fond d'un bouton d'encre au survol, 180 ms.
pub const LG_HOVER: Duration = Duration::from_millis(180);
/// `useControlsAutoHide` : les commandes s'effacent après 3 s sans geste, en lecture.
pub const HIDE_AFTER: Duration = Duration::from_millis(3000);

/// `--lg-player-fg` : le blanc des glyphes et des textes.
pub fn fg() -> Rgba {
    hex(0xFFFFFF)
}

/// `--lg-player-fg-2` : le texte secondaire (sous-titre de l'en-tête, détails d'une ligne).
pub fn fg_2() -> Rgba {
    hex(0xD4D4DA)
}

/// L'encre des commandes : `.lgp-surface[data-lgp-variant="ink"]::before` — `rgb(24 24 27)` à 0,74.
pub fn ink() -> Rgba {
    hex_alpha(0x18181B, 0.74)
}

/// `LoadingBackButton:hover` : l'encre pleine (`hover:bg-[#18181B]`).
pub fn ink_solid() -> Rgba {
    hex(0x18181B)
}

/// `.lgp-btn--main` : le voile clair de lecture / pause (`rgb(255 255 255 / 0.16)`), aussi un bouton ouvert.
pub fn veil_main() -> Rgba {
    hex_alpha(0xFFFFFF, 0.16)
}

/// `.lgp-caps .lgp-btn:hover` : `rgb(255 255 255 / 0.14)`.
pub fn veil_hover() -> Rgba {
    hex_alpha(0xFFFFFF, 0.14)
}

/// `.lgp-caps .lgp-btn--main:hover` : `rgb(255 255 255 / 0.26)`.
pub fn veil_main_hover() -> Rgba {
    hex_alpha(0xFFFFFF, 0.26)
}

/// `--lg-player-track`, `-track-buffer` : le rail et le tampon de la barre.
pub fn track() -> Rgba {
    hex_alpha(0xFFFFFF, 0.3)
}

pub fn track_buffer() -> Rgba {
    hex_alpha(0xFFFFFF, 0.45)
}

/// `--lg-player-progress-fill` : `linear-gradient(90deg, #A78BFA, #F472B6)`.
pub fn progress_fill() -> (Rgba, Rgba) {
    (hex(0xA78BFA), hex(0xF472B6))
}

/// `--lg-player-trickplay-time-dim` : le fond de la bulle du temps survolé.
pub fn time_dim() -> Rgba {
    hex_alpha(0x000000, 0.6)
}

/// Le noir d'un voile, à l'opacité donnée (`.lgp-scrim__stop`, `bg-black/NN`).
pub fn black(alpha: f32) -> Rgba {
    hex_alpha(0x000000, alpha)
}

/// `--lg-player-ease-enter` / `-mat-enter-ease` : `cubic-bezier(.2, .9, .3, 1)`.
pub fn ease_enter() -> impl Fn(f32) -> f32 + Clone {
    theme::cubic_bezier(0.2, 0.9, 0.3, 1.0)
}

/// `--lg-player-ease-exit` / `-mat-exit-ease` : `cubic-bezier(.4, 0, 1, 1)`.
pub fn ease_exit() -> impl Fn(f32) -> f32 + Clone {
    theme::cubic_bezier(0.4, 0.0, 1.0, 1.0)
}

/// `font-variant-numeric: tabular-nums` (`.lgp-time`) : les chiffres à chasse fixe.
pub fn tabular_nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
