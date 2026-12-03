//! L'onglet « Diagnostic » du menu de débogage (`DebugDiagnosticView.tsx`, `debugDiagnostic.css`) :
//! le VERDICT d'abord (« Lecture », sur toute la largeur), puis les relevés par section, repliables.
use gpui::{Context, Div, FontWeight, div, prelude::*, px, radians};
use tentacle_gpui_kit::debug::DebugSection;
use tentacle_gpui_kit::icons::{Icon, icon};

use super::state::DebugMenu;
use super::views::{BAD, FG, FG_3, MONO, RAISED, small_caps, tone};

/// L'onglet « Diagnostic » : le VERDICT d'abord (sur toute la largeur), puis les relevés par
/// section, repliables (le pli se garde).
pub fn diagnostic_view(menu: &DebugMenu, cx: &mut Context<DebugMenu>) -> Vec<Div> {
    menu.sections
        .iter()
        .map(|section| {
            if section.emphasis {
                return verdict(section);
            }
            let open = !menu.folded.contains(&section.title);
            let bad = section
                .lines
                .iter()
                .filter(|(_, _, state)| *state == Some(false))
                .count();
            let title = section.title.clone();
            let caret = icon(Icon::CaretDownBold, px(11.0), FG_3).with_transformation(gpui::Transformation::rotate(
                radians(if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 }),
            ));
            let head = div()
                .id(gpui::ElementId::Name(format!("dbg-section-{title}").into()))
                .flex()
                .items_center()
                .gap(px(6.0))
                .p(px(4.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .child(caret)
                .child(small_caps(&section.title))
                .when(!open, |head| {
                    let count = if bad > 0 {
                        format!("{bad} à voir")
                    } else {
                        section.lines.len().to_string()
                    };
                    head.child(
                        div()
                            .ml_auto()
                            .font_family(MONO)
                            .text_size(px(11.0))
                            .text_color(if bad > 0 { BAD } else { FG_3 })
                            .child(count),
                    )
                })
                .on_click(cx.listener(move |menu, _, _, cx| menu.toggle_section(&title, cx)));
            let lines = open.then(|| {
                div()
                    .px(px(4.0))
                    .pt(px(2.0))
                    .children(section.lines.iter().map(|(key, value, state)| {
                        div()
                            .flex()
                            .justify_between()
                            .gap(px(12.0))
                            .py(px(1.5))
                            .font_family(MONO)
                            .text_size(px(11.5))
                            .child(div().flex_none().text_color(FG_3).child(key.clone()))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(tone(*state, FG))
                                    .child(value.clone()),
                            )
                    }))
            });
            div().mt(px(10.0)).child(head).children(lines)
        })
        .collect()
}

/// `.dbg-verdict` : le titre, puis les phrases du verdict, la clé sur 76.
fn verdict(section: &DebugSection) -> Div {
    let card = div()
        .px(px(12.0))
        .py(px(10.0))
        .rounded(px(10.0))
        .bg(RAISED)
        .children(section.lines.iter().map(|(key, value, state)| {
            div()
                .flex()
                .gap(px(10.0))
                .py(px(2.0))
                .child(
                    div()
                        .flex_none()
                        .w(px(76.0))
                        .text_size(px(12.0))
                        .text_color(FG_3)
                        .child(key.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tone(*state, FG))
                        .child(value.clone()),
                )
        }));
    div()
        .mt(px(2.0))
        .child(small_caps(&section.title).mx(px(4.0)).mb(px(4.0)))
        .child(card)
}
