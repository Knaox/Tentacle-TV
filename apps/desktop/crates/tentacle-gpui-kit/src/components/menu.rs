//! Le MENU (`.ui-menu`, `.ui-menu-item`, `.ui-menu-label`, `.ui-menu-separator`). Son ancrage sous un
//! déclencheur : `menu_anchor.rs`.
//!
//! ```ignore
//! dropdown("tri", self.sort_open, trigger, menu().child(MenuItem::new("nom", t!("…")).checked(true).on_click(…)),
//!     cx.listener(|this, _, _, cx| { this.sort_open = false; cx.notify(); }))
//! ```
use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::scroll_rows;
use crate::glass::{self, GlassSpec, GlassSurface};
use crate::paint::frost::Grade;
use crate::theme::{self, WEIGHT_SEMIBOLD};
use crate::{Icon, icon};

/// Un menu (`.pop` de la « Mue », en petit) : 220 au moins, marge de 8, coins de 18.
/// Il ne sort jamais de la fenêtre : trop long, ses lignes défilent (`scroll_rows`).
/// Une surface de VERRE (`glass`) : verre natif allumé, le vrai verre ; sinon la liste d'avant.
pub fn menu() -> GlassSurface {
    let p = theme::palette();
    glass::surface("ui-menu", GlassSpec::surface().radius(18.0))
        .min_w(px(220.0))
        .p(px(scroll_rows::PAD))
        .flex()
        .flex_col()
        .plate(px(18.0), Grade::Deep)
        .shadow(theme::shadow_dropdown())
        .text_color(p.text_primary)
        .bounded()
}

/// `.ui-menu-label` : un intertitre du menu.
pub fn menu_label(label: impl Into<SharedString>) -> Div {
    div()
        .pt(px(10.0))
        .px(px(10.0))
        .pb(px(4.0))
        .text_color(if glass::enabled() {
            glass::ink::section_label()
        } else {
            theme::palette().text_tertiary
        })
        .text_size(px(12.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .child(label.into())
}

/// `.ui-menu-separator`.
pub fn menu_separator() -> Div {
    div().h(px(1.0)).my(px(6.0)).mx(px(4.0)).bg(if glass::enabled() {
        glass::ink::separator()
    } else {
        theme::palette().border_subtle
    })
}

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// `.opt` : une ligne (38 au moins, coins de 10, 15 / 550) ; `checked` : `aria-checked` (encre
/// primaire et coche), `danger` : `.ui-menu-item-danger`.
#[derive(IntoElement)]
pub struct MenuItem {
    id: ElementId,
    label: SharedString,
    icon: Option<Icon>,
    /// L'encre du glyphe, si elle n'est pas celle du libellé (le menu d'une carte : l'accent).
    icon_ink: Option<gpui::Rgba>,
    /// L'encre principale au repos (un état allumé : `text-content-primary`).
    strong: bool,
    checked: Option<bool>,
    /// Au bout de la ligne : un détail discret (« 340 Mo »), ou un chevron (elle ouvre une suite).
    detail: Option<SharedString>,
    opens: bool,
    danger: bool,
    disabled: bool,
    on_click: Option<Click>,
    /// Le focus donné par le menu qui la parcourt aux flèches (`focus::menu_keys`) ; sinon le sien.
    focus: Option<gpui::FocusHandle>,
}

impl MenuItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            icon_ink: None,
            strong: false,
            checked: None,
            detail: None,
            opens: false,
            danger: false,
            disabled: false,
            on_click: None,
            focus: None,
        }
    }

    /// Le focus de la ligne, tenu par son menu (pour ↑ ↓ : `focus::menu_keys`).
    pub fn focus(mut self, focus: gpui::FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Le glyphe dans sa propre encre.
    pub fn icon_ink(mut self, ink: gpui::Rgba) -> Self {
        self.icon_ink = Some(ink);
        self
    }

    /// Le libellé à l'encre principale, même au repos.
    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    /// Une ligne à cocher : la coche paraît à droite quand elle l'est.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Un détail discret au bout de la ligne.
    pub fn detail(mut self, detail: Option<impl Into<SharedString>>) -> Self {
        self.detail = detail.map(Into::into);
        self
    }

    /// La ligne ouvre une suite dans le même menu : un chevron au bout.
    pub fn opens(mut self) -> Self {
        self.opens = true;
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for MenuItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        // Verre allumé (`lgMenu.css`) : encre principale, pastille NEUTRE au survol, rouge plein
        // pour une destruction, rayon concentrique au panneau.
        let on_glass = glass::enabled();
        let ink = match (self.danger, self.checked) {
            (true, _) => p.status_error_fg,
            (_, Some(true)) => p.text_primary,
            _ if on_glass || self.strong => p.text_primary,
            _ => p.text_secondary,
        };
        let (hover_bg, hover_ink) = match (self.danger, on_glass) {
            (true, true) => (glass::ink::danger_highlight(), gpui::white().into()),
            (true, false) => (p.danger_surface, p.status_error_fg),
            (false, true) => (glass::ink::row_highlight(), p.text_primary),
            (false, false) => (p.fill_subtle, p.text_primary),
        };
        let radius = if on_glass {
            px(glass::ink::MENU_ROW_RADIUS)
        } else {
            theme::RADIUS_MD
        };
        let mark = crate::bench::probe(self.id.to_string());
        let focus = (!self.disabled).then(|| {
            self.focus
                .clone()
                .unwrap_or_else(|| crate::focus::handle(self.id.clone(), window, cx))
        });
        // « Le choix du clavier se voit comme le survol » (`.ui-menu-item:focus-visible`).
        let aimed = (focus.as_ref())
            .filter(|focus| focus.is_focused(window))
            .map(|focus| scroll_rows::follow(focus));
        let keyed = focus
            .as_ref()
            .is_some_and(|focus| crate::focus::shows_ring(focus, window));
        let row = div()
            .id(self.id)
            .relative()
            .children(mark)
            .children(aimed)
            .w_full()
            .flex_none()
            .min_h(px(38.0))
            .px(px(10.0))
            .py(px(6.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .rounded(radius)
            .text_size(px(15.0))
            .line_height(px(20.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .text_color(ink)
            .children(
                self.icon
                    .map(|glyph| icon(glyph, px(18.0), self.icon_ink.unwrap_or(ink))),
            )
            .child(div().flex_1().min_w_0().child(self.label))
            .children(self.detail.map(|detail| {
                div()
                    .flex_none()
                    .text_size(px(13.0))
                    .font_weight(theme::WEIGHT_NORMAL)
                    .text_color(p.text_tertiary)
                    .child(detail)
            }))
            .children(
                self.opens
                    .then(|| icon(Icon::CaretRight, px(15.0), p.text_tertiary).flex_none()),
            )
            .children((self.checked == Some(true)).then(|| icon(Icon::CheckBold, px(15.0), p.accent)));
        if self.disabled {
            return row.opacity(0.45);
        }
        let row = row
            .cursor_pointer()
            .when_some(focus, |row, focus| row.track_focus(&focus))
            .when(keyed, |row| row.bg(hover_bg).text_color(hover_ink))
            .hover(move |style| style.bg(hover_bg).text_color(hover_ink));
        match self.on_click {
            Some(handler) => row.on_click(handler),
            None => row,
        }
    }
}
