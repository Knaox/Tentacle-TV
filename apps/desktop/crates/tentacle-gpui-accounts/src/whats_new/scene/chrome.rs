//! Les grandes pièces partagées des scènes 1.50 : la FENÊTRE de l'app (ses trois feux), le LECTEUR
//! dans cette même fenêtre (l'image, la barre de temps, les commandes en capsules — la refonte),
//! et une petite pastille d'état (« Hors ligne »).
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, linear_color_stop, linear_gradient};
use tentacle_gpui_kit::{Icon, icon, theme};

use super::faux::{alpha, picture};
use super::stage::Stage;

/// La fenêtre de l'app : son fond, son contenu (en points de la FENÊTRE), et ses trois feux par-dessus.
pub fn window(stage: &Stage, x: f32, y: f32, w: f32, h: f32, content: Vec<AnyElement>) -> Div {
    let p = stage.palette;
    let light = |color: u32| div().size(stage.s(7.0)).rounded(stage.s(4.0)).bg(theme::hex(color));
    stage
        .place(x, y, w, h)
        .rounded(stage.s(10.0))
        .overflow_hidden()
        .bg(p.surface_0)
        .border_1()
        .border_color(p.border_subtle)
        .shadow(theme::box_shadow(theme::shadows().elev_3))
        .children(content)
        .child(
            div()
                .absolute()
                .left(stage.s(10.0))
                .top(stage.s(9.0))
                .flex()
                .gap(stage.s(5.0))
                .child(light(0xff5f57))
                .child(light(0xfebc2e))
                .child(light(0x28c840)),
        )
}

/// Une capsule de commandes du lecteur (verre sombre, icônes blanches).
fn capsule(stage: &Stage, glyphs: &[Icon]) -> Div {
    let mut capsule = div()
        .h(stage.s(24.0))
        .px(stage.s(9.0))
        .flex()
        .items_center()
        .gap(stage.s(10.0))
        .rounded(stage.s(12.0))
        .bg(theme::scrim_media(0.55))
        .border_1()
        .border_color(alpha(theme::hex(0xffffff), 0.14));
    for glyph in glyphs {
        capsule = capsule.child(icon(*glyph, stage.s(11.0), theme::hex(0xffffff)));
    }
    capsule
}

/// Le LECTEUR posé dans (x, y, w, h) : l'image, un voile en pied, la barre de temps (`progress`
/// de 0 à 1) et les commandes regroupées en capsules.
pub fn player(stage: &Stage, image: Option<String>, x: f32, y: f32, w: f32, h: f32, progress: f32) -> Div {
    let p = stage.palette;
    let bar_w = w - 40.0;
    stage
        .place(x, y, w, h)
        .overflow_hidden()
        .bg(theme::hex(0x000000))
        .child(picture(stage, &format!("player.{x}.{y}"), image, w, h, 0.0, 1))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(stage.s(h * 0.45))
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(theme::scrim_media(0.0), 0.0),
                    linear_color_stop(theme::scrim_media(0.75), 1.0),
                )),
        )
        .child(
            div()
                .absolute()
                .left(stage.s(20.0))
                .bottom(stage.s(44.0))
                .w(stage.s(bar_w))
                .h(stage.s(3.0))
                .rounded(stage.s(2.0))
                .bg(alpha(theme::hex(0xffffff), 0.28))
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(progress.clamp(0.0, 1.0)))
                        .rounded(stage.s(2.0))
                        .bg(linear_gradient(
                            90.0,
                            linear_color_stop(p.brand, 0.0),
                            linear_color_stop(p.brand_accent, 1.0),
                        )),
                ),
        )
        .child(
            div()
                .absolute()
                .left(stage.s(20.0))
                .right(stage.s(20.0))
                .bottom(stage.s(12.0))
                .flex()
                .items_center()
                .justify_between()
                .child(capsule(
                    stage,
                    &[Icon::SeekBackGlyph, Icon::PauseFill, Icon::SeekForwardGlyph],
                ))
                .child(capsule(stage, &[Icon::Subtitles, Icon::SpeakerHigh, Icon::CornersOut])),
        )
}

/// Une pastille d'état (« Hors ligne ») : icône et libellé, sur une encre de carte.
pub fn status_pill(stage: &Stage, x: f32, y: f32, glyph: Icon, label: String) -> AnyElement {
    let p = stage.palette;
    stage
        .place(x, y, 0.0, 20.0)
        .w_auto()
        .px(stage.s(8.0))
        .flex()
        .items_center()
        .gap(stage.s(4.0))
        .rounded(stage.s(10.0))
        .bg(p.status_warning_bg)
        .text_color(p.status_warning_fg)
        .text_size(stage.s(8.5))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .whitespace_nowrap()
        .child(icon(glyph, stage.s(10.0), p.status_warning_fg))
        .child(label)
        .into_any_element()
}
