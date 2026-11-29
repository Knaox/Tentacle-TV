//! L'état vide d'une page — `components/ViewStates.tsx` › `EmptyState` : centré (`gap-3 px-8 py-12`), la
//! pastille de l'icône (56 points, `--fill-soft`, glyphe de 24 en `--text-secondary`), ce qui manque
//! (`oc-heading text-lg`), l'explication (448 points au plus, `text-sm leading-relaxed`, tertiaire) et
//! le geste qui remplit la page (`EMPTY_ACTION_CLASS` : capsule de 40, `--fill-soft`, survol `--fill-strong`).

use std::rc::Rc;

use gpui::{AnyElement, App, Div, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_650, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{route, t};

use crate::paths;

/// Un geste de l'état vide.
pub struct EmptyAction {
    pub id: &'static str,
    pub glyph: Icon,
    pub label: String,
    pub run: Rc<dyn Fn(&mut App)>,
}

impl EmptyAction {
    /// « Rechercher de la musique » (`views.findMusic`), vers la recherche.
    pub fn find_music() -> Self {
        Self {
            id: "octave-empty-find",
            glyph: Icon::MagnifyingGlass,
            label: t!("music:views.findMusic"),
            run: Rc::new(|cx| route::navigate(paths::SEARCH, cx)),
        }
    }
}

fn action(action: EmptyAction) -> AnyElement {
    let p = theme::palette();
    let run = action.run;
    div()
        .id(SharedString::from(action.id))
        .flex()
        .h_10()
        .items_center()
        .gap_2()
        .px_5()
        .rounded_full()
        .bg(p.fill_soft)
        .hover(move |style| style.bg(p.fill_strong))
        .text_sm()
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(p.text_primary)
        .cursor_pointer()
        .child(icon(action.glyph, px(16.0), p.text_primary))
        .child(action.label)
        .on_click(move |_, _, cx| run(cx))
        .into_any_element()
}

pub fn empty(glyph: Option<Icon>, title: String, body: Option<String>, actions: Vec<EmptyAction>) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .px_8()
        .py_12()
        .children(glyph.map(|glyph| {
            div()
                .mb_1()
                .flex()
                .size(px(56.0))
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(p.fill_soft)
                .child(icon(glyph, px(24.0), p.text_secondary))
        }))
        .child(
            div()
                .font_family(FONT_DISPLAY)
                .font_weight(WEIGHT_650)
                .text_size(px(18.0))
                .line_height(px(28.0))
                .text_color(p.text_primary)
                .child(title),
        )
        .children(body.filter(|body| !body.is_empty()).map(|body| {
            div()
                .max_w(px(448.0))
                .text_center()
                .text_sm()
                .line_height(px(14.0 * 1.625))
                .text_color(p.text_tertiary)
                .child(body)
        }))
        .when(!actions.is_empty(), |state| {
            state.child(
                div()
                    .mt_2()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap_2()
                    .children(actions.into_iter().map(action)),
            )
        })
}

/// `ErrorState` : le message (`text-sm`, secondaire), puis « Réessayer » à la façon d'un geste d'état
/// vide (`py-16`). Jamais le code du refus : CEF ne le montre pas.
pub fn error(message: String, retry: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .px_4()
        .py_16()
        .child(
            div()
                .text_center()
                .text_sm()
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(message),
        )
        .child(
            div()
                .id("octave-error-retry")
                .flex()
                .h_10()
                .items_center()
                .px_5()
                .rounded_full()
                .bg(p.fill_soft)
                .hover(move |style| style.bg(p.fill_strong))
                .text_sm()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .cursor_pointer()
                .child(t!("music:common.retry"))
                .on_click(retry),
        )
}
