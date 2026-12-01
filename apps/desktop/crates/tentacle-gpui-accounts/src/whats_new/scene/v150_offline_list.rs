//! 1.50 — HORS LIGNE COMME EN LIGNE, et MA LISTE AU CLIC.
//!
//! `OfflineScene` : « Hors ligne », et pourtant la fiche entière — décor, résumé, acteurs, épisodes
//! et leur avancement ; un épisode se lance, l'aperçu suit la barre, « Passer l'intro » est là.
//! `MyListScene` : au survol d'une carte de Ma liste, « Vu » ; la coche prend aussitôt, la carte
//! sort et les suivantes prennent sa place.
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, linear_color_stop, linear_gradient, prelude::*};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::chrome::{player, status_pill};
use super::faux::{alpha, chip, cursor, line, picture, poster, tone};
use super::stage::{Motion, Stage};

pub const OFFLINE_STEPS: &[u32] = &[1000, 900, 900, 400, 1500, 1900];
const EPISODE_Y: f32 = 212.0;
const BAR_Y: f32 = 314.0;

fn episode_y(index: usize) -> f32 {
    EPISODE_Y + index as f32 * 44.0
}

pub fn offline(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let playing = stage.fade(|k| k >= 4);
    let title = stage
        .media
        .backdrop_title
        .clone()
        .or_else(|| stage.poster(0).map(|poster| poster.title.clone()))
        .unwrap_or_default();
    let mut out: Vec<AnyElement> = vec![
        stage.place(0.0, 0.0, 640.0, 360.0).bg(p.surface_0).into_any_element(),
        stage
            .place(20.0, 44.0, 270.0, 152.0)
            .rounded(stage.s(8.0))
            .overflow_hidden()
            .child(picture(
                stage,
                "offline.backdrop",
                stage.backdrop(0),
                270.0,
                152.0,
                8.0,
                0,
            ))
            .into_any_element(),
        stage
            .place(306.0, 44.0, 310.0, 22.0)
            .text_size(stage.s(16.0))
            .font_weight(theme::WEIGHT_BOLD)
            .text_color(p.text_primary)
            .whitespace_nowrap()
            .overflow_hidden()
            .child(title)
            .into_any_element(),
        line(stage, 306.0, 76.0, 300.0, false).into_any_element(),
        line(stage, 306.0, 86.0, 284.0, false).into_any_element(),
        line(stage, 306.0, 96.0, 220.0, false).into_any_element(),
    ];
    // Les acteurs : leurs ronds, sous le résumé.
    for index in 0..5 {
        let x = 306.0 + index as f32 * 46.0;
        out.push(
            stage
                .place(x, 118.0, 34.0, 34.0)
                .rounded(stage.s(17.0))
                .bg(tone(stage, index + 1))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::User, stage.s(15.0), alpha(theme::hex(0xffffff), 0.9)))
                .into_any_element(),
        );
        out.push(line(stage, x + 3.0, 158.0, 28.0, false).into_any_element());
    }
    for index in 0..3 {
        let y = episode_y(index);
        let shown = stage.stagger(1, index, 70.0);
        let progress = [1.0_f32, 0.42, 0.0][index];
        out.push(
            stage
                .place(20.0, y + 6.0 * (1.0 - shown), 600.0, 40.0)
                .opacity(shown)
                .child(
                    stage
                        .place(0.0, 0.0, 72.0, 40.0)
                        .rounded(stage.s(5.0))
                        .overflow_hidden()
                        .child(picture(
                            stage,
                            &format!("offline.ep.{index}"),
                            stage.backdrop(index + 1),
                            72.0,
                            40.0,
                            5.0,
                            index,
                        ))
                        .when(progress > 0.0, |thumb| {
                            thumb.child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .bottom_0()
                                    .h(stage.s(3.0))
                                    .w(gpui::relative(progress))
                                    .bg(p.brand_accent),
                            )
                        }),
                )
                .child(
                    stage
                        .place(84.0, 6.0, 300.0, 14.0)
                        .text_size(stage.s(10.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(t!("whatsNew:sceneEpisode", number = index + 1)),
                )
                .child(line(stage, 84.0, 25.0, 220.0, false))
                .into_any_element(),
        );
    }
    out.push(
        player(stage, stage.backdrop(2), 0.0, 0.0, 640.0, 360.0, 0.42)
            .opacity(playing)
            .into_any_element(),
    );
    // L'aperçu de la barre : une image du film, au-dessus du pointeur.
    let along = stage.value(Motion::Glide, |k| if k >= 5 { 430.0 } else { 200.0 });
    out.push(
        stage
            .place(along - 48.0, BAR_Y - 70.0, 96.0, 54.0)
            .opacity(playing)
            .rounded(stage.s(6.0))
            .overflow_hidden()
            .border_1()
            .border_color(alpha(theme::hex(0xffffff), 0.5))
            .child(picture(stage, "offline.preview", stage.backdrop(3), 96.0, 54.0, 6.0, 3))
            .into_any_element(),
    );
    out.push(
        chip(
            stage,
            512.0,
            250.0,
            t!("player:skipIntro"),
            Some(Icon::SkipForwardFill),
            false,
        )
        .bg(theme::scrim_media(0.6))
        .text_color(theme::hex(0xffffff))
        .opacity(playing)
        .into_any_element(),
    );
    out.push(status_pill(
        stage,
        20.0,
        14.0,
        Icon::CloudSlash,
        t!("downloads:offlineChip"),
    ));
    out.push(cursor(
        stage,
        |k| match k {
            0..=1 => (470.0, 160.0),
            2 | 3 => (56.0, episode_y(1) + 20.0),
            4 => (200.0, BAR_Y + 1.0),
            _ => (430.0, BAR_Y + 1.0),
        },
        |k| k == 3,
        |k| k >= 2,
    ));
    out
}

pub const LIST_STEPS: &[u32] = &[900, 800, 400, 700, 1200, 1700];
const LIST_Y: f32 = 92.0;
const LIST_W: f32 = 96.0;
const TARGET: usize = 1;

fn list_x(index: usize) -> f32 {
    32.0 + index as f32 * (LIST_W + 14.0)
}

pub fn my_list(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let tray = stage.fade(|k| (1..=2).contains(&k));
    let checked = stage.value(Motion::Fast, |k| if k >= 2 { 1.0 } else { 0.0 });
    let gone = stage.fade(|k| k >= 3);
    let slide = stage.value(Motion::Spring, |k| if k >= 4 { LIST_W + 14.0 } else { 0.0 });
    let toast = stage.fade(|k| k >= 4);
    let check = (list_x(TARGET) + 21.0, LIST_Y + LIST_W * 1.5 - 19.0);
    let mut out: Vec<AnyElement> = vec![
        stage.place(0.0, 0.0, 640.0, 360.0).bg(p.surface_0).into_any_element(),
        stage
            .place(32.0, 64.0, 300.0, 18.0)
            .text_size(stage.s(13.0))
            .font_weight(theme::WEIGHT_BOLD)
            .text_color(p.text_primary)
            .child(t!("common:myList"))
            .into_any_element(),
    ];
    for index in 0..7 {
        let target = index == TARGET;
        let x = list_x(index) - if index > TARGET { slide } else { 0.0 };
        let y = LIST_Y + if target { 6.0 * gone } else { 0.0 };
        let round = |at: f32, glyph: Icon, on: f32| {
            stage
                .place(at, LIST_W * 1.5 - 30.0, 22.0, 22.0)
                .rounded(stage.s(11.0))
                .bg(if on > 0.5 { p.accent } else { theme::scrim_media(0.55) })
                .border_1()
                .border_color(alpha(theme::hex(0xffffff), 0.3))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(glyph, stage.s(11.0), theme::hex(0xffffff)))
        };
        let card = poster(stage, index + 3, x, y, LIST_W).when(target, |card| {
            card.opacity(1.0 - gone).child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(tray)
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(theme::scrim_media(0.0), 0.45),
                        linear_color_stop(theme::scrim_media(0.85), 1.0),
                    ))
                    .child(round(10.0, Icon::CheckBold, checked))
                    .child(round(37.0, Icon::Heart, 0.0))
                    .child(round(64.0, Icon::BookmarkSimpleFill, 1.0)),
            )
        });
        out.push(card.into_any_element());
    }
    out.push(
        stage
            .place(170.0, 290.0, 300.0, 30.0)
            .opacity(toast)
            .flex()
            .justify_center()
            .child(
                div()
                    .px(stage.s(12.0))
                    .h(stage.s(28.0))
                    .flex()
                    .items_center()
                    .gap(stage.s(6.0))
                    .rounded(stage.s(14.0))
                    .bg(p.surface_dropdown)
                    .border_1()
                    .border_color(p.border_subtle)
                    .shadow(theme::box_shadow(theme::shadows().elev_2))
                    .text_size(stage.s(10.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .whitespace_nowrap()
                    .child(icon(Icon::CheckCircleFill, stage.s(12.0), p.status_success))
                    .child(t!("whatsNew:sceneMyListToast")),
            )
            .into_any_element(),
    );
    out.push(cursor(
        stage,
        |k| if k >= 1 { check } else { (430.0, 320.0) },
        |k| k == 2,
        |k| k <= 2,
    ));
    out
}
