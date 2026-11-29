//! L'INFOBULLE d'un contrôle de carte — le `title` du web (la bulle du système) : le libellé seul,
//! après le délai du système. En attendant l'infobulle du kit (`besoins/socle.md`), une vue
//! minimale aux jetons : à remplacer d'un geste (`tip::text`).
use gpui::{AnyView, App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use crate::theme;

struct TextTip {
    label: SharedString,
}

impl Render for TextTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(theme::RADIUS_SM)
            .bg(p.surface_3)
            .border_1()
            .border_color(p.border_subtle)
            .shadow(theme::elev_2())
            .text_size(px(12.0))
            .line_height(px(16.0))
            .text_color(p.text_primary)
            .child(self.label.clone())
    }
}

/// La fabrique d'infobulle à passer à `.tooltip(…)`.
pub fn text(label: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let label: SharedString = label.into();
    move |_, cx| {
        let label = label.clone();
        cx.new(|_| TextTip { label }).into()
    }
}
