//! Les briques des pages d'administration (`components/admin/kit`) : l'en-tête de page
//! (`AdminPageHeader` : Retour, titre, phrase, pastilles, actions, résumé), la carte de section
//! (`AdminSection`, `.ui-panel`), la pastille d'état (`StatusPill`), l'encadré (`AdminNotice`).
use gpui::{AnyElement, Div, IntoElement, ParentElement, Rgba, Styled, Window, div, prelude::FluentBuilder, px};
use tentacle_gpui_kit::components::{self, TitleSize};
use tentacle_gpui_kit::theme;

/// L'en-tête d'une page (`head` de la maquette) : le titre à l'affiche, ses étiquettes, la phrase ; les
/// gestes à droite, au pied ; puis ce qui la résume, sur toute la largeur. Le retour est à la coquille.
pub struct Header {
    title: String,
    description: Option<String>,
    badges: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    summary: Option<AnyElement>,
}

impl Header {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            badges: Vec::new(),
            actions: Vec::new(),
            summary: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn summary(mut self, summary: impl IntoElement) -> Self {
        self.summary = Some(summary.into_any_element());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badges.push(badge.into_any_element());
        self
    }

    pub fn render(self, window: &Window) -> Div {
        let p = theme::palette();
        let room = crate::screen::room(window);
        let aside: Vec<AnyElement> = self.badges.into_iter().chain(self.actions).collect();
        // Le titre laisse aux gestes la place d'un bouton ; page étroite, ils passent dessous.
        let reserved = if aside.is_empty() || crate::screen::narrow(window) {
            px(0.0)
        } else {
            px(220.0)
        };
        let text = div()
            .min_w_0()
            .flex_1()
            .min_w(px(280.0))
            .child(
                components::title(self.title, TitleSize::D1)
                    .max_width(room - reserved)
                    .lines(2)
                    .color(p.text_primary),
            )
            .children(self.description.map(|description| {
                div()
                    .mt(px(12.0))
                    .max_w(px(640.0))
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .text_color(p.text_secondary)
                    .child(description)
            }));
        div()
            .mb(px(30.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .justify_between()
                    .gap(px(20.0))
                    .child(text)
                    .when(!aside.is_empty(), |top| {
                        top.child(
                            div()
                                .flex_none()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .children(aside),
                        )
                    }),
            )
            .children(self.summary.map(|summary| div().mt(px(24.0)).child(summary)))
    }
}

/// Le corps d'une page : ses panneaux à la suite, à 14 l'un de l'autre.
pub fn body() -> Div {
    div().flex().flex_col().gap(crate::pan::BETWEEN)
}

/// Une carte de section (`lg-content ui-panel`) : en-tête `px-5 pt-5` (titre `text-heading-3`,
/// phrase 14 relaxed), puis le corps (`p-5`, ou bord à bord avec `flush`).
pub fn section(title: Option<String>, description: Option<String>, flush: bool) -> Div {
    section_with(title, description, flush, None)
}

/// `section`, avec l'action de l'en-tête (`AdminSection actions`) à droite du titre.
pub fn section_with(
    title: Option<String>,
    description: Option<String>,
    flush: bool,
    action: Option<AnyElement>,
) -> Div {
    section_head(title, description, flush, None, action)
}

/// `section`, avec sa pastille d'état à côté du titre (`AdminSection badges`).
pub fn section_badged(title: String, description: String, badge: AnyElement) -> Div {
    section_head(Some(title), Some(description), false, Some(badge), None)
}

fn section_head(
    title: Option<String>,
    description: Option<String>,
    flush: bool,
    badge: Option<AnyElement>,
    action: Option<AnyElement>,
) -> Div {
    let p = theme::palette();
    let has_header = title.is_some() || description.is_some();
    components::panel()
        .when(flush, |panel| panel.overflow_hidden())
        .when(has_header, |panel| {
            let text = div()
                .min_w_0()
                .flex_1()
                .when_some(title, |head, title| {
                    head.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(crate::pan::heading(title))
                            .children(badge),
                    )
                })
                .when_some(description, |head, description| {
                    head.child(crate::pan::hint(description).mt(px(4.0)).max_w(px(640.0)))
                });
            panel.child(
                div()
                    .px(crate::pan::SIDE)
                    .pt(px(20.0))
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .child(text)
                    .children(action.map(|action| div().flex_none().child(action))),
            )
        })
}

/// Le ton d'une pastille (`StatusPill`) — les six de la référence, servis au fil des pages.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Success,
    Warning,
    Error,
    Info,
    Neutral,
    Brand,
}

/// (fond, encre, point) d'un ton.
pub fn tone_colors(tone: Tone) -> (Rgba, Rgba, Rgba) {
    let p = theme::palette();
    match tone {
        Tone::Success => (p.status_success_bg, p.status_success_fg, p.status_success),
        Tone::Warning => (p.status_warning_bg, p.status_warning_fg, p.status_warning),
        Tone::Error => (p.status_error_bg, p.status_error_fg, p.status_error),
        Tone::Info => (p.status_info_bg, p.status_info_fg, p.status_info),
        Tone::Neutral => (p.fill_soft, p.text_tertiary, p.text_quaternary),
        Tone::Brand => (p.accent_soft, p.accent, p.accent),
    }
}

fn tag_tone(tone: Tone) -> components::Tone {
    match tone {
        Tone::Success => components::Tone::Success,
        Tone::Warning => components::Tone::Warning,
        Tone::Error => components::Tone::Danger,
        Tone::Info => components::Tone::Info,
        Tone::Neutral => components::Tone::Neutral,
        Tone::Brand => components::Tone::Key,
    }
}

/// Un état (`.tag` de la maquette) : une petite étiquette pleine ; hors d'une liste, un peu plus grande.
pub fn pill(tone: Tone, label: impl Into<String>, small: bool) -> Div {
    let tag = components::tag(label.into(), tag_tone(tone));
    if small {
        tag
    } else {
        tag.px(px(12.0))
            .py(px(6.0))
            .rounded(px(8.0))
            .text_size(px(14.0))
            .line_height(px(20.0))
    }
}

pub use crate::notice::{notice, notice_with};

pub use crate::people::{face, initial_avatar, user_avatar};

pub use crate::form::{eyebrow, field_label, scoped_section, server_scope};
