//! LES MORCEAUX du milieu de la colonne (`lists.rs`) : la ligne qui se prépare quand on la vise, celle qui déplie une
//! section, le compteur d'une extension, « Personnaliser », les filets d'une liste qui défile.
use gpui::{Bounds, Context, Div, SharedString, Stateful, canvas, div, fill, point, prelude::*, px, size};
use serde_json::json;
use tentacle_gpui_kit::column::{ColumnEntry, SectionAction};
use tentacle_gpui_kit::components::IconButton;
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{i18n, route, theme};

use super::row::row;
use super::{Column, fold};
use crate::nav_menu::NavMenu;

/// La page d'une ligne se PRÉPARE quand on la vise (`route::aimed`) ; celle d'une extension, par l'action
/// nommée de la zone qui la fournit.
pub(super) fn warming(line: Stateful<Div>, entry: &ColumnEntry) -> Stateful<Div> {
    if !entry.key.starts_with("nav-tab-page-") {
        return route::aimed(line, entry.address.clone());
    }
    let nav = entry.address.clone();
    line.on_hover(move |hovered, _, cx| {
        let data = json!({ "nav": nav });
        if let (true, Ok(action)) = (*hovered, cx.build_action("extensions::Warm", Some(data))) {
            // Après ce geste : sa fenêtre y est prise, l'action ne la trouverait pas et se perdrait (« window not
            // found » au journal, la page jamais préparée — jusqu'au 25/12/2026).
            cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
        }
    })
}

/// La ligne qui déplie une section longue, ou la replie (`fold.rs`).
pub(super) fn fold_line(
    name: &'static str,
    left: usize,
    unfolded: bool,
    thin: bool,
    cx: &mut Context<Column>,
) -> Stateful<Div> {
    let (glyph, label) = if unfolded {
        (Icon::CaretUp, i18n::tr("mue:column.less"))
    } else {
        let count = [("count", left.to_string())];
        (Icon::CaretDown, i18n::tr_with("mue:column.more", &count))
    };
    let id = SharedString::from(format!("nav-fold-{name}"));
    row(id, glyph, label.into(), false, thin).on_click(cx.listener(move |_, _, _, cx| {
        fold::toggle(name, cx);
        cx.notify();
    }))
}

/// Le geste d'un groupe, au bout de son intertitre.
pub(super) fn section_action(action: SectionAction) -> impl IntoElement {
    let run = action.run;
    div()
        .relative()
        .my(px(-9.0))
        .mr(px(-8.0))
        .child(crate::nav_places::place(action.key.clone()))
        .child(
            IconButton::new(action.key, action.icon)
                .size(tentacle_gpui_kit::components::ButtonSize::Small)
                .title(action.title)
                .on_click(move |_, window, cx| run(window, cx)),
        )
}

/// Le compteur d'une page ajoutée (`bar::set_page_counts`), discret ; repliée, un point en coin.
pub(super) fn tally(count: String, thin: bool) -> Div {
    let p = theme::palette();
    if thin {
        return div()
            .absolute()
            .top(px(6.0))
            .right(px(9.0))
            .size(px(7.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.accent);
    }
    div()
        .flex_none()
        .text_size(px(12.5))
        .font_weight(theme::WEIGHT_650)
        .text_color(p.accent)
        .child(count)
}

impl Column {
    /// Un filet en haut ou en bas de la liste quand il en reste au-delà : sans lui, à la taille minimale de la
    /// fenêtre, rien ne dit qu'elle défile. Lu à la PEINTURE : la liste vient d'être posée.
    /// `below` : celui du bas (repliée, les extensions qui suivent ont déjà le leur).
    pub(super) fn edges(&self, below: bool) -> gpui::Canvas<()> {
        let (scroll, line) = (self.scroll.clone(), theme::palette().border_subtle);
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let (top, most) = (-scroll.offset().y, scroll.max_offset().y);
                let mut rule = |y| {
                    let rule = Bounds::new(point(bounds.left(), y), size(bounds.size.width, px(1.0)));
                    window.paint_quad(fill(rule, line));
                };
                if top > px(1.0) {
                    rule(bounds.top());
                }
                if below && most - top > px(1.0) {
                    rule(bounds.bottom() - px(1.0));
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// « Personnaliser », en ligne.
    pub(super) fn customize_line(&self, thin: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = i18n::tr("mue:column.arrange").into();
        row("nav-customize".into(), Icon::SlidersHorizontal, label, false, thin)
            .on_click(cx.listener(|nav, _, _, cx| nav.toggle(NavMenu::Editor, cx)))
    }

    /// Le bouton « Personnaliser la colonne ».
    pub(super) fn customize(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let me = cx.weak_entity();
        // Panneau ouvert, sa bulle se poserait sur le titre du panneau.
        let open = self.open == Some(NavMenu::Editor);
        let hint = if open {
            String::new()
        } else {
            i18n::tr("mue:column.customize")
        };
        div()
            .relative()
            .my(px(-9.0))
            .mr(px(-8.0))
            .child(crate::nav_places::place("nav-customize"))
            .child(
                IconButton::new("nav-customize-button", Icon::SlidersHorizontal)
                    .size(tentacle_gpui_kit::components::ButtonSize::Small)
                    .title(hint)
                    .on(open)
                    .on_click(move |_, _, cx| {
                        me.update(cx, |nav, cx| nav.toggle(NavMenu::Editor, cx)).ok();
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{Action, Context, IntoElement, Render, TestAppContext, Window, div, point, prelude::*, px};
    use tentacle_gpui_kit::column::ColumnEntry;
    use tentacle_gpui_kit::icons::Icon;

    use super::warming;

    /// Celle que la zone des extensions fournit dans l'app (`tentacle-gpui-extensions/src/warm.rs`).
    #[derive(Clone, PartialEq, serde::Deserialize, schemars::JsonSchema, Action)]
    #[action(namespace = extensions)]
    struct Warm {
        nav: String,
    }

    struct Line(ColumnEntry);

    impl Render for Line {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            warming(div().id("line").size(px(100.0)), &self.0)
        }
    }

    #[gpui::test]
    fn the_page_of_an_extension_warms_when_its_line_is_aimed_at(cx: &mut TestAppContext) {
        let warmed = Rc::new(RefCell::new(Vec::new()));
        let heard = warmed.clone();
        cx.update(|cx| {
            cx.on_action(move |warm: &Warm, _| heard.borrow_mut().push(warm.nav.clone()));
        });
        let entry = ColumnEntry::new(
            "nav-tab-page-recettes:/recettes",
            "Recettes",
            Icon::CaretUp,
            "recettes:/recettes",
        );
        let (_, cx) = cx.add_window_view(|_, _| Line(entry));
        cx.update(|window, _| window.activate_window());
        cx.simulate_mouse_move(point(px(50.0), px(50.0)), None, gpui::Modifiers::default());
        cx.run_until_parked();
        assert_eq!(*warmed.borrow(), ["recettes:/recettes"]);
    }
}
