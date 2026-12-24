//! LES PANNEAUX des réglages d'Octave, ceux de Tentacle : un titre et sa portée à droite, puis des lignes —
//! ce qui se règle, la phrase qui le dit, le contrôle à droite, un filet entre deux.
use gpui::{AnyElement, Div, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::components::{Titled as _, panel};
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// La marge d'un panneau, de chaque côté.
pub(super) const PAD: f32 = 22.0;

/// La portée : « Octave seulement » (la note), « Compte », « Cet appareil » ; au survol, ce que cela veut dire.
fn scope_badge(scope: &'static str) -> gpui::Stateful<Div> {
    let ink = theme::palette().text_tertiary;
    let glyph = match scope {
        "account" => Icon::CloudBold,
        "device" => Icon::MonitorBold,
        _ => Icon::MusicNoteBold,
    };
    div()
        .id(scope)
        .title(t!(&format!("settingsMobile:scope.{scope}A11y")))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.0))
        .text_color(ink)
        .text_size(px(12.0))
        .line_height(px(18.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .whitespace_nowrap()
        .child(icon(glyph, px(13.0), ink))
        .child(t!(&format!("settingsMobile:scope.{scope}")))
}

/// Un panneau : son titre, sa portée (« octave », « account », « device »), une phrase, ses lignes.
pub(super) fn section(title: String, caption: String, scope: &'static str, body: impl IntoElement) -> Div {
    let p = theme::palette();
    panel()
        .mb(px(14.0))
        .px(px(PAD))
        .py(px(20.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(16.0))
                        .line_height(px(22.0))
                        .font_weight(theme::WEIGHT_650)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .child(scope_badge(scope)),
        )
        .children((!caption.is_empty()).then(|| hint(caption).mt(px(2.0))))
        .child(body)
}

/// La phrase d'une ligne.
fn hint(text: impl Into<SharedString>) -> Div {
    div()
        .max_w(px(560.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_tertiary)
        .child(text.into())
}

/// Une ligne ; son contrôle passe dessous quand la place manque.
pub(super) fn line(label: impl Into<SharedString>, said: impl Into<SharedString>, control: impl IntoElement) -> Div {
    let said: SharedString = said.into();
    let head = div()
        .child(
            div()
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(theme::palette().text_primary)
                .child(label.into()),
        )
        .children((!said.is_empty()).then(|| hint(said)));
    div()
        .py(px(14.0))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(16.0))
        .gap_y(px(10.0))
        .child(div().flex_1().min_w(px(230.0)).child(head))
        .child(div().flex_none().max_w_full().child(control))
}

/// Des lignes à la suite, un filet entre deux.
pub(super) fn lines(rows: impl IntoIterator<Item = AnyElement>) -> Div {
    let edge = theme::palette().border_subtle;
    div().children(rows.into_iter().enumerate().map(|(index, row)| {
        div()
            .when(index > 0, |row| row.border_t_1().border_color(edge))
            .child(row)
    }))
}
