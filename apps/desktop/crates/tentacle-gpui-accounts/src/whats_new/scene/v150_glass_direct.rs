//! 1.50 — LE VERRE NATIF et LA CONNEXION DIRECTE.
//!
//! `NativeGlassScene` : la page défile SOUS la barre en petits groupes de verre presque
//! transparent ; un clic, et un menu de verre s'ouvre — tout reste lisible sur les affiches.
//! `DirectJellyfinScene` : l'adresse d'un Jellyfin se tape, il est reconnu, Quick Connect donne
//! son code, c'est validé, et les bibliothèques sont là.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::faux::{alpha, chip, cursor, line, poster};
use super::stage::{Motion, Stage};

pub const GLASS_STEPS: &[u32] = &[900, 1700, 800, 400, 1900];
const COLS: usize = 6;
const CARD: f32 = 84.0;

/// Une forme de verre (le matériau, pas son intensité) : une teinte sombre légère — le vrai verre
/// floute ce qui passe dessous, un dessin ne le peut pas : sans elle, les libellés se perdaient
/// sur les affiches —, un filet de lumière au bord, une ombre portée douce.
fn glass(stage: &Stage, x: f32, y: f32, w: f32, h: f32) -> Div {
    stage
        .place(x, y, w, h)
        .rounded(stage.s(h.min(40.0) / 2.0))
        .bg(theme::hex_alpha(0x1a1724, 0.62))
        .border_1()
        .border_color(alpha(theme::hex(0xffffff), 0.28))
        .shadow(theme::box_shadow(theme::shadows().elev_2))
}

fn glass_label(stage: &Stage, text: String, strong: bool) -> Div {
    div()
        .text_size(stage.s(9.0))
        .font_weight(if strong {
            theme::WEIGHT_SEMIBOLD
        } else {
            theme::WEIGHT_MEDIUM
        })
        .text_color(theme::hex(0xffffff))
        .whitespace_nowrap()
        .child(text)
}

pub fn native_glass(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let scroll = stage.value(Motion::Glide, |k| if k >= 1 { -96.0 } else { 52.0 });
    let menu = stage.fade(|k| k >= 4);
    let x0 = (640.0 - (COLS as f32 * CARD + (COLS - 1) as f32 * 14.0)) / 2.0;
    let mut out: Vec<AnyElement> = vec![stage.place(0.0, 0.0, 640.0, 360.0).bg(p.surface_0).into_any_element()];
    for row in 0..4 {
        for col in 0..COLS {
            let index = row * COLS + col;
            let y = scroll + row as f32 * (CARD * 1.5 + 16.0);
            out.push(poster(stage, index, x0 + col as f32 * (CARD + 14.0), y, CARD).into_any_element());
        }
    }
    out.push(
        glass(stage, 22.0, 12.0, 30.0, 30.0)
            .flex()
            .items_center()
            .justify_center()
            .child(icon(Icon::TentacleLogo, stage.s(16.0), theme::hex(0xffffff)))
            .into_any_element(),
    );
    out.push(
        glass(stage, 206.0, 12.0, 228.0, 30.0)
            .flex()
            .items_center()
            .justify_around()
            .child(glass_label(stage, t!("nav:home"), false))
            .child(glass_label(stage, t!("nav:library"), true))
            .child(glass_label(stage, t!("nav:myList"), false))
            .into_any_element(),
    );
    out.push(
        glass(stage, 570.0, 12.0, 48.0, 30.0)
            .flex()
            .items_center()
            .justify_center()
            .gap(stage.s(8.0))
            .child(icon(Icon::MagnifyingGlass, stage.s(12.0), theme::hex(0xffffff)))
            .child(icon(Icon::User, stage.s(12.0), theme::hex(0xffffff)))
            .into_any_element(),
    );
    let mut panel = glass(stage, 262.0, 50.0, 150.0, 112.0)
        .rounded(stage.s(14.0))
        .opacity(menu)
        .mt(stage.s(6.0 * (1.0 - menu)));
    for index in 0..4 {
        let y = 14.0 + index as f32 * 24.0;
        panel = panel
            .child(
                stage
                    .place(14.0, y, 12.0, 12.0)
                    .rounded(stage.s(3.0))
                    .bg(alpha(theme::hex(0xffffff), 0.7)),
            )
            .child(
                stage
                    .place(34.0, y + 3.0, 70.0 + 14.0 * (index % 2) as f32, 6.0)
                    .rounded(stage.s(3.0))
                    .bg(alpha(theme::hex(0xffffff), 0.85)),
            );
    }
    out.push(panel.into_any_element());
    out.push(cursor(
        stage,
        |k| if k >= 2 { (322.0, 30.0) } else { (420.0, 300.0) },
        |k| k == 3,
        |k| (2..=4).contains(&k),
    ));
    out
}

pub const DIRECT_STEPS: &[u32] = &[800, 1500, 700, 500, 1300, 900, 2000];
const CARD_BOX: (f32, f32, f32, f32) = (170.0, 34.0, 300.0, 292.0);
const QC_BUTTON: (f32, f32) = (196.0, 196.0);
const CODE: [&str; 6] = ["4", "8", "2", "9", "1", "7"];

fn address_part(stage: &Stage) -> Div {
    let p = stage.palette;
    let typed = stage.value(Motion::Glide, |k| if k >= 1 { 1.0 } else { 0.0 });
    let found = stage.fade(|k| k >= 2);
    stage
        .place(0.0, 0.0, CARD_BOX.2, CARD_BOX.3)
        .child(
            stage
                .place(0.0, 26.0, CARD_BOX.2, 30.0)
                .flex()
                .justify_center()
                .child(icon(Icon::TentacleLogo, stage.s(28.0), p.brand)),
        )
        .child(
            stage
                .place(0.0, 64.0, CARD_BOX.2, 18.0)
                .flex()
                .justify_center()
                .text_size(stage.s(13.0))
                .font_weight(theme::WEIGHT_BOLD)
                .text_color(p.text_primary)
                .child(t!("whatsNew:sceneDirectField")),
        )
        .child(
            stage
                .place(20.0, 96.0, 260.0, 30.0)
                .rounded(stage.s(8.0))
                .bg(p.fill_soft)
                .border_1()
                .border_color(if found > 0.5 { p.border_focus } else { p.border_subtle })
                .child(
                    stage
                        .place(10.0, 8.0, 236.0 * typed, 14.0)
                        .overflow_hidden()
                        .text_size(stage.s(10.0))
                        .text_color(p.text_primary)
                        .whitespace_nowrap()
                        .child(t!("whatsNew:sceneDirectAddress")),
                ),
        )
        .child(
            stage
                .place(20.0, 134.0, 260.0, 14.0)
                .opacity(found)
                .flex()
                .items_center()
                .gap(stage.s(4.0))
                .text_size(stage.s(9.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.status_success)
                .child(icon(Icon::CheckCircleFill, stage.s(11.0), p.status_success))
                .child(t!("whatsNew:sceneDirectFound")),
        )
        .child(
            chip(
                stage,
                QC_BUTTON.0 - CARD_BOX.0,
                QC_BUTTON.1 - CARD_BOX.1,
                t!("auth:quickConnectUse"),
                Some(Icon::Lightning),
                true,
            )
            .opacity(found),
        )
}

fn code_part(stage: &Stage) -> Div {
    let p = stage.palette;
    let approved = stage.value(Motion::Fast, |k| if k >= 5 { 1.0 } else { 0.0 });
    let mut part = stage.place(0.0, 0.0, CARD_BOX.2, CARD_BOX.3).child(
        stage
            .place(0.0, 40.0, CARD_BOX.2, 18.0)
            .flex()
            .justify_center()
            .text_size(stage.s(13.0))
            .font_weight(theme::WEIGHT_BOLD)
            .text_color(p.text_primary)
            .child(t!("whatsNew:sceneQuickConnect")),
    );
    for (index, digit) in CODE.iter().enumerate() {
        let shown = stage.stagger(4, index, 60.0);
        part = part.child(
            stage
                .place(36.0 + index as f32 * 39.0, 84.0 + 6.0 * (1.0 - shown), 32.0, 40.0)
                .opacity(shown)
                .rounded(stage.s(8.0))
                .bg(p.fill_soft)
                .border_1()
                .border_color(if approved > 0.5 {
                    p.status_success
                } else {
                    p.border_strong
                })
                .flex()
                .items_center()
                .justify_center()
                .text_size(stage.s(17.0))
                .font_weight(theme::WEIGHT_BOLD)
                .text_color(p.text_primary)
                .child(*digit),
        );
    }
    part.child(
        stage
            .place(0.0, 140.0, CARD_BOX.2, 14.0)
            .flex()
            .justify_center()
            .text_size(stage.s(9.5))
            .text_color(p.text_secondary)
            .child(t!("whatsNew:sceneQuickConnectHint")),
    )
    .child(
        stage
            .place(0.0, 176.0, CARD_BOX.2, 30.0)
            .opacity(approved)
            .flex()
            .justify_center()
            .child(icon(Icon::CheckCircleFill, stage.s(28.0), p.status_success)),
    )
}

pub fn direct_jellyfin(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let asking = stage.fade(|k| k <= 3);
    let card = stage.fade(|k| k <= 5);
    let mut out: Vec<AnyElement> = vec![stage.place(0.0, 0.0, 640.0, 360.0).bg(p.surface_0).into_any_element()];
    for row in 0..2 {
        for col in 0..7 {
            let index = row * 7 + col;
            let shown = stage.stagger(6, index, 35.0);
            out.push(
                poster(stage, index, 33.0 + col as f32 * 84.0, 36.0 + row as f32 * 160.0, 70.0)
                    .opacity(shown)
                    .into_any_element(),
            );
        }
        out.push(
            line(stage, 33.0, 22.0 + row as f32 * 160.0, 90.0, true)
                .opacity(stage.fade(|k| k >= 6))
                .into_any_element(),
        );
    }
    out.push(
        stage
            .place(CARD_BOX.0, CARD_BOX.1, CARD_BOX.2, CARD_BOX.3)
            .opacity(card)
            .rounded(stage.s(14.0))
            .bg(p.surface_2)
            .border_1()
            .border_color(p.border_subtle)
            .shadow(theme::box_shadow(theme::shadows().elev_3))
            .child(address_part(stage).opacity(asking))
            .child(code_part(stage).opacity(1.0 - asking))
            .into_any_element(),
    );
    out.push(cursor(
        stage,
        |k| {
            if k >= 2 {
                (QC_BUTTON.0 + 70.0, QC_BUTTON.1 + 12.0)
            } else {
                (470.0, 320.0)
            }
        },
        |k| k == 3,
        |k| (2..=3).contains(&k),
    ));
    out
}
