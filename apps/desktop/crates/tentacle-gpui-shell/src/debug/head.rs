//! L'EN-TÊTE du panneau de débogage (`PlayerDebugPanel.tsx` › `.dbg-head`) : le titre (on déplace
//! le panneau par là), puis les boutons — épingler, copier le diagnostic, fermer.
use gpui::{ClipboardItem, Context, Div, FontWeight, MouseButton, MouseDownEvent, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, hex_alpha};

use super::state::{DebugMenu, DragWhat};
use super::views::{FG, FG_2, MONO, OK};

/// `.dbg-iconbtn` : 28 de haut, 8 de rayon, `--dbg-fg-2` ; au survol, un voile et `--dbg-fg`.
fn icon_button(id: &'static str, child: impl IntoElement) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .relative()
        .children(tentacle_gpui_kit::bench::probe(id))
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

/// L'en-tête : seule la zone du TITRE déplace le panneau. Les boutons sont ses VOISINS, jamais ses
/// enfants : un appui sur eux qui commençait un glisser posait le voile du glisser (`drag_catcher`,
/// qui couvre la fenêtre) avant le relâché — le clic n'aboutissait jamais (I-2 : « Copier » et la
/// croix ne faisaient rien).
pub(super) fn head(menu: &DebugMenu, cx: &mut Context<DebugMenu>) -> Div {
    let handle = div()
        .id("dbg-head-drag")
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(10.0))
        .h(px(28.0))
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
                .child(tentacle_gpui_kit::debug::platform_traits(cx).shell_label()),
        );
    let (pin_icon, pin_tip, pin_color) = if menu.pinned {
        (
            Icon::PushPinFill,
            "Désépingler : se retire avec les commandes du lecteur",
            OK,
        )
    } else {
        (Icon::PushPin, "Épingler : reste affiché pendant la lecture", FG_2)
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.0))
        .pl(px(14.0))
        .pr(px(10.0))
        .py(px(10.0))
        .child(handle)
        .child(
            icon_button("dbg-pin", icon(pin_icon, px(14.0), pin_color))
                .tooltip(tentacle_gpui_kit::components::tip(pin_tip))
                .on_click(cx.listener(|menu, _, _, cx| menu.toggle_pin(cx))),
        )
        .child(
            icon_button("dbg-copy", "Copier").on_click(cx.listener(|menu, _, _, cx| {
                // Le rapport se relit à l'instant du geste (le panneau peut être sur « Actions »).
                menu.refresh(cx);
                let text = menu.report(cx);
                // Le rapport va AUSSI dans un fichier : un presse-papiers n'est pas toujours à
                // portée (une machine d'essai à distance, un banc sans clavier réel).
                let written = super::report::write(&text);
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                menu.say(
                    match written {
                        Some(path) => format!("diagnostic copié — aussi écrit : {}", path.display()),
                        None => "diagnostic copié dans le presse-papiers".to_owned(),
                    },
                    cx,
                );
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
