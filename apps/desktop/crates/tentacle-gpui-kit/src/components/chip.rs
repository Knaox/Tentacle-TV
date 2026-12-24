//! La PUCE (`.chip`) : un tri, un filtre, un genre — une pilule de 36, l'encre secondaire sur un voile ;
//! CHOISIE, elle s'inverse (l'encre pour fond). Et l'ÉTIQUETTE (`.tag`) : « 4K », « VF », un état.
//!
//! ```ignore
//! Chip::new("tri-titre", t!("library:sortTitle")).on(tri == Tri::Title).on_click(…)
//! tag("4K", Tone::Neutral)      tag(t!("admin:online"), Tone::Success)
//! ```
use gpui::{App, ClickEvent, Div, ElementId, IntoElement, RenderOnce, Rgba, SharedString, Window, div, prelude::*, px};

use super::tooltip::Titled;
use crate::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD};
use crate::{Icon, icon};

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    icon: Option<Icon>,
    /// Ce qui se lit après le libellé (« Genre 3 »).
    count: Option<usize>,
    /// Un chevron : la puce ouvre un menu.
    opens: bool,
    /// Au bout : la croix d'une étiquette qu'on retire, le plus de celle qu'on ajoute.
    trailing: Option<Icon>,
    on: bool,
    disabled: bool,
    title: Option<SharedString>,
    on_click: Option<Click>,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            opens: false,
            trailing: None,
            on: false,
            disabled: false,
            title: None,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = (count > 0).then_some(count);
        self
    }

    pub fn opens(mut self) -> Self {
        self.opens = true;
        self
    }

    /// Le signe au bout (retirer, ajouter) ; un libellé très long se coupe.
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn title(mut self, text: impl Into<SharedString>) -> Self {
        self.title = Some(text.into());
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let (ground, ink) = if self.on {
            (p.cta_primary_bg, p.cta_primary_fg)
        } else {
            (p.fill_subtle, p.text_secondary)
        };
        let mark = crate::bench::probe(self.id.to_string());
        let focus = (!self.disabled).then(|| crate::focus::handle(self.id.clone(), window, cx));
        let ring = focus
            .as_ref()
            .is_some_and(|focus| crate::focus::shows_ring(focus, window));
        div()
            .id(self.id)
            .relative()
            .children(mark)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(7.0))
            .h(px(36.0))
            .px(px(15.0))
            .rounded(theme::RADIUS_PILL)
            .bg(ground)
            .text_color(ink)
            .text_size(px(13.5))
            .line_height(px(18.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .whitespace_nowrap()
            .children(self.icon.map(|glyph| icon(glyph, px(17.0), ink)))
            .child(div().max_w(px(260.0)).truncate().child(self.label))
            .children(self.count.map(|count| div().opacity(0.7).child(count.to_string())))
            .when(self.opens, |chip| chip.child(icon(Icon::CaretDown, px(13.0), ink)))
            .children(self.trailing.map(|glyph| icon(glyph, px(13.0), ink)))
            .when_some(focus, |chip, focus| chip.track_focus(&focus))
            .when(ring, |chip| chip.child(crate::focus::ring(theme::RADIUS_PILL, 2.0)))
            .when_some(self.title, |chip, text| chip.title(text))
            .when(self.disabled, |chip| chip.opacity(0.45))
            .when(!self.disabled, |chip| {
                let hover = if self.on { p.cta_primary_bg_hover } else { p.fill_medium };
                let hover_ink = if self.on { ink } else { p.text_primary };
                chip.cursor_pointer()
                    .hover(move |style| style.bg(hover).text_color(hover_ink))
                    .active(|style| style.opacity(0.85))
            })
            .when_some(self.on_click.filter(|_| !self.disabled), |chip, click| {
                chip.on_click(click)
            })
    }
}

/// Le ton d'une étiquette.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    /// La couleur vive.
    Key,
    Success,
    Warning,
    Danger,
    Info,
}

impl Tone {
    /// Fond et encre.
    pub fn colors(self) -> (Rgba, Rgba) {
        let p = theme::palette();
        match self {
            Self::Neutral => (p.fill_medium, p.text_secondary),
            Self::Key => (p.accent_soft, p.accent),
            Self::Success => (p.status_success_bg, p.status_success_fg),
            Self::Warning => (p.status_warning_bg, p.status_warning_fg),
            Self::Danger => (p.status_error_bg, p.status_error_fg),
            Self::Info => (p.status_info_bg, p.status_info_fg),
        }
    }
}

/// `.tag` : une petite étiquette (12 / 650, coins de 6).
pub fn tag(label: impl Into<SharedString>, tone: Tone) -> Div {
    let (ground, ink) = tone.colors();
    div()
        .flex_none()
        .px(px(7.0))
        .py(px(2.0))
        .rounded(theme::RADIUS_SM)
        .bg(ground)
        .text_color(ink)
        .text_size(px(12.0))
        .line_height(px(18.0))
        .font_weight(WEIGHT_650)
        .whitespace_nowrap()
        .child(label.into())
}

/// `.cap` : un intertitre discret (12 / 600, tertiaire), en toutes lettres — jamais en capitales.
pub fn cap(label: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.0))
        .line_height(px(18.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(theme::palette().text_tertiary)
        .child(label.into())
}
