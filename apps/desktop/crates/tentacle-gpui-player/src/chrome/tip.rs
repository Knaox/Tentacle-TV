//! L'INFOBULLE du lecteur : celle du kit, en graphite. GPUI la dessine hors de l'arbre, donc hors de
//! la portée de la scène (`theme::Scope::Video`) : sans celle-ci, elle prendrait le violet de la page.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, hex, hex_alpha};

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(10.0))
            .bg(hex_alpha(0x29292B, 0.96))
            .shadow(theme::box_shadow(&[theme::ShadowLayer {
                x: 0.0,
                y: 6.0,
                blur: 18.0,
                spread: 0.0,
                color: hex_alpha(0x000000, 0.4),
                inset: false,
            }]))
            .font_family(theme::FONT_TEXT)
            .text_size(px(12.5))
            .line_height(px(16.0))
            .font_weight(WEIGHT_MEDIUM)
            .text_color(hex(0xFFFFFF))
            .child(self.0.clone())
    }
}

/// Ce que `.tooltip(…)` attend.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}
