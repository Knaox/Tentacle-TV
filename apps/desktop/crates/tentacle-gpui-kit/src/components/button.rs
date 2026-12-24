//! Le BOUTON de la « Mue » (`.btn`, `app.css`) : pilule, trois tailles, survol, appui, focus, désactivé.
//! Le geste principal porte le dégradé de la maison (`paint::action_fill`).
use gpui::{
    App, ClickEvent, CursorStyle, Div, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

pub(super) use super::button_colors::composed;
use super::button_colors::{dressed, faded};
use super::tooltip::Titled;
use crate::paint::action_fill::action_fill;
use crate::paint::frost::{self, Grade};
use crate::theme::{self, FONT_TEXT, WEIGHT_650};
use crate::{Icon, icon};

/// L'habit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Le geste principal (`.btn.k`) : du violet à la couleur du film.
    Play,
    /// L'action principale d'un écran : le même.
    Solid,
    /// Le bouton simple (`.btn`) : un voile.
    #[default]
    Soft,
    /// Sur une image (`.btn.glass`) : une encre à la teinte de la page.
    OnMedia,
    /// Sans fond au repos (`.btn.no`).
    Ghost,
    /// Sur une VIDÉO, le geste principal (`.btn.wht`) : blanc, jamais violet.
    White,
    /// Sur une vidéo, les autres (`.btn.gr`).
    Grey,
    Danger,
    Accent,
}

/// `.btn.sm` (36), `.btn` (44), `.btn.big` (52).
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
            Self::Small => (36.0, 14.0, 7.0, 13.5, 17.0),
            Self::Medium => (44.0, 20.0, 9.0, 15.0, 19.0),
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
    /// Le grand appel d'un état vide : plus large, plus gras.
    cta: bool,
    behind: Option<Rgba>,
    /// La bulle du `title=` de la référence (H-6).
    title: Option<SharedString>,
    /// La page où il mène, préparée dès qu'on le vise (`route::aimed`).
    aims: Option<SharedString>,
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
            aims: None,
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

    /// Le grand appel d'un état vide : 28 de côté, gras.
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

    /// L'adresse où il mène : le pointeur posé dessus la prépare, l'appui aussitôt.
    pub fn aims(mut self, address: impl Into<SharedString>) -> Self {
        self.aims = Some(address.into());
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
    let frosted = variant == ButtonVariant::OnMedia && !disabled && frost::over_picture();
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
        .font_weight(WEIGHT_650)
        .text_color(ink)
        .whitespace_nowrap();
    base = match (variant, rest) {
        (ButtonVariant::Play | ButtonVariant::Solid, _) if disabled => base.bg(faded(theme::action().start)),
        // Le dégradé, puis le jour qui l'éclaire au survol, sous le libellé.
        (ButtonVariant::Play | ButtonVariant::Solid, _) => {
            let group = SharedString::from("main-action");
            base.group(group.clone()).child(action_fill(theme::RADIUS_PILL)).child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::hex_alpha(0xFFFFFF, 0.1))
                    .opacity(0.0)
                    .group_hover(group, |style| style.opacity(1.0)),
            )
        }
        // Sur la scène d'un film : la couleur de ce qui est derrière, sous la teinte (`paint::frost`).
        (ButtonVariant::OnMedia, _) if frosted => {
            base.child(frost::plate(frost::Plate::new(theme::RADIUS_PILL, Grade::Image)))
        }
        (_, Some(color)) => base.bg(color),
        _ => base,
    };
    if variant == ButtonVariant::OnMedia {
        base = base.border_1().border_color(Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.13,
        });
    }
    if frosted {
        let lit = if theme::reads_light() {
            theme::palette().fill_medium
        } else {
            theme::hex_alpha(0xFFFFFF, 0.12)
        };
        base = base.group("on-media").child(
            div()
                .absolute()
                .inset_0()
                .rounded(theme::RADIUS_PILL)
                .bg(lit)
                .opacity(0.0)
                .group_hover("on-media", |style| style.opacity(1.0)),
        );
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
            m.padding = 28.0;
        }
        let behind = self.behind.unwrap_or(theme::palette().surface_0);
        let ink = dressed(self.variant, self.disabled, behind).2;
        let key = self.id.clone();
        let button = shell(self.id, self.variant, m.height, self.disabled, behind, self.on_click);
        let button = keyboard(button, key, self.disabled, window, cx)
            .gap(px(m.gap))
            .px(px(m.padding))
            .text_size(px(m.font))
            .line_height(px(m.font))
            .when(self.cta, |button| button.font_weight(theme::WEIGHT_BOLD))
            .children(self.icon.map(|glyph| icon(glyph, px(m.icon), ink).relative()))
            .child(div().relative().child(self.label))
            .when_some(self.title, |button, text| button.title(text))
            .when_some(self.aims.filter(|_| !self.disabled), crate::route::aimed);
        if self.full_width { button.w_full() } else { button }
    }
}
