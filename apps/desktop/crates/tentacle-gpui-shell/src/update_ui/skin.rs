//! La PEAU des mises à jour : celle de la surcouche de l'app CEF de référence (encres fixes, sombres
//! dans les deux thèmes — elle s'affiche par-dessus n'importe quoi) : le panneau d'encre opaque au
//! filet d'un pixel, le rond de l'icône (teinte franche, ou ambre quand l'avis prévient), la jauge
//! au dégradé de marque, les pilules (l'ivoire pour l'action, transparente pour « Plus tard »).
//! Repris du bureau Rust d'avant (`screens-ensemble/app_update/skin.rs`).
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, FontWeight, Hsla, Rgba, SharedString, Window, div, linear_color_stop,
    linear_gradient, point, prelude::*, px, relative,
};
use tentacle_gpui_kit::components::spinner;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};

pub const INK: Rgba = hex(0x131315);
pub const FG: Rgba = hex(0xF4F2EE);
pub const FG_2: Rgba = hex_alpha(0xF4F2EE, 0.74);
pub const FG_3: Rgba = hex_alpha(0xF4F2EE, 0.55);

/// Le panneau : encre opaque, filet d'un pixel, ombre portée.
pub fn panel() -> Div {
    div()
        .bg(INK)
        .text_color(FG)
        .font_family(theme::FONT_TEXT)
        .text_size(px(13.0))
        .line_height(px(18.85))
        .shadow(vec![
            BoxShadow {
                color: Hsla::from(hex_alpha(0, 0.85)),
                offset: point(px(0.0), px(20.0)),
                blur_radius: px(25.0),
                spread_radius: px(-14.0),
                inset: false,
            },
            BoxShadow {
                color: Hsla::from(hex_alpha(0xFFFFFF, 0.07)),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(1.0),
                inset: false,
            },
        ])
}

/// Le titre (Bricolage 15 / 650).
pub fn title(text: String) -> Div {
    div()
        .mb(px(2.0))
        .font_family(theme::FONT_DISPLAY)
        .text_size(px(15.0))
        .line_height(px(19.5))
        .font_weight(FontWeight(650.0))
        .text_color(FG)
        .child(text)
}

pub fn body(text: String) -> Div {
    div().text_color(FG_2).child(text)
}

/// Le rond de l'icône : 36 dans un avis, 44 dans l'écran plein ; ambre quand l'avis prévient.
pub fn badge(warn: bool, large: bool) -> Div {
    let (glyph, bg, ink) = if warn {
        (Icon::ShieldWarning, hex_alpha(0xFBBF24, 0.16), hex(0xFBBF24))
    } else {
        (Icon::DownloadSimple, hex_alpha(0xE58CF0, 0.16), hex(0xE58CF0))
    };
    round(glyph, bg, ink, large)
}

/// Le rond de ce qui est FAIT (« Mise à jour installée ») : la coche, en vert.
pub fn done_badge() -> Div {
    round(Icon::Check, hex_alpha(0x34D399, 0.16), hex(0x34D399), false)
}

fn round(glyph: Icon, bg: Rgba, ink: Rgba, large: bool) -> Div {
    let (side, size) = if large { (44.0, 22.0) } else { (36.0, 18.0) };
    div()
        .size(px(side))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(bg)
        .child(icon(glyph, px(size), ink))
}

/// La jauge : le dégradé de marque (`#8b5cf6 → #ec4899`) et le pourcentage à droite.
pub fn gauge(percent: u32) -> Div {
    let percent = percent.min(100);
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .h(px(6.0))
                .flex_1()
                .overflow_hidden()
                .rounded(theme::RADIUS_PILL)
                .bg(hex_alpha(0xFFFFFF, 0.18))
                .child(
                    div()
                        .h_full()
                        .w(relative(percent as f32 / 100.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(linear_gradient(
                            90.0,
                            linear_color_stop(hex(0x8B5CF6), 0.0),
                            linear_color_stop(hex(0xEC4899), 1.0),
                        )),
                ),
        )
        .child(
            div()
                .min_w(px(34.0))
                .text_right()
                .text_size(px(12.0))
                .text_color(FG_2)
                .child(format!("{percent} %")),
        )
}

/// Une pilule : l'ivoire pour l'action, transparente pour « Plus tard ». L'action RETENUE
/// (`disabled` : l'installation est en cours) porte l'anneau d'attente devant son libellé.
pub fn pill(
    id: &'static str,
    label: String,
    primary: bool,
    large: bool,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let waiting = primary && disabled;
    let (h, pad, size) = if large { (40.0, 18.0, 14.0) } else { (36.0, 16.0, 13.0) };
    let hover = if primary {
        hex(0xFFFFFF)
    } else {
        hex_alpha(0xFFFFFF, 0.09)
    };
    div()
        .id(SharedString::from(id))
        .h(px(h))
        .px(px(pad))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .text_size(px(size))
        .font_weight(FontWeight::SEMIBOLD)
        .map(|pill| {
            if primary {
                pill.bg(FG).text_color(INK)
            } else {
                pill.text_color(FG_2)
            }
        })
        .when(disabled, |pill| pill.opacity(if waiting { 0.72 } else { 0.45 }))
        .when(!disabled, |pill| {
            pill.cursor_pointer()
                .hover(move |style| style.bg(hover).text_color(if primary { INK } else { FG }))
        })
        .when(waiting, |pill| {
            pill.gap(px(8.0))
                .child(spinner(SharedString::from(format!("{id}-wait")), px(14.0), INK))
        })
        .child(label)
        .on_click(move |event, window, cx| {
            if !disabled {
                on_click(event, window, cx);
            }
        })
        .into_any_element()
}

/// La marque d'une BOUTIQUE (« Installer la version App Store ») : une pilule basse et neutre, le
/// glyphe de l'App Store devant son libellé — sous l'action principale, jamais à son niveau.
pub fn store_chip(
    id: &'static str,
    label: String,
    tooltip: String,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    use tentacle_gpui_kit::components::Titled as _;
    div()
        .id(SharedString::from(id))
        .title(tooltip)
        .h(px(30.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0xFFFFFF, 0.06))
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(FG_2)
        .cursor_pointer()
        .hover(|style| style.bg(hex_alpha(0xFFFFFF, 0.11)).text_color(FG))
        .child(icon(Icon::AppStoreLogoBold, px(14.0), FG_2))
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// Un lien discret (« Ne plus m'informer », « Nouveautés »).
pub fn link(
    id: &'static str,
    label: String,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(SharedString::from(id))
        .py(px(2.0))
        .text_size(px(12.0))
        .text_color(FG_3)
        .underline()
        .cursor_pointer()
        .hover(|style| style.text_color(FG))
        .child(label)
        .on_click(on_click)
        .into_any_element()
}
