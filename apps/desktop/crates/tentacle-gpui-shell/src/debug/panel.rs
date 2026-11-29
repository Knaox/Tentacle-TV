//! Le CADRE du menu de débogage (`PlayerDebugPanel.tsx`, `DebugButton.tsx`, `debugMenu.css`) : le
//! bouton replié « DEBUG » (déplaçable), puis le panneau — l'en-tête (on le déplace par là), les
//! onglets, le contenu qui défile, le pied (le retour du dernier geste) et la poignée.
use gpui::{
    BoxShadow, ClipboardItem, Context, Div, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Size, div,
    point, prelude::*, px,
};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, hex_alpha};

use super::state::{BUTTON_SIZE, DebugMenu, DragWhat, Tab};
use super::views::{BG, FG, FG_2, FG_3, LINE, MONO, OK, RAISED, WARN};

/// `.dbg-launch` : la pastille « DEBUG » (26 de haut, le point vert, la chasse fixe).
pub fn launch_button(menu: &DebugMenu, viewport: Size<Pixels>, cx: &mut Context<DebugMenu>) -> Div {
    let at = menu.button_at(viewport);
    div().absolute().left(at.x).top(at.y).child(
        div()
            .id("dbg-launch")
            .h(BUTTON_SIZE.height)
            .pl(px(8.0))
            .pr(px(10.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .rounded(theme::RADIUS_PILL)
            .bg(BG)
            .border_1()
            .border_color(hex_alpha(0x4ADE80, 0.4))
            .text_color(OK)
            .font_family(MONO)
            .text_size(px(10.0))
            .font_weight(FontWeight::BOLD)
            .cursor_move()
            .occlude()
            .child(div().size(px(6.0)).rounded(theme::RADIUS_PILL).bg(OK))
            .child("DEBUG")
            .tooltip(tentacle_gpui_kit::components::tip(format!(
                "Menu de débogage ({}). Glisser pour déplacer.",
                super::toggle_key::label()
            )))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|menu, event: &MouseDownEvent, window, cx| {
                    menu.start_drag(DragWhat::Button, event.position, window.viewport_size());
                    cx.notify();
                }),
            )
            .on_mouse_up(MouseButton::Left, cx.listener(|menu, _, _, cx| menu.end_drag(cx))),
    )
}

/// `.dbg-iconbtn` : 28 de haut, 8 de rayon, `--dbg-fg-2` ; au survol, un voile et `--dbg-fg`.
fn icon_button(id: &'static str, child: impl IntoElement) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .h(px(28.0))
        .min_w(px(28.0))
        .px(px(8.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .text_size(px(12.0))
        .text_color(FG_2)
        .cursor_pointer()
        .hover(|style| style.bg(hex_alpha(0xFFFFFF, 0.1)).text_color(FG))
        .child(child)
}

fn head(cx: &mut Context<DebugMenu>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.0))
        .pl(px(14.0))
        .pr(px(10.0))
        .py(px(10.0))
        .cursor_move()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|menu, event: &MouseDownEvent, window, cx| {
                menu.start_drag(DragWhat::Panel, event.position, window.viewport_size());
                cx.notify();
            }),
        )
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(14.0))
                .font_weight(FontWeight(650.0))
                .child("Débogage"),
        )
        .child(
            div()
                .px(px(8.0))
                .py(px(2.0))
                .rounded(theme::RADIUS_PILL)
                .bg(hex_alpha(0x4ADE80, 0.12))
                .text_color(OK)
                .font_family(MONO)
                .text_size(px(10.0))
                .font_weight(FontWeight::BOLD)
                .child(super::sections::shell_label()),
        )
        .child(div().flex_1())
        .child(
            icon_button("dbg-copy", "Copier").on_click(cx.listener(|menu, _, _, cx| {
                let text = super::sections::report(&menu.sections);
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                menu.say("diagnostic copié dans le presse-papiers".to_owned(), cx);
            })),
        )
        .child(
            icon_button("dbg-close", icon(Icon::XBold, px(14.0), FG_2))
                .tooltip(tentacle_gpui_kit::components::tip(format!(
                    "Fermer ({})",
                    super::toggle_key::label()
                )))
                .on_click(cx.listener(|menu, _, _, cx| {
                    menu.opened = None;
                    cx.notify();
                })),
        )
}

fn tabs(menu: &DebugMenu, cx: &mut Context<DebugMenu>) -> Div {
    let tab = |id: &'static str, label: &'static str, which: Tab, cx: &mut Context<DebugMenu>| {
        let selected = menu.tab == which;
        div()
            .id(id)
            .flex_1()
            .h(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.0))
            .text_size(px(12.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(if selected { FG } else { FG_3 })
            .when(selected, |tab| tab.bg(hex_alpha(0xFFFFFF, 0.12)))
            .cursor_pointer()
            .hover(|style| style.text_color(FG))
            .child(label)
            .on_click(cx.listener(move |menu, _, _, cx| menu.select_tab(which, cx)))
    };
    div()
        .flex()
        .flex_none()
        .gap(px(2.0))
        .mx(px(12.0))
        .mb(px(8.0))
        .p(px(3.0))
        .rounded(px(10.0))
        .bg(RAISED)
        .child(tab("dbg-tab-actions", "Actions", Tab::Actions, cx))
        .child(tab("dbg-tab-diagnostic", "Diagnostic", Tab::Diagnostic, cx))
}

fn foot(menu: &DebugMenu) -> Div {
    let base = div()
        .flex()
        .flex_none()
        .items_start()
        .gap(px(8.0))
        .min_h(px(38.0))
        .pl(px(14.0))
        .pr(px(26.0))
        .py(px(9.0))
        .border_t_1()
        .border_color(LINE)
        .text_size(px(12.0))
        .line_height(px(17.0))
        .text_color(FG_3);
    match &menu.feedback {
        Some((text, _)) => base
            .child(
                div()
                    .flex_none()
                    .mt(px(5.0))
                    .size(px(6.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(WARN),
            )
            .child(div().flex_1().min_w_0().text_color(FG).child(text.clone())),
        None => base.child(format!(
            "{} ouvre et ferme · une lettre lance son action",
            super::toggle_key::label()
        )),
    }
}

/// La poignée du coin (`.dbg-resize`) : l'équerre de 10, tirée pour redimensionner.
fn resize_handle(cx: &mut Context<DebugMenu>) -> Div {
    let stroke = |el: Div| el.absolute().bg(FG_3);
    div()
        .absolute()
        .right_0()
        .bottom_0()
        .size(px(18.0))
        .cursor_nwse_resize()
        .child(stroke(div()).right(px(3.0)).bottom(px(3.0)).w(px(1.0)).h(px(8.0)))
        .child(stroke(div()).right(px(3.0)).bottom(px(3.0)).w(px(8.0)).h(px(1.0)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|menu, event: &MouseDownEvent, window, cx| {
                menu.start_drag(DragWhat::Resize, event.position, window.viewport_size());
                cx.notify();
            }),
        )
}

/// Le panneau ouvert ; `appear` (0 → 1) : son apparition au pointeur (opacité, depuis 97 %).
pub fn panel(
    menu: &DebugMenu,
    viewport: Size<Pixels>,
    body: Vec<Div>,
    appear: f32,
    cx: &mut Context<DebugMenu>,
) -> Div {
    let size = menu.size_in(viewport);
    // `scale(0.97 → 1)` autour du centre : GPUI n'a pas d'échelle d'élément, la boîte se resserre.
    let inset = (1.0 - (0.97 + 0.03 * appear)) / 2.0;
    let at = menu.panel + point(size.width * inset, size.height * inset);
    let shown = size.map(|side| side * (1.0 - 2.0 * inset));
    div()
        .absolute()
        .left(at.x)
        .top(at.y)
        .w(shown.width)
        .h(shown.height)
        .opacity(appear)
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(14.0))
        .bg(BG)
        .text_color(FG)
        .font_family(theme::FONT_TEXT)
        .text_size(px(13.0))
        .line_height(px(18.0))
        .shadow(vec![
            BoxShadow {
                color: hex_alpha(0x000000, 0.9).into(),
                offset: point(px(0.0), px(24.0)),
                blur_radius: px(64.0),
                spread_radius: px(-12.0),
                inset: false,
            },
            BoxShadow {
                color: hex_alpha(0xFFFFFF, 0.14).into(),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(1.0),
                inset: false,
            },
        ])
        .occlude()
        .child(head(cx))
        .child(tabs(menu, cx))
        .child(
            div()
                .id("dbg-body")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(px(12.0))
                .pb(px(12.0))
                .children(body),
        )
        .child(foot(menu))
        .child(resize_handle(cx))
}

/// Pendant un glisser : un voile invisible sur toute la fenêtre suit le pointeur et le relâche.
pub fn drag_catcher(cx: &mut Context<DebugMenu>) -> Div {
    div()
        .absolute()
        .inset_0()
        .occlude()
        .on_mouse_move(cx.listener(|menu, event: &MouseMoveEvent, window, cx| {
            menu.drag_to(event.position, window.viewport_size());
            cx.notify();
        }))
        .on_mouse_up(MouseButton::Left, cx.listener(|menu, _, _, cx| menu.end_drag(cx)))
}
