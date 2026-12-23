//! La CARTE D'AVIS (`components/notices/NoticeCard.tsx`) : un avertissement surgissant — surface
//! pleine, liseré net, barre de couleur à GAUCHE (rouge : une panne ; ambre : une recommandation ;
//! l'accent : une information), la pastille de son icône, le temps qui reste écrit et une barre qui
//! se vide (suspendus au survol), le titre, les lignes, une action principale et une seconde, la
//! croix de 44. Deux surfaces : celle de l'app (suit le thème) et celle du LECTEUR, sombre en dur
//! dans les deux thèmes (posée sur la vidéo).
//!
//! Le compte à rebours est à l'appelant (`countdown` : secondes restantes, s'il s'écoule ; la
//! part restante pour la barre) ; il apprend le survol par `on_hover`, pour le suspendre.
use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use super::Floats as _;
use super::notice_look::{countdown_line, look};
use crate::paint::frost::Grade;
use crate::theme;
use crate::{Icon, i18n, icon};

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Hover = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// La gravité : la couleur de la barre, de la pastille et du temps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeSeverity {
    Blocking,
    Recommendation,
    Info,
}

/// Où la carte est posée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoticeSurface {
    #[default]
    App,
    /// Sur la vidéo : sombre en dur, dans les deux thèmes.
    Player,
}

/// Le temps qui reste (écrit et en barre) d'un avis qui s'efface seul.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoticeCountdown {
    pub seconds_left: u32,
    /// Il s'écoule (ni survolé, ni caché).
    pub running: bool,
    /// La part du temps qui reste (0 → 1), la longueur de la barre.
    pub remaining: f32,
}

#[derive(IntoElement)]
pub struct NoticeCard {
    id: ElementId,
    severity: NoticeSeverity,
    glyph: Icon,
    title: Option<SharedString>,
    lines: Vec<SharedString>,
    primary: Option<(SharedString, Click)>,
    secondary: Option<(SharedString, Click)>,
    on_close: Option<Click>,
    on_hover: Option<Hover>,
    countdown: Option<NoticeCountdown>,
    surface: NoticeSurface,
}

impl NoticeCard {
    pub fn new(id: impl Into<ElementId>, severity: NoticeSeverity, glyph: Icon) -> Self {
        Self {
            id: id.into(),
            severity,
            glyph,
            title: None,
            lines: Vec::new(),
            primary: None,
            secondary: None,
            on_close: None,
            on_hover: None,
            countdown: None,
            surface: NoticeSurface::App,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn line(mut self, line: impl Into<SharedString>) -> Self {
        self.lines.push(line.into());
        self
    }

    pub fn primary(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.primary = Some((label.into(), Rc::new(on_click)));
        self
    }

    pub fn secondary(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.secondary = Some((label.into(), Rc::new(on_click)));
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(on_close));
        self
    }

    /// Le survol de la carte (le compte à rebours se suspend).
    pub fn on_hover(mut self, on_hover: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Rc::new(on_hover));
        self
    }

    pub fn countdown(mut self, countdown: Option<NoticeCountdown>) -> Self {
        self.countdown = countdown;
        self
    }

    pub fn surface(mut self, surface: NoticeSurface) -> Self {
        self.surface = surface;
        self
    }
}

impl RenderOnce for NoticeCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let look = look(self.surface);
        let (accent, chip) = match self.severity {
            NoticeSeverity::Blocking => (p.status_error, (p.status_error_bg, p.status_error_fg)),
            NoticeSeverity::Recommendation => (p.status_warning, (p.status_warning_bg, p.status_warning_fg)),
            NoticeSeverity::Info => (p.accent, look.info_chip),
        };
        let countdown = self.countdown.map(|countdown| countdown_line(countdown, look.meta));
        let text = div()
            .min_w_0()
            .flex_1()
            .children(countdown)
            .children(self.title.map(|title| {
                div()
                    .mt(px(2.0))
                    .text_size(px(14.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title)
            }))
            .children(self.lines.into_iter().map(|line| {
                div()
                    .mt(px(4.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(look.line)
                    .child(line)
            }));
        let head = div()
            .flex()
            .items_start()
            .gap(px(10.0))
            .child(
                div()
                    .mt(px(1.0))
                    .size(px(28.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .bg(chip.0)
                    .child(icon(self.glyph, px(15.0), chip.1)),
            )
            .child(text);
        let id = self.id.clone();
        let button = |name: &str, label: SharedString, on_click: Click, primary: bool| {
            div()
                .id(ElementId::Name(format!("{id}-{name}").into()))
                .min_h(px(36.0))
                .flex()
                .items_center()
                .px(px(16.0))
                .py(px(6.0))
                .rounded(theme::RADIUS_PILL)
                .border_1()
                .text_size(px(14.0))
                .cursor_pointer()
                .map(|button| {
                    if primary {
                        button
                            .border_color(p.cta_primary_border)
                            .bg(p.cta_primary_bg)
                            .text_color(p.cta_primary_fg)
                            .font_weight(FontWeight::SEMIBOLD)
                            .hover(move |style| style.bg(p.cta_primary_bg_hover))
                    } else {
                        let hover = look.hover;
                        button
                            .border_color(look.secondary_border)
                            .text_color(look.line)
                            .font_weight(FontWeight::MEDIUM)
                            .hover(move |style| style.bg(hover))
                    }
                })
                .child(label)
                .on_click(move |event, window, cx| on_click(event, window, cx))
        };
        let actions = (self.primary.is_some() || self.secondary.is_some()).then(|| {
            div()
                .mt(px(12.0))
                .pl(px(38.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .children(self.primary.map(|(label, click)| button("primary", label, click, true)))
                .children(
                    self.secondary
                        .map(|(label, click)| button("secondary", label, click, false)),
                )
        });
        let hover = look.hover;
        let close = self.on_close.map(|on_close| {
            div()
                .id(ElementId::Name(format!("{}-close", self.id).into()))
                .size(px(44.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .tooltip(crate::components::tip(i18n::tr("notices:close")))
                .child(icon(Icon::X, px(18.0), look.close))
                .on_click(move |event, window, cx| on_close(event, window, cx))
        });
        let bar = self
            .countdown
            .filter(|_| !crate::device::reduced_motion())
            .map(|countdown| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(3.0))
                    .bg(look.track)
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(countdown.remaining.clamp(0.0, 1.0)))
                            .bg(accent),
                    )
            });
        let on_hover = self.on_hover;
        // Verre allumé, sur la page (`.lg-notice`, rayon 16) ; celle du lecteur reste à l'encre.
        let (app, spec) = (
            self.surface == NoticeSurface::App,
            crate::glass::GlassSpec::surface().radius(16.0),
        );
        // Un avis flotte sur la page ou la vidéo : il arrête le clic et le survol (H-29).
        let card = crate::glass::surface(self.id, if app { spec } else { spec.off() });
        // Sur la page, la matière des plaques ; sur la vidéo, l'aplat de graphite.
        let card = if app {
            card.plate(px(16.0), Grade::Deep)
        } else {
            card.rounded(px(16.0)).border_1().border_color(look.border).bg(look.bg)
        };
        card.floats()
            .relative()
            .flex()
            .items_stretch()
            .gap(px(12.0))
            .overflow_hidden()
            .text_color(look.ink)
            .py(px(12.0))
            .pl(px(12.0))
            .pr(px(4.0))
            .shadow(theme::shadow_dropdown())
            .on_hover(move |hovered, window, cx| {
                if let Some(on_hover) = &on_hover {
                    on_hover(*hovered, window, cx);
                }
            })
            .child(div().w(px(4.0)).flex_none().rounded(theme::RADIUS_PILL).bg(accent))
            .child(div().min_w_0().flex_1().py(px(2.0)).child(head).children(actions))
            .children(close)
            .children(bar)
    }
}
