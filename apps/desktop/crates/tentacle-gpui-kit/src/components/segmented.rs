//! Le SEGMENTÉ (`.seg` de la « Mue ») : une pilule voilée de 3 de marge ; chaque segment 34 de haut,
//! 15 de côté, 13,5 demi-gras, encre secondaire ; le CHOISI s'inverse : l'encre pour fond, la page
//! pour texte.
//!
//! ```ignore
//! Segmented::new("users-filter")
//!     .option("all", t!("admin:all"))
//!     .option("admins", t!("admin:admins"))
//!     .selected("all")
//!     .on_select(|key, window, cx| …)
//! ```
//! Clavier : chaque segment est un bouton (Tab, Entrée, Espace ; l'anneau au focus clavier). Écart :
//! l'appui ne rétrécit pas (GPUI n'a pas de transformation).
use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::theme;

type OnSelect = Rc<dyn Fn(&str, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    options: Vec<(SharedString, SharedString, Option<crate::Icon>)>,
    selected: Option<SharedString>,
    full_width: bool,
    on_select: Option<OnSelect>,
}

impl Segmented {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            selected: None,
            full_width: false,
            on_select: None,
        }
    }

    /// Un segment : sa clé (rendue à `on_select`) et son libellé.
    pub fn option(mut self, key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.options.push((key.into(), label.into(), None));
        self
    }

    /// Un segment à ICÔNE (16, devant le libellé, à l'encre du segment) — les onglets d'une vue
    /// d'extension (`tab.icon` : « ⚙ Réglages », « 👥 Utilisateurs »).
    pub fn option_icon(
        mut self,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        glyph: crate::Icon,
    ) -> Self {
        self.options.push((key.into(), label.into(), Some(glyph)));
        self
    }

    pub fn selected(mut self, key: impl Into<SharedString>) -> Self {
        self.selected = Some(key.into());
        self
    }

    /// Les segments se partagent toute la largeur (`flex-1`).
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }
}

impl RenderOnce for Segmented {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let full_width = self.full_width;
        let mut segments = Vec::new();
        for (index, (key, label, glyph)) in self.options.into_iter().enumerate() {
            let chosen = self.selected.as_ref() == Some(&key);
            let id = ElementId::NamedInteger(format!("{}-segment", self.id).into(), index as u64);
            let focus = crate::focus::handle(id.clone(), window, cx);
            let ring = crate::focus::shows_ring(&focus, window);
            let segment = div()
                .id(id)
                .relative()
                .track_focus(&focus)
                .when(ring, |segment| {
                    segment.child(crate::focus::ring(theme::RADIUS_PILL, 2.0))
                })
                .min_h(px(34.0))
                .px(px(15.0))
                .flex()
                .items_center()
                .justify_center()
                .when(full_width, |segment| segment.flex_1())
                .rounded(theme::RADIUS_PILL)
                .text_size(px(13.5))
                .line_height(px(17.0))
                .whitespace_nowrap()
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .gap(px(6.0))
                .children(glyph.map(|glyph| {
                    let ink = if chosen { p.cta_primary_fg } else { p.text_secondary };
                    crate::icon(glyph, px(16.0), ink)
                }))
                .child(label);
            if chosen {
                segments.push(segment.bg(p.cta_primary_bg).text_color(p.cta_primary_fg));
                continue;
            }
            let segment = segment
                .text_color(p.text_secondary)
                .cursor_pointer()
                .hover(move |style| style.bg(p.fill_subtle).text_color(p.text_primary));
            segments.push(match self.on_select.clone() {
                Some(select) => segment.on_click(move |_, window, cx| select(&key, window, cx)),
                None => segment,
            });
        }
        div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .when(full_width, |row| row.w_full())
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_subtle)
            .p(px(3.0))
            .gap(px(2.0))
            .children(segments)
    }
}
