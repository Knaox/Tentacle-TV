//! 1.50 — LES MISES À JOUR SANS INSISTER, et SE DÉCONNECTER DEPUIS UN PROFIL.
//!
//! `QuietUpdatesScene` : la fenêtre d'une mise à jour, « Ne plus m'informer des mises à jour »,
//! puis Réglages › Cet appareil où l'interrupteur se retrouve — et se rallume.
//! `SignOutScene` : le menu du compte d'un profil, « Se déconnecter », la fenêtre qui rappelle le
//! serveur (son adresse entière) et « Oublier aussi ce serveur sur cet appareil », coché.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::faux::{chip, cursor, line, poster, toggle, tone};
use super::stage::{Motion, Stage};

/// Le fond d'une scène de fenêtre : l'accueil, effacé derrière.
fn backdrop_row(stage: &Stage, out: &mut Vec<AnyElement>) {
    out.push(
        stage
            .place(0.0, 0.0, 640.0, 360.0)
            .bg(stage.palette.surface_0)
            .into_any_element(),
    );
    for index in 0..7 {
        out.push(
            poster(stage, index + 5, 33.0 + index as f32 * 84.0, 120.0, 70.0)
                .opacity(0.35)
                .into_any_element(),
        );
    }
}

fn dialog(stage: &Stage, x: f32, y: f32, w: f32, h: f32) -> Div {
    let p = stage.palette;
    stage
        .place(x, y, w, h)
        .rounded(stage.s(14.0))
        .bg(p.surface_modal)
        .border_1()
        .border_color(p.border_subtle)
        .shadow(theme::box_shadow(theme::shadows().elev_3))
}

fn text(stage: &Stage, x: f32, y: f32, w: f32, size: f32, content: String) -> Div {
    stage
        .place(x, y, w, size * 3.2)
        .text_size(stage.s(size))
        .line_height(stage.s(size * 1.4))
        .text_color(stage.palette.text_secondary)
        .child(content)
}

pub const QUIET_STEPS: &[u32] = &[900, 1100, 400, 900, 1200, 400, 1800];
const POPUP: (f32, f32) = (160.0, 58.0);
const PANEL: (f32, f32) = (150.0, 80.0);
const SWITCH: (f32, f32) = (262.0, 19.0);

pub fn quiet_updates(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let mut out = Vec::new();
    backdrop_row(stage, &mut out);
    let popup = stage.fade(|k| k <= 2);
    let panel = stage.fade(|k| k >= 4);
    let on = stage.value(Motion::Fast, |k| if (3..=5).contains(&k) { 1.0 } else { 0.0 });
    out.push(
        dialog(stage, POPUP.0, POPUP.1, 320.0, 204.0)
            .opacity(popup)
            .child(
                stage
                    .place(24.0, 22.0, 26.0, 26.0)
                    .child(icon(Icon::ArrowCircleUp, stage.s(26.0), p.brand)),
            )
            .child(
                text(
                    stage,
                    24.0,
                    58.0,
                    272.0,
                    13.0,
                    t!("appUpdate:normalTitle", version = "1.51.0"),
                )
                .font_weight(theme::WEIGHT_BOLD)
                .text_color(p.text_primary),
            )
            .child(text(stage, 24.0, 82.0, 272.0, 9.5, t!("appUpdate:normalBody")))
            .child(chip(stage, 24.0, 136.0, t!("appUpdate:later"), None, false))
            .child(chip(
                stage,
                104.0,
                136.0,
                t!("appUpdate:update"),
                Some(Icon::ArrowCircleUp),
                true,
            ))
            .child(
                text(stage, 24.0, 174.0, 272.0, 9.0, t!("appUpdate:quietLabel"))
                    .text_color(p.text_tertiary)
                    .underline(),
            )
            .into_any_element(),
    );
    out.push(
        dialog(stage, PANEL.0, PANEL.1, 340.0, 150.0)
            .opacity(panel)
            .child(
                text(
                    stage,
                    18.0,
                    16.0,
                    300.0,
                    9.0,
                    t!("settingsWeb:groups.security.thisDevice").to_uppercase(),
                )
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary),
            )
            .child(
                stage
                    .place(18.0, 36.0, 304.0, 56.0)
                    .rounded(stage.s(8.0))
                    .bg(p.fill_faint)
                    .child(
                        text(stage, 12.0, 10.0, 236.0, 10.0, t!("appUpdate:quietLabel"))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(line(stage, 12.0, 32.0, 200.0, false))
                    .child(line(stage, 12.0, 42.0, 150.0, false))
                    .child(toggle(stage, SWITCH.0, SWITCH.1, on)),
            )
            .child(
                stage
                    .place(18.0, 102.0, 304.0, 34.0)
                    .rounded(stage.s(8.0))
                    .bg(p.fill_faint)
                    .child(line(stage, 12.0, 14.0, 120.0, true)),
            )
            .into_any_element(),
    );
    let switch = (PANEL.0 + 18.0 + SWITCH.0 + 15.0, PANEL.1 + 36.0 + SWITCH.1 + 9.0);
    out.push(cursor(
        stage,
        |k| match k {
            0 => (470.0, 320.0),
            1..=3 => (POPUP.0 + 90.0, POPUP.1 + 181.0),
            _ => switch,
        },
        |k| k == 2 || k == 5,
        |k| k >= 1,
    ));
    out
}

pub const SIGN_OUT_STEPS: &[u32] = &[800, 900, 400, 1000, 400, 1000, 400, 1800];
const AVATAR: (f32, f32) = (590.0, 14.0);
const MENU: (f32, f32) = (430.0, 50.0);
const DIALOG: (f32, f32) = (170.0, 66.0);

fn avatar(stage: &Stage, x: f32, y: f32, side: f32) -> Div {
    stage
        .place(x, y, side, side)
        .rounded(stage.s(side / 2.0))
        .bg(tone(stage, 2))
        .flex()
        .items_center()
        .justify_center()
        .text_size(stage.s(side * 0.45))
        .font_weight(theme::WEIGHT_BOLD)
        .text_color(theme::hex(0xffffff))
        .child(
            t!("whatsNew:sceneFamilyMember")
                .chars()
                .next()
                .unwrap_or('A')
                .to_string(),
        )
}

fn menu_row(stage: &Stage, y: f32, glyph: Icon, label: String, danger: bool) -> Div {
    let p = stage.palette;
    let ink = if danger { p.status_error } else { p.text_primary };
    stage
        .place(8.0, y, 174.0, 22.0)
        .px(stage.s(8.0))
        .flex()
        .items_center()
        .gap(stage.s(7.0))
        .rounded(stage.s(6.0))
        .text_size(stage.s(9.5))
        .text_color(ink)
        .child(icon(glyph, stage.s(11.0), ink))
        .child(label)
}

pub fn sign_out(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let mut out = Vec::new();
    backdrop_row(stage, &mut out);
    let menu = stage.fade(|k| (3..=4).contains(&k));
    let dialog_on = stage.fade(|k| k >= 5);
    let checked = stage.value(Motion::Fast, |k| if k >= 6 { 1.0 } else { 0.0 });
    let address = t!("whatsNew:sceneServerAddress");
    let name = t!("whatsNew:sceneFamilyMember");
    out.push(avatar(stage, AVATAR.0, AVATAR.1, 28.0).into_any_element());
    out.push(
        stage
            .place(MENU.0, MENU.1, 190.0, 146.0)
            .opacity(menu)
            .rounded(stage.s(10.0))
            .bg(p.surface_dropdown)
            .border_1()
            .border_color(p.border_subtle)
            .shadow(theme::box_shadow(theme::shadows().elev_2))
            .child(avatar(stage, 12.0, 12.0, 26.0))
            .child(
                text(stage, 46.0, 12.0, 136.0, 10.0, name.clone())
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary),
            )
            .child(text(stage, 46.0, 27.0, 140.0, 7.5, address.clone()).text_color(p.text_tertiary))
            .child(menu_row(
                stage,
                50.0,
                Icon::Users,
                t!("accountAccess:actions.switchProfile"),
                false,
            ))
            .child(menu_row(stage, 74.0, Icon::Globe, t!("nav:changeServer"), false))
            .child(stage.place(8.0, 102.0, 174.0, 1.0).bg(p.border_subtle))
            .child(menu_row(stage, 110.0, Icon::SignOut, t!("profile:signOut"), true))
            .into_any_element(),
    );
    let mut confirm = chip(stage, 186.0, 176.0, t!("auth:signOutConfirm"), None, false);
    confirm = confirm.bg(p.status_error).text_color(theme::hex(0xffffff)).border_0();
    out.push(
        dialog(stage, DIALOG.0, DIALOG.1, 300.0, 212.0)
            .opacity(dialog_on)
            .child(
                text(stage, 20.0, 20.0, 260.0, 13.0, t!("auth:signOutTitle"))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(p.text_primary),
            )
            .child(text(
                stage,
                20.0,
                46.0,
                260.0,
                9.5,
                t!("auth:signOutMessage", server = address, name = name),
            ))
            .child(
                stage
                    .place(20.0, 104.0, 14.0, 14.0)
                    .rounded(stage.s(4.0))
                    .border_1()
                    .border_color(if checked > 0.5 { p.accent } else { p.border_strong })
                    .bg(if checked > 0.5 { p.accent } else { p.fill_faint })
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .opacity(checked)
                            .child(icon(Icon::CheckBold, stage.s(9.0), p.on_accent)),
                    ),
            )
            .child(
                text(stage, 42.0, 104.0, 238.0, 9.5, t!("auth:signOutForgetServer"))
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .text_color(p.text_primary),
            )
            .child(text(stage, 42.0, 120.0, 238.0, 8.5, t!("auth:signOutForgetServerHint")).text_color(p.text_tertiary))
            .child(chip(stage, 104.0, 176.0, t!("common:cancel"), None, false))
            .child(confirm)
            .into_any_element(),
    );
    out.push(cursor(
        stage,
        |k| match k {
            0 => (450.0, 320.0),
            1 | 2 => (AVATAR.0 + 14.0, AVATAR.1 + 16.0),
            3 | 4 => (MENU.0 + 70.0, MENU.1 + 121.0),
            _ => (DIALOG.0 + 27.0, DIALOG.1 + 111.0),
        },
        |k| k == 2 || k == 4 || k == 6,
        |k| k >= 1,
    ));
    out
}
