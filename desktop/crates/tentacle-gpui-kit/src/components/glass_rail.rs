//! LA PLAQUE DE VERRE d'un rail (`useGlassSidebar`, `.lgc-sidebar-plate` de
//! `desktop/windowGlassSidebar.css`) : verre ALLUMÉ, le rail de l'administration et celui des
//! réglages reposent sur un panneau (`--lg-pane-*`) débordant de 8 (`--lg-chrome-sidebar-pad`),
//! rayon 22 ; leurs lignes prennent un rayon CONCENTRIQUE (14), un survol `--lg-pane-nav-hover`, et
//! la ligne choisie un REMPLISSAGE rose → violet (`--lg-pane-selected`) avec son reflet — jamais un
//! verre de plus. L'encre du rail suit celle du verre (`rgba(255,255,255,.72)`, choisie : blanche).
//! Verre coupé : rien ne change (`Ink::plain`). Valeurs : `jetons.{sombre,clair}-verre.json`.
use gpui::{
    Background, BoxShadow, Div, Hsla, Pixels, Rgba, Styled, div, linear_color_stop, linear_gradient, point, prelude::*,
    px,
};

use crate::theme::{self, ThemeMode};

/// Le débord de la plaque autour du rail.
const PAD: f32 = 8.0;

fn rgba(r: f32, g: f32, b: f32, a: f32) -> Rgba {
    Rgba {
        r: r / 255.0,
        g: g / 255.0,
        b: b / 255.0,
        a,
    }
}

fn line(color: Rgba, y: f32, blur: f32, spread: f32, inset: bool) -> BoxShadow {
    BoxShadow {
        color: Hsla::from(color),
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur / 2.0),
        spread_radius: px(spread),
        inset,
    }
}

fn dark() -> bool {
    theme::mode() == ThemeMode::Dark
}

/// L'encre et les formes des lignes d'un rail.
pub struct RailInk {
    pub text: Rgba,
    pub text_active: Rgba,
    pub label: Rgba,
    pub hover: Rgba,
    pub radius: Pixels,
    /// La ligne choisie : son remplissage et son reflet (`None` : l'aplat d'avant, `--fill-soft`).
    pub selected: Option<(Background, Vec<BoxShadow>)>,
}

impl RailInk {
    pub fn current() -> Self {
        let p = theme::palette();
        if !crate::glass::enabled() {
            return Self {
                text: p.text_secondary,
                text_active: p.text_primary,
                label: p.text_tertiary,
                hover: p.fill_subtle,
                radius: theme::RADIUS_LG,
                selected: None,
            };
        }
        let (ink, ink_active, hover) = if dark() {
            (
                rgba(255.0, 255.0, 255.0, 0.72),
                rgba(255.0, 255.0, 255.0, 1.0),
                rgba(255.0, 255.0, 255.0, 0.06),
            )
        } else {
            (
                rgba(12.0, 12.0, 18.0, 0.72),
                rgba(12.0, 12.0, 18.0, 0.9),
                rgba(0.0, 0.0, 0.0, 0.05),
            )
        };
        let (pink, violet, sheen) = if dark() {
            (rgba(236.0, 72.0, 153.0, 0.18), rgba(124.0, 58.0, 237.0, 0.1), 0.16)
        } else {
            (rgba(219.0, 39.0, 119.0, 0.12), rgba(124.0, 58.0, 237.0, 0.07), 0.5)
        };
        Self {
            text: ink,
            text_active: ink_active,
            label: ink,
            hover,
            radius: px(22.0 - PAD),
            selected: Some((
                linear_gradient(140.0, linear_color_stop(pink, 0.0), linear_color_stop(violet, 1.0)),
                vec![line(rgba(255.0, 255.0, 255.0, sheen), 0.5, 0.0, 0.0, true)],
            )),
        }
    }
}

/// Le rail posé sur sa plaque (verre allumé) ; tel quel sinon. La plaque ne change pas la place du
/// rail : elle déborde de 8, derrière lui.
pub fn plate(rail: Div) -> Div {
    if !crate::glass::enabled() {
        return rail;
    }
    let (fill, shadow) = if dark() {
        (
            linear_gradient(
                140.0,
                linear_color_stop(rgba(255.0, 255.0, 255.0, 0.08), 0.0),
                linear_color_stop(rgba(255.0, 255.0, 255.0, 0.04), 1.0),
            ),
            vec![
                line(rgba(255.0, 255.0, 255.0, 0.26), 0.5, 0.0, 0.0, true),
                line(rgba(255.0, 255.0, 255.0, 0.07), -0.5, 0.0, 0.0, true),
                line(rgba(0.0, 0.0, 0.0, 0.45), 18.0, 44.0, -18.0, false),
            ],
        )
    } else {
        (
            linear_gradient(
                140.0,
                linear_color_stop(rgba(255.0, 255.0, 255.0, 0.42), 0.0),
                linear_color_stop(rgba(255.0, 255.0, 255.0, 0.28), 1.0),
            ),
            vec![
                line(rgba(255.0, 255.0, 255.0, 0.55), 0.5, 0.0, 0.0, true),
                line(rgba(255.0, 255.0, 255.0, 0.16), -0.5, 0.0, 0.0, true),
                line(rgba(40.0, 20.0, 60.0, 0.07), 0.0, 0.0, 0.5, false),
                line(rgba(60.0, 20.0, 80.0, 0.16), 16.0, 40.0, -18.0, false),
            ],
        )
    };
    // `--lg-pane-ink` sombre (`rgba(7,5,12,.08)`) sous le remplissage : une couche de plus.
    let ink = dark().then(|| {
        div()
            .absolute()
            .top(px(-PAD))
            .left(px(-PAD))
            .right(px(-PAD))
            .bottom(px(-PAD))
            .rounded(px(22.0))
            .bg(rgba(7.0, 5.0, 12.0, 0.08))
    });
    div()
        .relative()
        .children(ink)
        .child(
            div()
                .absolute()
                .top(px(-PAD))
                .left(px(-PAD))
                .right(px(-PAD))
                .bottom(px(-PAD))
                .rounded(px(22.0))
                .bg(fill)
                .shadow(shadow),
        )
        .child(rail)
}
