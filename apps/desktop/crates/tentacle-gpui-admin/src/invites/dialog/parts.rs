//! Les briques de la fenêtre « Nouvelle invitation » : la pastille d'un choix, l'étiquette, l'en-tête.
use super::*;

/// Un choix en pastille (`ChoiceChip`) : choisi, `--accent-soft` cerclé d'accent.
pub(super) fn chip(id: String, label: String, checked: bool) -> gpui::Stateful<Div> {
    let p = theme::palette();
    div()
        .id(gpui::ElementId::Name(id.into()))
        .h(px(36.0))
        .min_w(px(44.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .when(checked, |chip| {
            chip.bg(p.accent_soft)
                .text_color(p.text_primary)
                .border_1()
                .border_color(p.accent)
        })
        .when(!checked, |chip| {
            chip.bg(p.fill_subtle)
                .text_color(p.text_secondary)
                .hover(|style| style.bg(theme::palette().fill_soft))
        })
        .child(label)
}

pub(super) fn label(text: String) -> Div {
    div()
        .mb(px(6.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

/// L'en-tête de la fenêtre (`ModalHeader`) : titre, phrase.
pub(super) fn header(title: String, subtitle: String) -> Div {
    // `ModalHeader` : `flex items-start justify-between gap-4 px-6 pb-4 pt-5`, le rond de fermeture
    // (`icon-btn -mr-2 -mt-1 h-9 w-9`), puis le filet du corps.
    let p = theme::palette();
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.0))
        .px(px(24.0))
        .pb(px(16.0))
        .pt(px(20.0))
        .border_b_1()
        .border_color(p.border_subtle)
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .font_family(theme::FONT_DISPLAY)
                        .text_scale(theme::title_at(theme::TitleSize::D3, px(1440.0)))
                        .text_color(p.text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .mt(px(4.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_tertiary)
                        .child(subtitle),
                ),
        )
        .child(
            div()
                .id("invite-dialog-close")
                .mr(px(-8.0))
                .mt(px(-4.0))
                .size(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .cursor_pointer()
                .hover(|style| style.bg(theme::palette().fill_subtle))
                .child(tentacle_gpui_kit::icon(Icon::X, px(20.0), p.text_secondary))
                .on_click(|_, _, cx: &mut App| modal::close(cx)),
        )
}
