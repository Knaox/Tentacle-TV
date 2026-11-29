//! Les lignes de la boîte des personnes — `MemberRows.tsx` : une personne (son rond, son nom, une légende, ce qui se
//! fait à droite), un bouton rond de 44, le choix d'un droit (le sélecteur commun), un sur-titre de section.

use gpui::{AnyElement, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::components::{Select, tip};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

use super::playlist_members::RIGHTS;

pub(super) fn face(name: &str) -> AnyElement {
    let oc = crate::theme::palette();
    let initial: String = name
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    div()
        .flex()
        .size_9()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(oc.accent_soft)
        .text_sm()
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(oc.accent)
        .child(initial)
        .into_any_element()
}

/// Une personne : son rond, son nom, une légende, et ce qui se fait à droite.
pub(super) fn person(name: &str, caption: Option<String>, trailing: Vec<AnyElement>) -> AnyElement {
    let p = theme::palette();
    div()
        .flex()
        .min_h(px(56.0))
        .items_center()
        .gap_3()
        .py_2()
        .border_b_1()
        .border_color(p.border_subtle)
        .child(face(name))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .truncate()
                        .text_sm()
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(name.to_owned()),
                )
                .children(caption.map(|caption| {
                    div()
                        .truncate()
                        .text_size(px(13.0))
                        .text_color(p.text_tertiary)
                        .child(caption)
                })),
        )
        .children(trailing)
        .into_any_element()
}

pub(super) fn round(id: SharedString, glyph: Icon, label: String, disabled: bool) -> gpui::Stateful<gpui::Div> {
    let p = theme::palette();
    div()
        .id(id)
        .flex()
        .size_11()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .when(!disabled, |button| {
            button.cursor_pointer().hover(move |style| style.bg(p.fill_subtle))
        })
        .when(disabled, |button| button.opacity(0.5))
        .tooltip(tip(label))
        .child(icon(glyph, px(20.0), p.text_secondary))
}

pub(super) fn right_select(
    id: String,
    value: &str,
    on_change: impl Fn(&'static str, &mut gpui::App) + 'static,
) -> AnyElement {
    let mut select = Select::new(SharedString::from(id), value.to_owned());
    for right in RIGHTS {
        select = select.option(right, t!(&format!("musicPlaylistMembers:rights.{right}")));
    }
    select
        .on_select(move |key, _, cx| {
            if let Some(right) = RIGHTS.iter().find(|right| **right == key) {
                on_change(right, cx);
            }
        })
        .into_any_element()
}

pub(super) fn eyebrow(text: String) -> AnyElement {
    let p = theme::palette();
    div()
        .mb_1()
        .text_xs()
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(p.text_tertiary)
        .child(text.to_uppercase())
        .into_any_element()
}
