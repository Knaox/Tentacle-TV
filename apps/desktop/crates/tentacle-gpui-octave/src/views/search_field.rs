//! LE CHAMP DE RECHERCHE : ce qu'on tape est le titre de la page, en très grand. Entrée cherche ; à droite,
//! effacer et chercher.
use gpui::{App, Div, Entity, Window, div, prelude::*, px, relative};
use gpui_base::input::InputState;
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, IconButton, ThemedInput, focus_on_press};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{route, t, theme};

use crate::paths;

/// La taille de la saisie : `clamp(66px, 11.2vw, 190px)` pour un mot, plus petite quand elle s'allonge.
fn size_of(text: &str, window: &Window) -> f32 {
    let whole = f32::from(window.viewport_size().width);
    let long = text.chars().count();
    let share = match long {
        1..=12 => 1.0,
        13..=22 => 0.72,
        // Vide (l'invite se lit en entier), ou une longue saisie.
        _ => 0.5,
    };
    ((whole * 0.112).clamp(66.0, 150.0) * share).max(40.0)
}

pub fn field(input_state: &Entity<InputState>, window: &mut Window, cx: &mut App) -> Div {
    let p = theme::palette();
    let text = input_state.read(cx).value().to_string();
    let has_text = !text.trim().is_empty();
    let size = size_of(&text, window);
    let (clearing, sending) = (input_state.clone(), input_state.clone());
    let clear = (!text.is_empty()).then(|| {
        IconButton::new("octave-search-clear", Icon::X)
            .title(t!("music:search.clear"))
            .on_click(move |_, window, cx| {
                clearing.update(cx, |state, cx| state.set_value("", window, cx));
                route::replace(paths::SEARCH, cx);
            })
    });
    let submit = IconButton::new("octave-search-submit", Icon::MagnifyingGlass)
        .size(ButtonSize::Large)
        .variant(if has_text {
            ButtonVariant::Play
        } else {
            ButtonVariant::Soft
        })
        .disabled(!has_text)
        .title(t!("music:search.submit"))
        .on_click(move |_, _, cx| {
            let text = sending.read(cx).value().trim().to_owned();
            route::navigate(format!("{}?q={}", paths::SEARCH, paths::encode(&text)).as_str(), cx);
        });
    let field = div()
        .flex_1()
        .min_w_0()
        .h(px(size * 1.12))
        .flex()
        .items_center()
        .font_family(theme::title_family(px(size)))
        .font_weight(theme::WEIGHT_EXTRABOLD)
        .text_size(px(size))
        .line_height(relative(1.1))
        .text_color(p.text_primary)
        .child(div().flex_1().min_w_0().child(ThemedInput::new(input_state)));
    div()
        .w_full()
        .h(px(150.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(field.on_mouse_down(gpui::MouseButton::Left, focus_on_press(input_state)))
        .children(clear)
        .child(submit)
}
