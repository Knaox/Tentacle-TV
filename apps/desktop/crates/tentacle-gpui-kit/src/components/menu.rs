//! Le MENU (`.ui-menu`, `.ui-menu-item`, `.ui-menu-label`, `.ui-menu-separator`) et son ancrage
//! sous un déclencheur (`Dropdown.tsx`).
//!
//! ```ignore
//! dropdown("tri", self.sort_open, trigger, menu().child(MenuItem::new("nom", t!("…")).checked(true).on_click(…)),
//!     cx.listener(|this, _, _, cx| { this.sort_open = false; cx.notify(); }))
//! ```
use gpui::{
    Anchor, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, MouseDownEvent, ParentElement, Pixels,
    Point, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, anchored, deferred, div,
    prelude::FluentBuilder, px,
};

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
        .p(px(8.0))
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
            .map(|focus| super::scroll_rows::follow(focus));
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

/// Un menu ANCRÉ sous son déclencheur, à 8 points, calé à GAUCHE (`FloatingLayer side="bottom"`) :
/// monté seulement quand il est ouvert, par-dessus tout (`deferred`), gardé dans la fenêtre ; un
/// appui AILLEURS le referme (`on_close`).
pub fn dropdown(
    id: impl Into<ElementId>,
    open: bool,
    trigger: impl IntoElement,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Div {
    anchored_below(id.into(), open, trigger, content, on_close, false)
}

/// Comme `dropdown`, calé à DROITE de son déclencheur (`align="right"` : le tri).
pub fn dropdown_right(
    id: impl Into<ElementId>,
    open: bool,
    trigger: impl IntoElement,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Div {
    anchored_below(id.into(), open, trigger, content, on_close, true)
}

/// Le menu se pose sous le déclencheur : une rangée de hauteur nulle le suit dans le flux, et le
/// menu s'ancre à son coin (gauche ou droit). `anchored()` seul se posait au coin du CONTENEUR — par-
/// dessus le déclencheur (vu au banc par `parcourir`, 16/11).
fn anchored_below(
    id: ElementId,
    open: bool,
    trigger: impl IntoElement,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    right: bool,
) -> Div {
    let holder = div().relative().flex().flex_col().child(trigger);
    if !open {
        return holder;
    }
    let list = div()
        .id(id.clone())
        .occlude()
        .mt(px(8.0))
        .on_mouse_down_out(on_close)
        .child(super::surface_scope::surface_scope(content));
    let list = super::opening::Opening::new(id, list, right, false);
    let anchor = deferred(
        anchored()
            .anchor(if right { Anchor::TopRight } else { Anchor::TopLeft })
            .snap_to_window_with_margin(px(8.0))
            .child(list),
    )
    .with_priority(1);
    let corner = div()
        .absolute()
        .top_0()
        .map(|corner| if right { corner.right_0() } else { corner.left_0() });
    holder.child(div().relative().w_full().h(px(0.0)).child(corner.child(anchor)))
}

/// Un panneau FLOTTANT posé à une place de la fenêtre : son coin `corner` vient en `position`
/// (coordonnées de la fenêtre), par-dessus tout, gardé dans la fenêtre ; un appui AILLEURS le
/// referme (`on_close`). Pour ce qui s'ancre à un bouton dont on connaît la place (la barre du
/// haut) — sous un déclencheur de la page, `dropdown` suffit.
pub fn floating(
    id: impl Into<ElementId>,
    corner: Anchor,
    position: Point<Pixels>,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id: ElementId = id.into();
    let panel = div()
        .id(id.clone())
        .occlude()
        .on_mouse_down_out(on_close)
        .child(super::surface_scope::surface_scope(content));
    let right = matches!(corner, Anchor::TopRight | Anchor::BottomRight);
    let bottom = matches!(corner, Anchor::BottomLeft | Anchor::BottomRight);
    let panel = super::opening::Opening::new(id, panel, right, bottom);
    deferred(
        anchored()
            .position(position)
            .anchor(corner)
            .snap_to_window_with_margin(px(8.0))
            .child(panel),
    )
    .with_priority(1)
}
