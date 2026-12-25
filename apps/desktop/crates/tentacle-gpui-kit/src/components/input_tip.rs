//! La place d'un `Input` dans un champ du kit (`Field`, `SearchField`) : vide, une INVITE qui ne tient
//! pas dans la largeur du champ se lit entière au survol (H-6 : « on ne voit pas tout le texte » de la
//! recherche de « Mes demandes »). Les champs des vues d'extension passent par ces deux champs.
//!
//! La largeur est celle du champ à sa dernière peinture (une sonde `canvas`), la longueur celle de
//! l'invite mise en forme dans la police du texte : la bulle se décide AU SURVOL, jamais d'après une
//! largeur qu'on n'a pas encore vue. Une invite qui tient, ou un champ rempli : aucune bulle.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext, Entity, IntoElement, ParentElement, Pixels, SharedString, StatefulInteractiveElement,
    Styled, TextRun, Window, canvas, div, font, prelude::*,
};
use gpui_base::input::InputState;

use super::tooltip::tip;
use crate::theme;

/// L'`Input` dans sa place (`flex-1 min-w-0`), avec la bulle de son invite quand elle est coupée.
pub(super) fn input_slot(
    state: &Entity<InputState>,
    font_size: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let key = state.entity_id().as_u64() as usize;
    let width = window
        .use_keyed_state(("input-slot-width", key), cx, |_, _| Rc::new(Cell::new(f32::MAX)))
        .read(cx)
        .clone();
    let seen = width.clone();
    let probe = canvas(
        move |bounds, _, _| seen.set(f32::from(bounds.size.width)),
        |_, _, _, _| {},
    )
    .absolute()
    .size_full();
    let watched = state.clone();
    div()
        .id(("input-slot", key))
        .relative()
        .flex_1()
        .min_w_0()
        .child(probe)
        .child(super::still_input::still_input(state))
        .tooltip(move |window, cx| {
            let field = watched.read(cx);
            let placeholder = field.presentation().placeholder().clone();
            let cut = field.value().is_empty()
                && !placeholder.is_empty()
                && text_width(&placeholder, font_size, window) > width.get();
            if cut {
                tip(placeholder)(window, cx)
            } else {
                cx.new(|_| Nothing).into()
            }
        })
        .into_any_element()
}

/// La largeur du texte dans la police des champs.
fn text_width(text: &SharedString, size: Pixels, window: &mut Window) -> f32 {
    let run = TextRun {
        len: text.len(),
        // Le repli d'emoji, comme le champ qu'elle mesure (il hérite de celui de la racine).
        font: gpui::Font {
            fallbacks: theme::emoji::fallbacks(),
            ..font(theme::FONT_TEXT)
        },
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    f32::from(window.text_system().shape_line(text.clone(), size, &[run], None).width)
}

/// Aucune bulle (GPUI demande une vue à chaque survol).
struct Nothing;

impl gpui::Render for Nothing {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}
