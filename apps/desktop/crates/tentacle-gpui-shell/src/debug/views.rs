//! L'onglet « Actions » du menu de débogage (`DebugActionsView.tsx`, `debugActions.css`) et les
//! COULEURS du menu ; l'onglet « Diagnostic » : `diagnostic.rs`.
//!
//! Le menu est SOMBRE dans les deux thèmes et OPAQUE (il flotte sur n'importe quoi, vidéo
//! comprise) : ses couleurs sont celles, écrites en dur, de `.dbg` (`--dbg-*`), pas des jetons.
use gpui::{AnimationExt, AnyElement, Context, Div, FontWeight, Rgba, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::debug::{DebugAction, DebugGroup, DebugStatus};
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};

use super::state::DebugMenu;

// `.dbg` : --dbg-bg, --dbg-raised, --dbg-line, --dbg-fg (-2, -3), --dbg-ok, --dbg-bad, --dbg-warn.
pub const BG: Rgba = hex(0x0C0C11);
pub const RAISED: Rgba = hex(0x16161D);
pub const LINE: Rgba = hex_alpha(0xFFFFFF, 0.09);
pub const FG: Rgba = hex(0xF4F2EE);
pub const FG_2: Rgba = hex_alpha(0xF4F2EE, 0.72);
pub const FG_3: Rgba = hex_alpha(0xF4F2EE, 0.5);
pub const OK: Rgba = hex(0x4ADE80);
pub const BAD: Rgba = hex(0xFB7185);
pub const WARN: Rgba = hex(0xFBBF24);
/// `--dbg-mono` (`ui-monospace, "SF Mono", Menlo…`) : Menlo, présente sur tout macOS.
pub const MONO: &str = tentacle_gpui_kit::theme::FONT_MONO;

pub(super) fn tone(state: Option<bool>, plain: Rgba) -> Rgba {
    match state {
        Some(true) => OK,
        Some(false) => BAD,
        None => plain,
    }
}

/// `.dbg-group__label` : 11 / 650, en capitales, `--dbg-fg-3`.
pub(super) fn small_caps(text: &str) -> Div {
    div()
        .text_size(px(11.0))
        .font_weight(FontWeight(650.0))
        .text_color(FG_3)
        .child(text.to_uppercase())
}

/// `.dbg-switch` : 34 × 20, le rond de 14 qui glisse de 14 (`--duration-hover`, `--ease-out`).
fn switch(id: &'static str, on: bool, disabled: bool) -> AnyElement {
    let knob = div()
        .absolute()
        .top(px(3.0))
        .size(px(14.0))
        .rounded(theme::RADIUS_PILL)
        .bg(hex(0xFFFFFF));
    div()
        .relative()
        .flex_none()
        .w(px(34.0))
        .h(px(20.0))
        .rounded(theme::RADIUS_PILL)
        .bg(if on { OK } else { hex_alpha(0xFFFFFF, 0.16) })
        .when(disabled, |el| el.opacity(0.35))
        .child(knob.with_animation(
            gpui::ElementId::Name(format!("dbg-switch-{id}-{on}").into()),
            gpui::Animation::new(theme::DURATION_HOVER).with_easing(theme::ease_out()),
            move |knob, t| knob.left(px(3.0 + 14.0 * if on { t } else { 1.0 - t })),
        ))
        .into_any_element()
}

/// Une ligne d'action (`.dbg-row`) : libellé et aide (ou la RAISON de l'indisponibilité), la
/// valeur en cours, l'interrupteur, la lettre ; ses choix dessous.
fn action_row(action: &DebugAction, status: Option<&DebugStatus>, first: bool, cx: &mut Context<DebugMenu>) -> Div {
    let unavailable = status.and_then(|status| status.unavailable.clone());
    let disabled = unavailable.is_some();
    let run = action.clone();
    let row: Stateful<Div> = div()
        .id(gpui::ElementId::Name(format!("dbg-row-{}", action.id).into()))
        .relative()
        .children(tentacle_gpui_kit::bench::probe(format!("dbg-row-{}", action.id)))
        .flex()
        .items_center()
        .gap(px(10.0))
        .pl(px(12.0))
        .pr(px(10.0))
        .py(px(8.0))
        .when(!first, |row| row.border_t_1().border_color(LINE))
        .when(!disabled, |row| {
            row.cursor_pointer().hover(|style| style.bg(hex_alpha(0xFFFFFF, 0.05)))
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if disabled { FG_3 } else { FG })
                        .child(action.label.clone()),
                )
                .child(
                    div()
                        .mt(px(1.0))
                        .text_size(px(11.5))
                        .line_height(px(15.5))
                        .text_color(if disabled { WARN } else { FG_3 })
                        .child(unavailable.unwrap_or_else(|| action.hint.clone())),
                ),
        )
        .children(
            status
                .and_then(|status| status.value.clone())
                .filter(|_| !disabled)
                .map(|value| {
                    div()
                        .flex_none()
                        .max_w(px(120.0))
                        .truncate()
                        .font_family(MONO)
                        .text_size(px(11.0))
                        .text_color(FG_2)
                        .child(value)
                }),
        )
        .children(
            action
                .switch
                .then(|| switch(action.id, status.and_then(|status| status.on) == Some(true), disabled)),
        )
        .child(
            div()
                .flex_none()
                .size(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.0))
                .border_1()
                .border_color(hex_alpha(0xFFFFFF, 0.18))
                .font_family(MONO)
                .text_size(px(10.0))
                .font_weight(FontWeight::BOLD)
                .text_color(FG_3)
                .child(action.key.to_uppercase()),
        )
        .on_click(cx.listener(move |menu, _, window, cx| {
            if !disabled {
                menu.run_action(&run, None, window, cx);
            }
        }));
    let choices = (!action.choices.is_empty()).then(|| {
        div()
            .flex()
            .flex_wrap()
            .gap(px(6.0))
            .px(px(12.0))
            .pb(px(10.0))
            .children(action.choices.iter().map(|(choice, label)| {
                let (run, choice) = (action.clone(), *choice);
                div()
                    .id(gpui::ElementId::Name(
                        format!("dbg-choice-{}-{choice}", action.id).into(),
                    ))
                    .relative()
                    .children(tentacle_gpui_kit::bench::probe(format!(
                        "dbg-choice-{}-{choice}",
                        action.id
                    )))
                    .h(px(24.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .rounded(theme::RADIUS_PILL)
                    .bg(hex_alpha(0xFFFFFF, 0.08))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(FG_2)
                    .when(disabled, |pill| pill.opacity(0.4))
                    .when(!disabled, |pill| {
                        pill.cursor_pointer().hover(|style| style.text_color(FG))
                    })
                    .child(label.clone())
                    .on_click(cx.listener(move |menu, _, window, cx| {
                        if !disabled {
                            menu.run_action(&run, Some(choice), window, cx);
                        }
                    }))
            }))
    });
    div().child(row).children(choices)
}

/// L'onglet « Actions » : chaque action qui EXISTE ici dans son groupe, avec son état ; puis, hors
/// lecture, combien d'autres attendent une lecture (jamais des lignes grisées).
pub fn actions_view(
    menu: &DebugMenu,
    actions: &[DebugAction],
    waiting: usize,
    cx: &mut Context<DebugMenu>,
) -> Vec<Div> {
    let mut groups = action_groups(menu, actions, cx);
    if waiting > 0 {
        groups.push(
            div()
                .mt(px(12.0))
                .mx(px(4.0))
                .text_size(px(11.5))
                .line_height(px(15.5))
                .text_color(FG_3)
                .child(format!(
                    "{waiting} option{s} de plus pendant une lecture : les bascules de mpv en direct, les pannes simulées.",
                    s = if waiting > 1 { "s" } else { "" }
                )),
        );
    }
    groups
}

fn action_groups(menu: &DebugMenu, actions: &[DebugAction], cx: &mut Context<DebugMenu>) -> Vec<Div> {
    DebugGroup::ORDER
        .iter()
        .enumerate()
        .filter_map(|(index, group)| {
            let rows: Vec<&DebugAction> = actions.iter().filter(|action| action.group == *group).collect();
            (!rows.is_empty()).then(|| {
                let card = div().overflow_hidden().rounded(px(10.0)).bg(RAISED).children(
                    rows.iter()
                        .enumerate()
                        .map(|(at, action)| action_row(action, menu.statuses.get(action.id), at == 0, cx)),
                );
                div()
                    .mt(px(if index == 0 { 2.0 } else { 12.0 }))
                    .child(small_caps(group.label()).mx(px(4.0)).mb(px(4.0)))
                    .child(card)
            })
        })
        .collect()
}
