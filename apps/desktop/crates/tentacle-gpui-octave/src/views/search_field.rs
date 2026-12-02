//! Le champ de la recherche — `search/SearchView.tsx` : la loupe, le texte, ✕ (vide le champ et revient à
//! la recherche nue), cerné de la teinte franche quand il a le focus ; à côté, « Rechercher ».

use gpui::{App, Div, Entity, Focusable, Window, div, prelude::*, px};
use gpui_base::input::InputState;
use tentacle_gpui_kit::components::ThemedInput;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::{t, theme};

use crate::paths;

pub fn field(input_state: &Entity<InputState>, window: &mut Window, cx: &mut App) -> Div {
    let p = theme::palette();
    let oc = crate::theme::palette();
    let input = input_state.clone();
    let has_text = !input_state.read(cx).value().is_empty();
    // `focus:border-octave-accent` : le champ saisi se cerne de la teinte franche.
    let focused = input_state.read(cx).focus_handle(cx).is_focused(window);
    let field = div()
        .relative()
        .flex()
        .flex_1()
        .min_w_0()
        .h_12()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(if focused { oc.accent } else { oc.line })
        .bg(p.fill_subtle)
        .pl_12()
        .pr_12()
        .text_base()
        .text_color(p.text_primary)
        .child(
            div()
                .absolute()
                .left_4()
                .child(icon(Icon::MagnifyingGlass, px(20.0), p.text_tertiary)),
        )
        .child(div().flex_1().child(ThemedInput::new(input_state)))
        .children(has_text.then(|| {
            div()
                .id("octave-search-clear")
                .absolute()
                .right_2()
                .flex()
                .size_9()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .child(icon(Icon::X, px(16.0), p.text_tertiary))
                .on_click(move |_, window, cx| {
                    input.update(cx, |state, cx| state.set_value("", window, cx));
                    route::replace(paths::SEARCH, cx);
                })
        }));
    // « Rechercher » (`octave-pill h-12 px-5 text-sm font-bold bg-fill-subtle`), éteint sans texte.
    let submit = {
        let input = input_state.clone();
        div()
            .id("octave-search-submit")
            .flex()
            .flex_none()
            .h_12()
            .items_center()
            .rounded_full()
            .px_5()
            .bg(p.fill_subtle)
            .text_sm()
            .font_weight(theme::WEIGHT_BOLD)
            .text_color(p.text_primary)
            .child(t!("music:search.submit"))
            .when(!has_text, |button| button.opacity(0.4))
            .when(has_text, |button| {
                button
                    .cursor_pointer()
                    .hover(move |style| style.bg(oc.hover))
                    .on_click(move |_, _, cx| {
                        let text = input.read(cx).value().trim().to_owned();
                        route::navigate(format!("{}?q={}", paths::SEARCH, paths::encode(&text)).as_str(), cx);
                    })
            })
    };
    div()
        .flex()
        .max_w(px(672.0))
        .items_center()
        .gap_2()
        .child(field)
        .child(submit)
}
