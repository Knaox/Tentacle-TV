//! La BARRE DE PROGRESSION (`.tl`) : le RUBAN du film — ses couleurs dans l'ordre, la part vue en
//! plein, le reste en veilleuse, un trait blanc à la position, un cran par chapitre. Il s'épaissit
//! sous le pointeur et montre la scène visée. Un filet, dessous, dit ce qui est déjà chargé.
//!
//! « Ruban de couleurs » coupé (Réglages), ou une bande-annonce (elle n'est pas le film) : la barre
//! ORDINAIRE, fine, blanche. La zone, elle, est la même : un clic vise au même endroit.

use gpui::{Div, IntoElement, ParentElement, Pixels, Styled, canvas, div, prelude::FluentBuilder, px, relative};
use tentacle_gpui_kit::arrival;
use tentacle_gpui_kit::ribbon::{self, Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, ShadowLayer, hex_alpha};

use super::peek::{Peek, TrickFrame, peek};
use super::tokens::{RIBBON_HEIGHT, THUMB, TIMELINE_HEIGHT, TRACK_HEIGHT, fg};

pub struct Timeline {
    /// La largeur de la barre, en points.
    pub width: Pixels,
    /// La part lue et la part chargée, de 0 à 1.
    pub progress: f32,
    pub buffered: f32,
    /// Le pointeur est dessus, ou un glisser est en cours : de 0 à 1.
    pub lift: f32,
    /// L'instant visé, et la scène qui s'y trouve.
    pub hover: Option<Peek>,
    pub frame: Option<TrickFrame>,
    /// D'où viennent les couleurs ; `None` : la barre ordinaire.
    pub ribbon: Option<RibbonSource>,
    /// Les crans des chapitres (0 à 1).
    pub notches: Vec<f32>,
}

fn between((rest, lifted): (f32, f32), lift: f32) -> f32 {
    rest + (lifted - rest) * lift.clamp(0.0, 1.0)
}

/// La zone de la barre (42 de haut) ; les gestes se posent sur ce qu'elle rend.
pub fn timeline(view: Timeline) -> Div {
    let source = view.ribbon.clone().filter(|_| ribbon::setting::enabled());
    let zone = div().relative().w_full().h(TIMELINE_HEIGHT).cursor_pointer();
    let zone = match source {
        Some(source) => zone.child(in_colors(&view, source)).children(loaded(&view)),
        None => zone.child(ordinary(&view)),
    };
    zone.children(view.hover.map(|hover| peek(view.width, hover, view.frame)))
}

/// Le ruban, au milieu de la zone, haut de 16 à 34.
fn in_colors(view: &Timeline, source: RibbonSource) -> Div {
    let height = between(RIBBON_HEIGHT, view.lift);
    div()
        .absolute()
        .left_0()
        .right_0()
        .top((TIMELINE_HEIGHT - px(height)) / 2.0)
        .h(px(height))
        .child(
            Ribbon::new(source)
                .look(RibbonLook::PlayerBox)
                .progress(view.progress)
                .chapters(&view.notches),
        )
}

/// Ce qui est chargé APRÈS la position : un filet sous le ruban. Tout est chargé : plus rien à dire.
fn loaded(view: &Timeline) -> Option<Div> {
    let (from, to) = (view.progress.clamp(0.0, 1.0), view.buffered.clamp(0.0, 1.0));
    let under = (f32::from(TIMELINE_HEIGHT) + between(RIBBON_HEIGHT, view.lift)) / 2.0;
    (to > from && to < 0.995).then(|| {
        div()
            .absolute()
            .top(px(under + 2.0))
            .left(relative(from))
            .w(relative(to - from))
            .h(px(2.0))
            .rounded(px(1.0))
            .bg(hex_alpha(0xFFFFFF, 0.38))
    })
}

fn edge(spread: f32, alpha: f32) -> Vec<gpui::BoxShadow> {
    theme::box_shadow(&[ShadowLayer {
        x: 0.0,
        y: 0.0,
        blur: 0.0,
        spread,
        color: hex_alpha(0x000000, alpha),
        inset: false,
    }])
}

/// La barre fine : le rail, le chargé, le lu, la poignée au survol, les crans en creux.
fn ordinary(view: &Timeline) -> Div {
    let height = between(TRACK_HEIGHT, view.lift);
    let part = |share: f32, alpha: f32| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(relative(share.clamp(0.0, 1.0)))
            .bg(hex_alpha(0xFFFFFF, alpha))
    };
    let notches = view.notches.iter().map(|at| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(relative(*at))
            .w(px(2.0))
            .ml(px(-1.0))
            .bg(hex_alpha(0x060607, 0.8))
    });
    let rail = div()
        .absolute()
        .left_0()
        .right_0()
        .top((TIMELINE_HEIGHT - px(height)) / 2.0)
        .h(px(height))
        .rounded(theme::RADIUS_PILL)
        .overflow_hidden()
        .bg(hex_alpha(0xFFFFFF, 0.28))
        .shadow(edge(0.5, 0.4))
        .child(part(view.buffered, 0.28))
        .child(part(view.progress, 1.0).rounded(theme::RADIUS_PILL))
        .children(notches);
    let thumb = THUMB * view.lift.clamp(0.0, 1.0);
    div().absolute().inset_0().child(rail).when(view.lift > 0.01, |bar| {
        bar.child(
            div()
                .absolute()
                .left(view.width * view.progress.clamp(0.0, 1.0) - px(thumb / 2.0))
                .top((TIMELINE_HEIGHT - px(thumb)) / 2.0)
                .size(px(thumb))
                .rounded(theme::RADIUS_PILL)
                .bg(fg())
                .shadow(edge(0.5, 0.35)),
        )
    })
}

/// La place de l'attente : le même ruban, en veilleuse, qu'une lueur parcourt tant que rien ne joue.
pub fn waiting(ribbon: Option<RibbonSource>, glow: impl IntoElement) -> Div {
    let source = ribbon.filter(|_| ribbon::setting::enabled());
    let height = px(if source.is_some() {
        RIBBON_HEIGHT.0
    } else {
        TRACK_HEIGHT.0
    });
    let zone = div().relative().w_full().h(TIMELINE_HEIGHT);
    let ground = match source {
        // Celui de la fiche vient se poser ici : il dit sa place, et ne se montre qu'une fois l'autre arrivé.
        Some(source) => div()
            .child(told(source.clone()))
            .when(!arrival::strip_flies(), |ground| {
                ground.child(Ribbon::new(source).look(RibbonLook::PlayerBox).progress(0.0))
            }),
        None => div().rounded(theme::RADIUS_PILL).bg(hex_alpha(0xFFFFFF, 0.2)),
    };
    let band = |layer: Div| {
        layer
            .absolute()
            .left_0()
            .right_0()
            .top((TIMELINE_HEIGHT - height) / 2.0)
            .h(height)
    };
    zone.child(band(ground))
        // La lueur attend elle aussi.
        .when(!arrival::strip_flies(), |zone| {
            zone.child(band(div().overflow_hidden().child(glow)))
        })
}

/// Dit à la coquille où est le ruban du lecteur.
fn told(source: RibbonSource) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            arrival::show_strip(arrival::Strip {
                source,
                bounds,
                progress: 0.0,
            })
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ribbon_thickens_between_its_two_heights() {
        assert_eq!(between(RIBBON_HEIGHT, 0.0), 16.0);
        assert_eq!(between(RIBBON_HEIGHT, 1.0), 34.0);
        assert_eq!(between(RIBBON_HEIGHT, 1.4), 34.0);
        assert_eq!(between(RIBBON_HEIGHT, 0.5), 25.0);
    }
}
