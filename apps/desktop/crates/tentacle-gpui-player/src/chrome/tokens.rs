//! Les JETONS du lecteur de la « Mue » (`app.css`, « Lecteur ») : mesures, encres, mouvements. Le
//! lecteur est sombre dans les deux schémas (il se pose sur la vidéo) et NEUTRE : du graphite,
//! jamais du violet. Ces valeurs ne suivent donc ni le thème ni le film ; la seule couleur est
//! celle du film (`vivid`), pour une coche ou l'épisode en cours.

use std::sync::Arc;
use std::time::Duration;

use gpui::{FontFeatures, FontWeight, Pixels, Rgba, Window, px};
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};

/// `.play .hd` : l'en-tête, à 28 des côtés, à 24 du haut ; 16 entre le retour et le titre.
pub const HEAD_INLINE: Pixels = px(28.0);
pub const HEAD_TOP: Pixels = px(24.0);
pub const HEAD_GAP: Pixels = px(16.0);
/// `.play .ft` : le pied, à 34 des côtés, à 26 du bas. Le ruban va d'une de ces marges à l'autre.
pub const INLINE: Pixels = px(34.0);
pub const EDGE: Pixels = px(26.0);
/// `.btn.r.big` : un rond, et l'écart d'un rond au suivant.
pub const ROUND: Pixels = px(52.0);
pub const ROUND_GAP: Pixels = px(8.0);
/// `.tl` : la zone de la barre, et l'écart qui la sépare des ronds.
pub const TIMELINE_HEIGHT: Pixels = px(42.0);
pub const ROW_GAP: Pixels = px(8.0);
/// `.tl .rb`, `.tl:hover .rb` : le ruban au repos, sous le pointeur.
pub const RIBBON_HEIGHT: (f32, f32) = (16.0, 34.0);
/// La barre ordinaire (« Ruban de couleurs » coupé, bande-annonce) : le rail, son survol, sa poignée.
pub const TRACK_HEIGHT: (f32, f32) = (4.0, 7.0);
pub const THUMB: f32 = 14.0;
/// `.side` : un panneau, à 28 du bord, au-dessus du pied.
pub const PANEL_WIDTH: Pixels = px(340.0);
pub const PANEL_RADIUS: Pixels = px(22.0);
pub const PANEL_PAD: Pixels = px(18.0);
/// `#skp` : ce qui flotte au-dessus du pied (« Passer le générique »).
pub const FLOAT_BOTTOM: f32 = 150.0;

/// L'apparition des formes, leur sortie, le décalage de l'une à la suivante, leur montée.
pub const ENTER: Duration = Duration::from_millis(340);
pub const EXIT: Duration = Duration::from_millis(180);
pub const STAGGER: Duration = Duration::from_millis(30);
pub const ENTER_START: Duration = Duration::from_millis(28);
pub const RISE: f32 = 6.0;
/// `.tl .rb{transition:height .22s}` : le ruban qui s'épaissit, le volume qui s'ouvre.
pub const LIFT: Duration = Duration::from_millis(220);
/// `.btn{transition:background .16s}`.
pub const HOVER: Duration = Duration::from_millis(160);
/// Les commandes s'effacent après 3 s sans geste, en lecture (`useControlsAutoHide`).
pub const HIDE_AFTER: Duration = Duration::from_millis(3000);

/// `.opt{font-weight:550}` : une ligne de panneau.
pub const WEIGHT_550: FontWeight = FontWeight(550.0);

/// `.side{bottom:128px}` : la marge, les ronds, l'écart, la zone de la barre.
pub fn panel_bottom() -> Pixels {
    EDGE + ROUND + ROW_GAP + TIMELINE_HEIGHT
}

/// Le haut de l'en-tête : 24 du bord ; sur macOS en fenêtre, sous les feux.
pub fn head_top(window: &Window) -> Pixels {
    if window.is_fullscreen() {
        HEAD_TOP
    } else {
        HEAD_TOP.max(theme::BAND_HEIGHT)
    }
}

/// `--ink`, `--ink2`, `--ink3` sur une vidéo : le texte, et ses deux tons plus discrets.
pub fn fg() -> Rgba {
    hex(0xFFFFFF)
}

pub fn fg_2() -> Rgba {
    hex_alpha(0xFFFFFF, 0.84)
}

pub fn fg_3() -> Rgba {
    hex_alpha(0xFFFFFF, 0.66)
}

/// `.inkb` : l'encre d'un rond, et sous le pointeur.
pub fn ink() -> Rgba {
    hex_alpha(0x101012, 0.78)
}

pub fn ink_hover() -> Rgba {
    hex_alpha(0x29292B, 0.9)
}

/// L'encre d'un panneau sans verre : on y LIT, et GPUI ne sait pas flouter la vidéo dessous.
pub fn ink_deep() -> Rgba {
    hex_alpha(0x141416, 0.9)
}

/// `.opt:hover`, `.fill2` : le voile d'une ligne survolée, d'une puce au repos.
pub fn veil() -> Rgba {
    hex_alpha(0xFFFFFF, 0.1)
}

pub fn veil_strong() -> Rgba {
    hex_alpha(0xFFFFFF, 0.2)
}

/// `.play .shade` : le noir des voiles (`oklch(.12 …)`), à l'opacité donnée.
pub fn shade(alpha: f32) -> Rgba {
    hex_alpha(0x060607, alpha)
}

/// Le geste principal sur une vidéo (`ButtonVariant::White` du kit) : blanc, encre dessus.
pub fn white_hover() -> Rgba {
    hex(0xE4E4E8)
}

pub fn on_white() -> Rgba {
    hex(0x131315)
}

/// Les teintes que l'œil nomme « violet » ou « mauve » : jamais sur la vidéo (règle du 14/10).
const VIOLETS: std::ops::RangeInclusive<f32> = 272.0..=345.0;

/// La couleur VIVE du film — une coche, l'épisode en cours. Blanche tant qu'aucun film n'a donné la
/// sienne, et quand la sienne est un violet.
pub fn vivid() -> Rgba {
    neutral_if_violet(theme::in_scope(theme::Scope::Video, || theme::palette().accent))
}

fn neutral_if_violet(color: Rgba) -> Rgba {
    let seen = theme::oklch::lch(color);
    if seen.chroma < 0.02 || VIOLETS.contains(&seen.hue.rem_euclid(360.0)) {
        fg()
    } else {
        color
    }
}

/// L'entrée et la sortie des formes.
pub fn ease_enter() -> impl Fn(f32) -> f32 + Clone {
    theme::cubic_bezier(0.2, 0.9, 0.3, 1.0)
}

pub fn ease_exit() -> impl Fn(f32) -> f32 + Clone {
    theme::cubic_bezier(0.4, 0.0, 1.0, 1.0)
}

/// `--ease` de la maquette : `cubic-bezier(.23, 1, .32, 1)`.
pub fn ease_lift() -> impl Fn(f32) -> f32 + Clone {
    theme::cubic_bezier(0.23, 1.0, 0.32, 1.0)
}

/// `font-variant-numeric: tabular-nums` : les chiffres à chasse fixe.
pub fn tabular_nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tentacle_gpui_kit::theme::oklch::{lch, oklch};

    #[test]
    fn a_violet_film_leaves_the_player_neutral() {
        for hue in [285.0, 298.0, 328.0, 340.0] {
            assert_eq!(neutral_if_violet(oklch(0.78, 0.15, hue, 1.0)), fg(), "{hue}");
        }
        let orange = oklch(0.78, 0.15, 70.0, 1.0);
        assert_eq!(neutral_if_violet(orange), orange);
        // Le graphite du lieu, sans film : du blanc franc plutôt qu'un gris.
        assert_eq!(neutral_if_violet(oklch(0.93, 0.004, 286.0, 1.0)), fg());
    }

    #[test]
    fn every_ink_of_the_player_is_neutral() {
        for color in [ink(), ink_hover(), ink_deep(), shade(1.0), on_white(), white_hover()] {
            assert!(lch(Rgba { a: 1.0, ..color }).chroma < 0.012, "{color:?}");
        }
    }

    #[test]
    fn the_panels_sit_right_above_the_foot() {
        assert_eq!(panel_bottom(), px(128.0));
    }
}
