//! L'INFOBULLE : `element.tooltip(tip(t!("…")))` sur un élément à identifiant — et, plus court, la
//! bulle d'un `title=` de la référence : `element.title(t!("…"))` (`Titled`), `Button::title`,
//! `IconButton::title`, `clipped(id, texte)` pour un texte COUPÉ qui se lit entier au survol (H-6).
use gpui::{
    AnyView, App, AppContext, Context, ElementId, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::theme::{self, WEIGHT_MEDIUM};

/// La bulle ne dépasse pas cette largeur : un texte long passe à la ligne (CEF : 300).
const MAX_WIDTH: f32 = 300.0;
/// Au-delà de ces signes (12 px, ~6,5 px le signe), le texte dépasserait `MAX_WIDTH` : la bulle prend
/// cette largeur et le texte y passe à la ligne. GPUI mesure une bulle sans largeur imposée (le texte
/// ne s'y coupe jamais) : il faut la lui donner.
const WRAP_AFTER: usize = 44;

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        // `.ui-tip` : 6 × 9, rayon md, `--surface-4`, `--elev-2`, 12 / 500, interligne 1,3.
        let long = self.0.chars().count() > WRAP_AFTER;
        if self.0.is_empty() {
            return div();
        }
        div()
            .when(long, |tip| tip.w(px(MAX_WIDTH)))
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

/// La bulle d'un `title=` de la référence, sur tout élément à identifiant (`div().id(…)`).
pub trait Titled: StatefulInteractiveElement + Sized {
    /// Un texte vide ne pose aucune bulle (`title=""` de la référence).
    fn title(self, text: impl Into<SharedString>) -> Self {
        let text: SharedString = text.into();
        if text.is_empty() { self } else { self.tooltip(tip(text)) }
    }
}

impl<E: StatefulInteractiveElement> Titled for E {}

/// Un texte d'UNE ligne, coupé par des points de suspension s'il déborde, qui se lit entier au
/// survol (`truncate` + `title={texte}` de la référence). Le parent lui donne sa largeur.
pub fn clipped(id: impl Into<ElementId>, text: impl Into<SharedString>) -> gpui::Stateful<gpui::Div> {
    let text: SharedString = text.into();
    div().id(id).min_w_0().truncate().child(text.clone()).title(text)
}
