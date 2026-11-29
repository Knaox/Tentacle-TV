//! Les briques des pages d'administration (`components/admin/kit`) : l'en-tête de page
//! (`AdminPageHeader` : Retour, titre, phrase, pastilles, actions, résumé), la carte de section
//! (`AdminSection`, `.ui-panel`), la pastille d'état (`StatusPill`), l'encadré (`AdminNotice`).
use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Rgba, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::components::{self, back_button};
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::theme::{self, TextScaleExt};

/// L'en-tête d'une page (`mb-7`) : Retour (`-ml-1`), le titre (30 / 650, interligne 1,15), la phrase
/// (14, `leading-relaxed`, 65 caractères au plus), puis le résumé sur toute la largeur (`mt-5`).
pub struct Header {
    pub title: String,
    pub description: Option<String>,
    pub badges: Vec<AnyElement>,
    pub actions: Vec<AnyElement>,
    pub summary: Option<AnyElement>,
    /// Des onglets à côté de Retour (`AdminPage nav`) : le titre passe alors sur sa propre ligne.
    pub nav: Option<AnyElement>,
}

impl Header {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            badges: Vec::new(),
            actions: Vec::new(),
            summary: None,
            nav: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn nav(mut self, nav: impl IntoElement) -> Self {
        self.nav = Some(nav.into_any_element());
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

    pub fn render(self) -> Div {
        let p = theme::palette();
        let back = || {
            back_button("admin-back", false).on_click(|_, _, cx: &mut App| {
                if !route::back(cx) {
                    route::replace("/", cx);
                }
            })
        };
        let titles = div()
            .min_w_0()
            .flex_1()
            .pt(px(2.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(12.0))
                    .gap_y(px(8.0))
                    .child(
                        div()
                            .text_size(px(30.0))
                            .line_height(px(34.5))
                            .font_weight(FontWeight(650.0))
                            .text_color(p.text_primary)
                            .child(self.title),
                    )
                    .children(self.badges),
            )
            .when_some(self.description, |titles, description| {
                titles.child(
                    div()
                        .mt(px(6.0))
                        // `max-w-[65ch]` d'un texte de 14 : 583,2 dans la référence.
                        .max_w(px(583.2))
                        .text_size(px(14.0))
                        .line_height(px(22.75))
                        .text_color(p.text_secondary)
                        .child(description),
                )
            });
        let nav = self.nav;
        let with_nav = nav.is_some();
        let lead = div().min_w_0().flex_1().flex().items_start().gap(px(12.0));
        let lead = if with_nav {
            lead.child(titles)
        } else {
            lead.child(div().ml(px(-4.0)).child(back())).child(titles)
        };
        let top = div()
            .flex()
            .items_start()
            .justify_between()
            .gap_x(px(24.0))
            .child(lead)
            .when(!self.actions.is_empty(), |top| {
                top.child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .children(self.actions),
                )
            });
        // `AdminPage nav` : Retour et les onglets sur une ligne (`mb-5`), le titre dessous.
        let header = match nav {
            Some(nav) => div().child(
                div()
                    .mb(px(20.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(div().ml(px(-4.0)).child(back()))
                    // `nav.pb-1` : 40 de haut, les onglets (36) en haut — 2 au-dessus du centre de Retour.
                    .child(div().pb(px(4.0)).child(nav)),
            ),
            None => div(),
        };
        header
            .mb(px(28.0))
            .child(top)
            .when_some(self.summary, |header, summary| {
                header.child(div().mt(px(20.0)).child(summary))
            })
    }
}

/// Le corps d'une page : ses sections espacées de 24 (`space-y-6`).
pub fn body() -> Div {
    div().flex().flex_col().gap(px(24.0))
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
                            .child(
                                div()
                                    .text_scale(theme::HEADING_3)
                                    .text_color(p.text_primary)
                                    .child(title),
                            )
                            .children(badge),
                    )
                })
                .when_some(description, |head, description| {
                    head.child(
                        div()
                            .mt(px(4.0))
                            .max_w(px(628.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_secondary)
                            .child(description),
                    )
                });
            panel.child(
                div()
                    .px(px(20.0))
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

/// `StatusPill` : la pilule pleine, le point de 6 devant le libellé ; `small` : 24 de haut, 11 points.
pub fn pill(tone: Tone, label: impl Into<String>, small: bool) -> Div {
    let (_, _, dot) = tone_colors(tone);
    pill_frame(tone, small)
        .child(div().size(px(6.0)).rounded(theme::RADIUS_PILL).bg(dot))
        .child(label.into())
}

/// `StatusPill dot={false}` : la pastille sans son point (« Non enregistré », « Vous »).
pub fn pill_plain(tone: Tone, label: impl Into<String>, small: bool) -> Div {
    pill_frame(tone, small).child(label.into())
}

fn pill_frame(tone: Tone, small: bool) -> Div {
    let (fill, ink, _) = tone_colors(tone);
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.0))
        .h(px(if small { 24.0 } else { 28.0 }))
        .px(px(if small { 8.0 } else { 10.0 }))
        .rounded(theme::RADIUS_PILL)
        .bg(fill)
        .text_size(px(if small { 11.0 } else { 12.0 }))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
}

pub use crate::notice::{notice, notice_with};

pub use crate::people::{initial_avatar, user_avatar, users_tabs};

pub use crate::form::{eyebrow, field_label, scoped_section, server_scope};
