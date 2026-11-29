//! Le BOUTON — `apps/web/src/theme/buttons.css` (`.btn`, `.icon-btn`), à la lettre : pilule,
//! trois tailles, sept habits, survol, appui, désactivé.
use gpui::{
    App, ClickEvent, CursorStyle, Div, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

pub(super) use super::button_colors::composed;
use super::button_colors::{dressed, faded};
use super::tooltip::Titled;
use crate::theme::{self, FONT_TEXT, WEIGHT_SEMIBOLD};
use crate::{Icon, icon};

/// L'habit (`.btn-play`, `.btn-solid`, `.btn-soft`, `.btn-on-media`, `.btn-ghost`, `.btn-danger`, `.btn-accent`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// L'action de lecture : le dégradé de marque.
    Play,
    /// L'action principale d'un écran.
    Solid,
    #[default]
    Soft,
    /// Sur une image (bannière, affiche).
    OnMedia,
    Ghost,
    Danger,
    Accent,
}

/// `.btn-sm` (32), `.btn` (40), `.btn-lg` (52).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

pub(super) struct Metrics {
    pub(super) height: f32,
    padding: f32,
    gap: f32,
    font: f32,
    pub(super) icon: f32,
}

impl ButtonSize {
    pub(super) fn metrics(self) -> Metrics {
        // (hauteur, côté, écart, corps, icône)
        let (height, padding, gap, font, icon) = match self {
            Self::Small => (32.0, 13.0, 6.0, 13.0, 16.0),
            Self::Medium => (40.0, 18.0, 8.0, 14.0, 18.0),
            Self::Large => (52.0, 26.0, 10.0, 16.0, 22.0),
        };
        Metrics {
            height,
            padding,
            gap,
            font,
            icon,
        }
    }
}

pub(super) type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Un bouton à libellé : `Button::new("id", t!("common:save")).variant(ButtonVariant::Solid).on_click(…)`.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<Icon>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    full_width: bool,
    /// `h-11 px-7 font-bold` : le grand appel d'un état vide (`StatsStates`).
    cta: bool,
    behind: Option<Rgba>,
    /// La bulle du `title=` de la référence (H-6).
    title: Option<SharedString>,
    on_click: Option<Click>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            full_width: false,
            cta: false,
            behind: None,
            title: None,
            on_click: None,
        }
    }

    /// `w-full` : le bouton prend la largeur de son parent.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Ce qu'il y a DERRIÈRE le bouton (la surface qui le porte) : sert à composer l'encre d'un
    /// bouton désactivé comme le CSS. Par défaut : la page (`--surface-0`).
    pub fn over(mut self, behind: Rgba) -> Self {
        self.behind = Some(behind);
        self
    }

    /// Le grand appel d'un état vide (`h-11 px-7 font-bold`) : 44 de haut, 28 de côté, gras.
    pub fn cta(mut self) -> Self {
        self.cta = true;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// La bulle au survol (`title=` de la référence).
    pub fn title(mut self, text: impl Into<SharedString>) -> Self {
        self.title = Some(text.into());
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

pub(super) fn shell(
    id: ElementId,
    variant: ButtonVariant,
    height: f32,
    disabled: bool,
    behind: Rgba,
    on_click: Option<Click>,
) -> Stateful<Div> {
    let (rest, hover, ink) = dressed(variant, disabled, behind);
    // Banc : un bouton se retrouve par son identifiant.
    let mark = crate::bench::probe(id.to_string());
    let mut base = div()
        .id(id)
        .relative()
        .children(mark)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(height))
        .rounded(theme::RADIUS_PILL)
        .font_family(FONT_TEXT)
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(ink)
        .whitespace_nowrap();
    base = match (variant, rest) {
        (ButtonVariant::Play, _) if disabled => base.bg(faded(theme::palette().brand_dark)),
        (ButtonVariant::Play, _) => base.bg(theme::cta_brand_gradient()),
        (_, Some(color)) => base.bg(color),
        _ => base,
    };
    if variant == ButtonVariant::OnMedia {
        base = base.border_1().border_color(Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.16,
        });
    }
    if disabled {
        return base.cursor(CursorStyle::OperationNotAllowed);
    }
    let hover_ink = if variant == ButtonVariant::Ghost {
        theme::palette().text_primary
    } else {
        ink
    };
    let mut base = base.cursor_pointer().hover(move |style| {
        let style = style.text_color(hover_ink);
        match hover {
            Some(color) => style.bg(color),
            None => style,
        }
    });
    // L'appui : GPUI n'a pas d'échelle d'élément — la hauteur suit `--press-scale` (le libellé reste net).
    let pressed = height * theme::PRESS_SCALE;
    base = base.active(move |style| style.h(px(pressed)).my(px((height - pressed) / 2.0)).opacity(0.94));
    match on_click {
        Some(handler) => base.on_click(handler),
        None => base,
    }
}

/// Le clavier d'un bouton actif : Tab l'atteint, Entrée et Espace le cliquent ; l'anneau dit le
/// focus venu du clavier. Un bouton désactivé n'est pas atteignable (comme `<button disabled>`).
pub(super) fn keyboard(
    button: Stateful<Div>,
    key: ElementId,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    if disabled {
        return button;
    }
    let focus = crate::focus::handle(key, window, cx);
    let ring = crate::focus::shows_ring(&focus, window);
    button
        .track_focus(&focus)
        .when(ring, |button| button.child(crate::focus::ring(theme::RADIUS_PILL, 2.0)))
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut m = self.size.metrics();
        if self.cta {
            m.height = 44.0;
            m.padding = 28.0;
        }
        let behind = self.behind.unwrap_or(theme::palette().surface_0);
        // Verre allumé, dans une page : l'habit `lg-glass-btn` (`button_glass`) ; désactivé, l'habit d'avant.
        let glass = (!self.disabled)
            .then(|| super::button_glass::colors(self.variant))
            .flatten();
        let ink = glass.map_or_else(|| dressed(self.variant, self.disabled, behind).2, |glass| glass.2);
        let key = self.id.clone();
        let mut button = shell(self.id, self.variant, m.height, self.disabled, behind, self.on_click);
        if let Some((Some(rest), Some(hover), ink)) = glass {
            button = super::button_glass::dress(self.variant, button)
                .bg(rest)
                .text_color(ink)
                .hover(move |style| style.bg(hover).text_color(ink));
        }
        let button = keyboard(button, key, self.disabled, window, cx)
            .gap(px(m.gap))
            .px(px(m.padding))
            .text_size(px(m.font))
            .line_height(px(m.font))
            .when(self.cta, |button| button.font_weight(theme::WEIGHT_BOLD))
            .children(self.icon.map(|glyph| icon(glyph, px(m.icon), ink)))
            .child(self.label)
            .when_some(self.title, |button, text| button.title(text));
        if self.full_width { button.w_full() } else { button }
    }
}
