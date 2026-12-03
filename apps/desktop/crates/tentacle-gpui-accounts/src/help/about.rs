//! « À propos » (`About.tsx`) : le logo de 96 et « Tentacle TV » (40 / 700), la version et la
//! plateforme, la description, les fonctionnalités (puces de 6), le contact, « Crédits &
//! Licences open-source », le pied. Colonne de 672 centrée (`max-w-2xl px-6 pt-16 pb-16`).
//!
//! La version dit aussi le NUMÉRO DE BUILD du paquet quand il en porte un (`kit::package`) : sur le
//! canal `dev` et sur TestFlight la version ne bouge pas d'un paquet au suivant, lui seul dit lequel
//! tourne. Et la section « Mises à jour » (`about_updates.rs`), dès que le moteur a répondu.
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, prelude::*, px};
use tentacle_client::{AppUpdateAnswer, AppUpdateEvent, AppUpdateIntent, AppUpdateView, Event};
use tentacle_gpui_kit::components::back_button;
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{engine, route, t};

use super::{APP_VERSION, about_updates, column, frame, heading, soft_link};
use crate::auth::mascot;

use crate::text::tracked_line;

/// `text-display-3 sm:text-[2.5rem]` : 40, 700, −0,025 em (la fenêtre du bureau est « sm »).
const TITLE: TextScale = TextScale {
    size: px(40.0),
    line_height: px(44.0),
    weight: Some(theme::WEIGHT_BOLD),
    display: true,
    tracking_em: -0.025,
};

pub struct AboutPage {
    /// Ce que le moteur dit des mises à jour ; `None` : pas encore répondu.
    updates: Option<AppUpdateView>,
    _events: Option<Subscription>,
}

impl AboutPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        if !engine::is_installed(cx) {
            return Self {
                updates: None,
                _events: None,
            };
        }
        let client = engine::client(cx);
        cx.spawn(async move |me, cx| {
            if let Ok(AppUpdateAnswer::View(first)) = client.ask(AppUpdateIntent::View).await {
                me.update(cx, |me, cx| {
                    me.updates = Some(*first);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        let events = engine::on_event(cx, |me: &mut Self, event, cx| {
            if let Event::AppUpdate(AppUpdateEvent::Changed { view }) = event {
                me.updates = Some(view.as_ref().clone());
                cx.notify();
            }
        });
        Self {
            updates: None,
            _events: Some(events),
        }
    }
}

/// « Version 1.50.0 », et son build quand le paquet en porte un.
fn version_words() -> String {
    match tentacle_gpui_kit::package::build_of(option_env!("TENTACLE_PACKAGE_BUILD")) {
        0 => t!("about:version", version = APP_VERSION),
        build => t!("about:versionBuild", version = APP_VERSION, build = build),
    }
}

/// Une ligne des fonctionnalités : la puce de 6 et le texte (`text-sm`, 8 d'écart).
fn feature(text: String) -> gpui::Div {
    let p = theme::palette();
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .size(px(6.0))
                .flex_none()
                .rounded(theme::RADIUS_PILL)
                .bg(p.text_quaternary),
        )
        .child(text)
}

impl Render for AboutPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let year = super::current_year();
        let back = back_button("about.back", false).on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        });
        let header = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(div().ml(px(-4.0)).flex_none().child(back))
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(px(20.0))
                    .child(mascot(px(96.0), cx))
                    .child(
                        div()
                            .child(tracked_line("Tentacle TV", TITLE, p.text_primary, window))
                            .child(
                                div()
                                    .mt(px(4.0))
                                    .text_size(px(14.0))
                                    .line_height(px(20.0))
                                    .text_color(p.text_tertiary)
                                    .child(format!("{} — Desktop", version_words())),
                            ),
                    ),
            );
        let features = [
            "about:featurePlayer",
            "about:featureResume",
            "about:featureRequests",
            "about:featureDesktop",
            "about:featureAdaptive",
            "about:featureNotifications",
        ];
        let body =
            column(px(64.0))
                .child(header)
                .child(
                    div()
                        .mt(px(32.0))
                        .max_w(px(624.0))
                        .text_size(px(16.0))
                        .line_height(px(26.0))
                        .text_color(p.text_secondary)
                        .child(t!("about:description")),
                )
                .children(self.updates.as_ref().map(|view| about_updates::section(view, window)))
                .child(heading(t!("about:features"), window))
                .child(
                    div()
                        .mt(px(12.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_secondary)
                        .children(features.iter().map(|key| feature(tentacle_gpui_kit::i18n::tr(key)))),
                )
                .child(heading(t!("about:contact"), window))
                .child(
                    div()
                        .mt(px(12.0))
                        .max_w(px(546.0))
                        .text_size(px(14.0))
                        .line_height(px(22.75))
                        .text_color(p.text_secondary)
                        .child(t!("about:contactText")),
                )
                .child(div().mt(px(40.0)).flex().child(soft_link(
                    "about.credits",
                    t!("about:creditsLink"),
                    |_, _, cx| route::navigate("/credits", cx),
                )))
                .child(
                    div()
                        .mt(px(32.0))
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(p.text_quaternary)
                        .child(t!("about:copyright", version = APP_VERSION, year = year)),
                );
        frame("about-page", body, cx)
    }
}
