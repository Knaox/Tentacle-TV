//! Les PIÈCES des scènes (`FauxCursor`, `FauxCard`, `FauxChip`, `FauxToggle`, `FauxRow` de l'ancien
//! web) : de faux morceaux de l'app, posés en points du canevas, qui ne réagissent à rien — c'est
//! la scène qui les « survole » et les « clique ». Les affiches sont les VRAIES (`whatsNewMedia`) ;
//! sans donnée, un dégradé tiré des jetons, jamais une image inventée.
use gpui::{
    AnyElement, Div, IntoElement, ParentElement, Rgba, SharedString, Styled, div, linear_color_stop, linear_gradient,
    size,
};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{Icon, icon, theme};

use super::stage::{Motion, Stage};

pub fn alpha(color: Rgba, a: f32) -> Rgba {
    Rgba {
        a: color.a * a,
        ..color
    }
}

/// Le repli d'une affiche sans donnée : un dégradé des couleurs de la marque (`CARD_TONES`).
pub fn tone(stage: &Stage, index: usize) -> gpui::Background {
    let p = stage.palette;
    let (from, to) = match index % 4 {
        0 => (p.brand, p.brand_accent),
        1 => (p.brand_dark, p.brand),
        2 => (p.brand_accent, p.brand_accent_light),
        _ => (p.fill_strong, p.fill_medium),
    };
    linear_gradient(160.0, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0))
}

/// Une image du canevas (affiche, décor) qui remplit sa boîte ; un dégradé sans adresse.
pub fn picture(
    stage: &Stage,
    id: &str,
    url: Option<String>,
    w: f32,
    h: f32,
    radius: f32,
    fallback: usize,
) -> AnyElement {
    match url {
        Some(url) => ImageBox::new(SharedString::from(format!("whatsNew.scene.{id}")), Some(url))
            .display_size(size(stage.s(w), stage.s(h)))
            .rounded(stage.s(radius))
            .placeholder(Placeholder::Color(stage.palette.surface_3))
            .eager()
            .into_any_element(),
        None => div()
            .size_full()
            .rounded(stage.s(radius))
            .bg(tone(stage, fallback))
            .into_any_element(),
    }
}

/// LA carte de l'accueil, en faux : l'affiche 2:3, sa note, sa reprise.
pub fn poster(stage: &Stage, index: usize, x: f32, y: f32, w: f32) -> Div {
    let p = stage.palette;
    let h = w * 1.5;
    let found = stage.poster(index);
    let url = found.map(|poster| poster.url.clone());
    let rating = found.and_then(|poster| poster.rating);
    let progress = found
        .and_then(|poster| poster.progress)
        .filter(|value| *value > 0.0 && *value < 100.0);
    stage
        .place(x, y, w, h)
        .rounded(stage.s(6.0))
        .overflow_hidden()
        .bg(p.surface_3)
        .shadow(theme::box_shadow(theme::shadows().elev_1))
        .child(picture(stage, &format!("poster.{index}.{x}"), url, w, h, 6.0, index))
        .children(rating.map(|rating| {
            div()
                .absolute()
                .left(stage.s(4.0))
                .bottom(stage.s(if progress.is_some() { 8.0 } else { 4.0 }))
                .px(stage.s(4.0))
                .py(stage.s(1.0))
                .rounded(stage.s(4.0))
                .bg(theme::scrim_media(0.62))
                .flex()
                .items_center()
                .gap(stage.s(2.0))
                .child(icon(Icon::StarFill, stage.s(7.0), p.brand_accent_light))
                .child(
                    div()
                        .text_size(stage.s(7.5))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(theme::hex(0xffffff))
                        .child(format!("{rating:.1}")),
                )
        }))
        .children(progress.map(|percent| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(stage.s(3.0))
                .bg(theme::scrim_media(0.5))
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(percent as f32 / 100.0))
                        .bg(p.brand_accent),
                )
        }))
}

/// Une pastille (« Lecture », un réglage) : icône et libellé ; `primary` : le dégradé de la marque.
pub fn chip(stage: &Stage, x: f32, y: f32, label: String, glyph: Option<Icon>, primary: bool) -> Div {
    let p = stage.palette;
    let ink = if primary { theme::hex(0xffffff) } else { p.text_primary };
    let chip = stage
        .place(x, y, 0.0, 22.0)
        .w_auto()
        .px(stage.s(9.0))
        .flex()
        .items_center()
        .gap(stage.s(4.0))
        .rounded(stage.s(11.0))
        .text_size(stage.s(9.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(ink)
        .whitespace_nowrap()
        .children(glyph.map(|glyph| icon(glyph, stage.s(10.0), ink)))
        .child(label);
    if primary {
        chip.bg(linear_gradient(
            90.0,
            linear_color_stop(p.brand, 0.0),
            linear_color_stop(p.brand_accent, 1.0),
        ))
    } else {
        chip.bg(p.fill_soft).border_1().border_color(p.border_subtle)
    }
}

/// Un interrupteur ; `on` de 0 à 1 (animé par l'appelant).
pub fn toggle(stage: &Stage, x: f32, y: f32, on: f32) -> Div {
    let p = stage.palette;
    let track = if on > 0.5 { p.accent } else { p.fill_strong };
    stage.place(x, y, 30.0, 17.0).rounded(stage.s(9.0)).bg(track).child(
        div()
            .absolute()
            .top(stage.s(2.0))
            .left(stage.s(2.0 + 13.0 * on))
            .size(stage.s(13.0))
            .rounded(stage.s(7.0))
            .bg(theme::hex(0xffffff))
            .shadow(theme::box_shadow(theme::shadows().elev_1)),
    )
}

/// Un trait de texte gris (une ligne qu'on ne lit pas).
pub fn line(stage: &Stage, x: f32, y: f32, w: f32, strong: bool) -> Div {
    let p = stage.palette;
    stage
        .place(x, y, w, if strong { 7.0 } else { 5.0 })
        .rounded(stage.s(3.0))
        .bg(if strong { p.fill_strong } else { p.fill_medium })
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
