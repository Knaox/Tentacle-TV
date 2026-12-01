//! 1.50 — L'APPLICATION NATIVE et LA REFONTE.
//!
//! `NativeAppScene` : la fenêtre s'ouvre, la une et la rangée arrivent aussitôt (en cascade), un
//! clic sur une affiche, et le LECTEUR s'ouvre DANS LA MÊME FENÊTRE, commandes en capsules.
//! `RedesignScene` : la fiche refaite, en sombre ; un clic sur le soleil, et la même fiche passe
//! au thème clair refait — l'image reste nette, sans voile gris.
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, linear_color_stop, linear_gradient, prelude::*};
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{Icon, icon, t};

use super::chrome::{player, window};
use super::faux::{chip, cursor, line, picture, poster};
use super::stage::Stage;

pub const NATIVE_STEPS: &[u32] = &[700, 900, 900, 900, 400, 2600];
const WIN: (f32, f32, f32, f32) = (40.0, 20.0, 560.0, 320.0);
const CARD_W: f32 = 62.0;
const PICK: usize = 2;

fn card_x(index: usize) -> f32 {
    14.0 + index as f32 * (CARD_W + 10.0)
}

pub fn native_app(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let banner = stage.fade(|k| k >= 1);
    let playing = stage.fade(|k| k >= 5);
    let hover = stage.fade(|k| (3..=4).contains(&k));
    let mut content: Vec<AnyElement> = Vec::new();
    content.push(
        stage
            .place(14.0, 30.0, 532.0, 150.0)
            .rounded(stage.s(8.0))
            .overflow_hidden()
            .opacity(banner)
            .child(picture(
                stage,
                "native.banner",
                stage.media.backdrop_url.clone(),
                532.0,
                150.0,
                8.0,
                0,
            ))
            .child(div().absolute().inset_0().bg(linear_gradient(
                90.0,
                linear_color_stop(theme::scrim_media(0.7), 0.0),
                linear_color_stop(theme::scrim_media(0.0), 0.6),
            )))
            .child(
                div()
                    .absolute()
                    .left(stage.s(16.0))
                    .bottom(stage.s(44.0))
                    .w(stage.s(260.0))
                    .text_size(stage.s(17.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(theme::hex(0xffffff))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(stage.media.backdrop_title.clone().unwrap_or_default()),
            )
            .child(chip(stage, 16.0, 116.0, t!("common:play"), Some(Icon::PlayFill), true))
            .into_any_element(),
    );
    for index in 0..7 {
        let lift = stage.stagger(2, index, 45.0);
        let picked = index == PICK;
        content.push(
            poster(stage, index + 1, card_x(index), 192.0 + 8.0 * (1.0 - lift), CARD_W)
                .opacity(lift)
                .when(picked, |card| {
                    card.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(stage.s(6.0))
                            .border_2()
                            .border_color(p.brand_accent)
                            .opacity(hover),
                    )
                })
                .into_any_element(),
        );
    }
    content.push(
        player(
            stage,
            stage.backdrop(PICK + 1),
            0.0,
            0.0,
            WIN.2,
            WIN.3,
            0.04 + 0.03 * playing,
        )
        .opacity(playing)
        .into_any_element(),
    );
    content.push(
        stage
            .place(WIN.2 - 128.0, 4.0, 118.0, 16.0)
            .flex()
            .justify_end()
            .items_center()
            .gap(stage.s(4.0))
            .opacity(banner * (1.0 - playing))
            .text_size(stage.s(8.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(p.text_tertiary)
            .child(icon(Icon::Lightning, stage.s(9.0), p.brand_accent))
            .child(t!("whatsNew:sceneNativeBadge"))
            .into_any_element(),
    );
    let (wx, wy) = (WIN.0, WIN.1);
    vec![
        window(stage, WIN.0, WIN.1, WIN.2, WIN.3, content).into_any_element(),
        cursor(
            stage,
            |k| {
                if k >= 3 {
                    (wx + card_x(PICK) + CARD_W / 2.0, wy + 230.0)
                } else {
                    (470.0, 330.0)
                }
            },
            |k| k == 4,
            |k| (1..=4).contains(&k),
        ),
    ]
}

pub const REDESIGN_STEPS: &[u32] = &[1300, 800, 350, 2100, 1200];
const TOGGLE: (f32, f32) = (590.0, 12.0);

/// La fiche refaite, dans la palette de `stage` (le sombre, puis le clair par-dessus).
fn fiche(stage: &Stage, layer: &str, dark: bool) -> gpui::Div {
    let p = stage.palette;
    let title = stage
        .media
        .backdrop_title
        .clone()
        .or_else(|| stage.poster(0).map(|poster| poster.title.clone()))
        .unwrap_or_default();
    let round = |x: f32, glyph: Icon| {
        stage
            .place(x, 204.0, 24.0, 24.0)
            .rounded(stage.s(12.0))
            .bg(p.fill_soft)
            .border_1()
            .border_color(p.border_subtle)
            .flex()
            .items_center()
            .justify_center()
            .child(icon(glyph, stage.s(11.0), p.text_primary))
    };
    let nav = |label: String, current: bool| {
        div()
            .text_size(stage.s(9.0))
            .font_weight(if current {
                theme::WEIGHT_SEMIBOLD
            } else {
                theme::WEIGHT_MEDIUM
            })
            .text_color(if current { p.text_primary } else { p.text_secondary })
            .child(label)
    };
    let mut layer_div = stage
        .place(0.0, 0.0, 640.0, 360.0)
        .bg(p.surface_0)
        .child(stage.place(0.0, 0.0, 640.0, 230.0).child(picture(
            stage,
            &format!("{layer}.backdrop"),
            stage.media.backdrop_url.clone(),
            640.0,
            230.0,
            0.0,
            0,
        )))
        .child(stage.place(0.0, 90.0, 640.0, 141.0).bg(linear_gradient(
            180.0,
            linear_color_stop(gpui::Rgba { a: 0.0, ..p.surface_0 }, 0.0),
            linear_color_stop(p.surface_0, 1.0),
        )))
        .child(
            stage
                .place(214.0, 12.0, 212.0, 26.0)
                .rounded(stage.s(13.0))
                .bg(p.surface_toolbar)
                .border_1()
                .border_color(p.border_subtle)
                .flex()
                .items_center()
                .justify_around()
                .child(nav(t!("nav:home"), true))
                .child(nav(t!("nav:library"), false))
                .child(nav(t!("nav:myList"), false)),
        )
        .child(
            stage
                .place(TOGGLE.0, TOGGLE.1, 26.0, 26.0)
                .rounded(stage.s(13.0))
                .bg(p.surface_toolbar)
                .border_1()
                .border_color(p.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(
                    if dark { Icon::Moon } else { Icon::Sun },
                    stage.s(12.0),
                    p.text_primary,
                )),
        )
        .child(
            stage
                .place(36.0, 148.0, 420.0, 28.0)
                .text_size(stage.s(22.0))
                .font_weight(theme::WEIGHT_BOLD)
                .text_color(p.text_primary)
                .whitespace_nowrap()
                .overflow_hidden()
                .child(title),
        )
        .child(line(stage, 36.0, 184.0, 150.0, false))
        .child(chip(stage, 36.0, 205.0, t!("common:play"), Some(Icon::PlayFill), true))
        .child(round(116.0, Icon::Plus))
        .child(round(146.0, Icon::Heart))
        .child(round(176.0, Icon::Check))
        .child(
            stage
                .place(36.0, 240.0, 200.0, 14.0)
                .text_size(stage.s(10.0))
                .font_weight(theme::WEIGHT_BOLD)
                .text_color(p.text_primary)
                .child(t!("whatsNew:sceneSeason", number = 1)),
        );
    for index in 0..3 {
        let x = 36.0 + index as f32 * 194.0;
        layer_div = layer_div
            .child(
                stage
                    .place(x, 260.0, 180.0, 70.0)
                    .rounded(stage.s(6.0))
                    .overflow_hidden()
                    .child(picture(
                        stage,
                        &format!("{layer}.episode.{index}"),
                        stage.backdrop(index + 1),
                        180.0,
                        70.0,
                        6.0,
                        index,
                    )),
            )
            .child(line(stage, x, 338.0, 110.0, true));
    }
    layer_div
}

pub fn redesign(stage: &Stage) -> Vec<AnyElement> {
    let dark = stage.with_palette(theme::palette_of(ThemeMode::Dark));
    let light = stage.with_palette(theme::palette_of(ThemeMode::Light));
    let lit = stage.fade(|k| k >= 3);
    vec![
        fiche(&dark, "redesign.dark", true).into_any_element(),
        fiche(&light, "redesign.light", false).opacity(lit).into_any_element(),
        cursor(
            stage,
            |k| {
                if k >= 1 {
                    (TOGGLE.0 + 14.0, TOGGLE.1 + 15.0)
                } else {
                    (430.0, 300.0)
                }
            },
            |k| k == 2,
            |k| k <= 3,
        ),
    ]
}
