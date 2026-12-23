//! Le CADRE de la feuille (`ModalHeader.tsx`, `DownloadDialogParts.tsx`) : l'en-tête, le refus
//! d'espace, le pied (taille, espace libre, « Annuler », l'envoi).
use gpui::{App, ClickEvent, Div, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, IconButton, TitleSize, tip, title as big_title,
};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, i18n, icon};

/// `ModalHeader` : le titre (`text-heading-3`, police d'affichage), le sujet dessous, la croix.
pub fn header(
    title: String,
    subject: SharedString,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.0))
        .px(px(24.0))
        .pt(px(20.0))
        .pb(px(16.0))
        .border_b_1()
        .border_color(p.border_subtle)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(p.text_primary)
                .child(big_title(title, TitleSize::D3).max_width(px(400.0)))
                .child(
                    div()
                        .mt(px(4.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_tertiary)
                        .child(subject),
                ),
        )
        .child(
            div()
                .mt(px(-4.0))
                .mr(px(-8.0))
                .child(IconButton::new("offline.keep.close", Icon::X).on_click(on_close)),
        )
}

/// `SpaceRefusal` : le refus d'espace du moteur, à sa place.
pub fn refusal(text: String) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .items_start()
        .gap(px(10.0))
        .rounded(theme::RADIUS_XL)
        .bg(p.danger_surface)
        .px(px(14.0))
        .py(px(12.0))
        .text_size(px(13.0))
        .line_height(px(21.125))
        .text_color(p.status_error_fg)
        .child(icon(Icon::WarningCircle, px(18.0), p.status_error_fg))
        .child(div().flex_1().child(text))
}

/// Ce que le pied affiche.
pub struct Footer {
    pub size: String,
    pub caption: String,
    pub free: String,
    pub tight: bool,
    pub start: String,
    pub disabled: bool,
}

/// `DialogFooter` : la taille (« 14 Mio · exacte »), l'espace libre, « Annuler », l'envoi.
pub fn footer(
    footer: Footer,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_start: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let p = theme::palette();
    // `title` de CEF (`DialogFooter`, H-6) : la taille et l'espace libre entiers, s'ils sont coupés.
    let whole = format!("{} · {} — {}", footer.size, footer.caption, footer.free);
    let free_color = if footer.tight {
        p.status_error_fg
    } else {
        p.text_tertiary
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(16.0))
        .gap_y(px(12.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .px(px(24.0))
        .pt(px(16.0))
        .pb(px(20.0))
        .child(
            div()
                .id("offline.keep.footer.size")
                .tooltip(tip(whole))
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(2.0))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(4.0))
                        .text_size(px(15.0))
                        .line_height(px(18.75))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .child(footer.size)
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(theme::WEIGHT_MEDIUM)
                                .text_color(p.text_tertiary)
                                .child(format!("· {}", footer.caption)),
                        ),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(free_color)
                        .child(footer.free),
                ),
        )
        .child(
            div()
                .ml_auto()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new("offline.keep.cancel", i18n::tr("common:cancel"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Medium)
                        .on_click(on_cancel),
                )
                .child(
                    Button::new("offline.keep.start", footer.start)
                        .variant(ButtonVariant::Solid)
                        .size(ButtonSize::Medium)
                        .icon(Icon::DownloadSimple)
                        .disabled(footer.disabled)
                        .on_click(on_start),
                ),
        )
}
