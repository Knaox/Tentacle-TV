//! L'INFOBULLE (`.ui-tip`) : `element.tooltip(tip(t!("…")))` sur un élément à identifiant.
use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::theme::{self, WEIGHT_MEDIUM};

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        // `.ui-tip` : 6 × 9, rayon md, `--surface-4`, `--elev-2`, 12 / 500, interligne 1,3.
        div()
            .px(px(9.0))
            .py(px(6.0))
            .rounded(theme::RADIUS_MD)
            .bg(p.surface_4)
            .shadow(theme::elev_2())
            .text_color(p.text_primary)
            .text_size(px(12.0))
            .line_height(px(15.6))
            .font_weight(WEIGHT_MEDIUM)
            .font_family(theme::FONT_TEXT)
            .child(self.0.clone())
    }
}

/// Ce que `.tooltip(…)` de GPUI attend : la bulle de ce texte.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}
