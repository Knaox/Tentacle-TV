//! Les PIÈCES des scènes : de faux morceaux de l'app, posés en points du canevas, qui ne réagissent à rien —
//! c'est la scène qui les « survole » et les « clique ». Leurs couleurs sont celles du film de la scène.
use gpui::{
    AnyElement, Background, Div, FontWeight, IntoElement, ParentElement, Rgba, SharedString, Styled, div,
    linear_color_stop, linear_gradient,
};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{Scope, Skin};
use tentacle_gpui_kit::{Icon, icon, theme};

use super::stage::{Motion, Stage};

pub const WHITE: u32 = 0xffffff;

pub fn alpha(color: Rgba, a: f32) -> Rgba {
    Rgba {
        a: color.a * a,
        ..color
    }
}

/// Le dégradé des gestes, du thème de l'utilisateur à la couleur vive de ce film.
pub fn gesture(skin: Skin) -> Background {
    let (from, to) = theme::in_scope(Scope::Film(skin), || theme::action().straight());
    linear_gradient(100.0, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0))
}

/// Un voile de `from` (en bas, ou à gauche) à `to`.
pub fn veil(angle: f32, from: Rgba, to: Rgba) -> Background {
    linear_gradient(angle, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0))
}

/// Un titre de film, dans la condensée des affiches ; il rapetisse pour tenir dans `w`.
pub fn headline(stage: &Stage, (x, y, w): (f32, f32, f32), points: f32, color: Rgba, text: String) -> Div {
    stage.place(x, y, w, points * 1.1).child(
        title(text, TitleSize::D1)
            .points(stage.s(points))
            .max_width(stage.s(w))
            .color(color),
    )
}

/// Une ligne de texte.
pub fn words(
    stage: &Stage,
    (x, y, w): (f32, f32, f32),
    size: f32,
    weight: FontWeight,
    color: Rgba,
    text: impl Into<SharedString>,
) -> Div {
    stage
        .place(x, y, w, size * 1.4)
        .text_size(stage.s(size))
        .line_height(stage.s(size * 1.4))
        .font_weight(weight)
        .text_color(color)
        .truncate()
        .child(text.into())
}

/// Une pastille à libellé, large de ce qu'elle dit : icône et mot.
pub fn pill(
    stage: &Stage,
    (x, y, h): (f32, f32, f32),
    glyph: Option<Icon>,
    label: String,
    fill: Background,
    ink: Rgba,
) -> Div {
    stage
        .place(x, y, 0.0, h)
        .w_auto()
        .px(stage.s(h * 0.42))
        .flex()
        .items_center()
        .gap(stage.s(h * 0.2))
        .rounded(stage.s(h / 2.0))
        .bg(fill)
        .text_size(stage.s(h * 0.41))
        .font_weight(theme::WEIGHT_650)
        .text_color(ink)
        .whitespace_nowrap()
        .children(glyph.map(|glyph| icon(glyph, stage.s(h * 0.46), ink)))
        .child(label)
}

/// Un bouton rond.
pub fn round(stage: &Stage, x: f32, y: f32, side: f32, glyph: Icon, fill: Rgba, ink: Rgba) -> Div {
    stage
        .place(x, y, side, side)
        .rounded(stage.s(side / 2.0))
        .bg(fill)
        .flex()
        .items_center()
        .justify_center()
        .child(icon(glyph, stage.s(side * 0.48), ink))
}

/// Un trait de texte qu'on ne lit pas.
pub fn line(stage: &Stage, x: f32, y: f32, w: f32, color: Rgba) -> Div {
    stage.place(x, y, w, 6.0).rounded(stage.s(3.0)).bg(color)
}

/// Le pointeur : blanc bordé de noir, comme partout (un dessin, pas du chrome). `at(pas)` : sa
/// pointe ; `pressed(pas)` : il clique (il se tasse, un anneau part de la pointe, une fois) ;
/// `shown(pas)` : il est là.
pub fn cursor(
    stage: &Stage,
    at: impl Fn(usize) -> (f32, f32),
    pressed: impl Fn(usize) -> bool,
    shown: impl Fn(usize) -> bool,
) -> AnyElement {
    let x = stage.value(Motion::Cursor, |k| at(k).0);
    let y = stage.value(Motion::Cursor, |k| at(k).1);
    let opacity = stage.fade(&shown);
    let press = stage.value(Motion::Fast, |k| if pressed(k) { 1.0 } else { 0.0 });
    let side = 18.0 * (1.0 - 0.15 * press);
    let ring = (pressed(stage.step()) && !stage.reduced && stage.tick.since < 500.0).then(|| {
        let t = (stage.tick.since / 500.0).clamp(0.0, 1.0);
        let eased = theme::ease_out_css()(t);
        let d = 24.0 * (0.35 + 1.45 * eased);
        div()
            .absolute()
            .left(stage.s(-d / 2.0))
            .top(stage.s(-d / 2.0))
            .size(stage.s(d))
            .rounded(stage.s(d))
            .border_2()
            .border_color(alpha(stage.palette.brand_accent, 0.7 * (1.0 - eased)))
    });
    stage
        .place(x, y, 0.0, 0.0)
        .opacity(opacity)
        .children(ring)
        .child(
            div()
                .absolute()
                .left(stage.s(-side * 2.0 / 24.0))
                .top(stage.s(-side * 1.5 / 24.0))
                .size(stage.s(side))
                .child(
                    div()
                        .absolute()
                        .child(icon(Icon::PointerFill, stage.s(side), theme::hex(0xffffff))),
                )
                .child(
                    div()
                        .absolute()
                        .child(icon(Icon::PointerGlyph, stage.s(side), theme::hex(0x111111))),
                ),
        )
        .into_any_element()
}
