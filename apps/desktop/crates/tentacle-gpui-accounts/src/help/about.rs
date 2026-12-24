//! « À propos » : le nom à l'affiche et la mascotte en grand ; ce qu'est l'app, sa version (et son NUMÉRO
//! DE BUILD quand le paquet en porte un : sur le canal `dev` et sur TestFlight, lui seul dit lequel
//! tourne), les nouveautés, les crédits. Dessous : les mises à jour (`about_updates.rs`), ce que l'app
//! sait faire, le contact.
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Pixels, Render, ScrollHandle, SharedString, Styled, Subscription,
    Window, div, prelude::*, px,
};
use tentacle_client::{AppUpdateAnswer, AppUpdateEvent, AppUpdateIntent, AppUpdateView, Event};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, great_mascot, title};
use tentacle_gpui_kit::{Icon, comeback, engine, i18n, icon, page, route, t, theme};

use super::{APP_VERSION, about_updates, heading, prose, room};

pub struct AboutPage {
    /// Ce que le moteur dit des mises à jour ; `None` : pas encore répondu.
    updates: Option<AppUpdateView>,
    _events: Option<Subscription>,
    scroll: ScrollHandle,
}

impl AboutPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // La mascotte va jusqu'au bord de la fenêtre.
        page::claim_bleed(cx);
        let scroll = page::scroll(cx);
        if !engine::is_installed(cx) {
            return Self {
                updates: None,
                _events: None,
                scroll,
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
            scroll,
        }
    }

    /// Le premier écran : le nom, ce qu'est l'app, ses deux portes, sa version.
    fn words(width: Pixels) -> gpui::Div {
        let p = theme::palette();
        div()
            // Sur deux lignes, comme une affiche. En colonne : dans un bloc, les marges que chaque titre
            // reprend pour son encre se confondraient.
            .child(div().flex().flex_col().children(["Tentacle", "TV"].map(|word| {
                title(SharedString::from(word), TitleSize::D0)
                    .max_width(width)
                    .color(p.text_primary)
            })))
            .child(
                div()
                    .mt(px(22.0))
                    .mb(px(22.0))
                    .max_w(px(470.0))
                    .text_size(px(17.0))
                    .line_height(px(26.0))
                    .text_color(p.text_secondary)
                    .child(t!("mueSettings:about.lead")),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(10.0))
                    .child(
                        Button::new("about.news", t!("mueSettings:about.news"))
                            .variant(ButtonVariant::Solid)
                            .icon(Icon::Sparkle)
                            .on_click(|_, _, cx| route::navigate("/whats-new", cx)),
                    )
                    .child(
                        Button::new("about.credits", t!("mueSettings:about.credits"))
                            .on_click(|_, _, cx| route::navigate("/credits", cx)),
                    ),
            )
            .child(
                div()
                    .mt(px(28.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(format!("{}, {}", version_words(), t!("mueSettings:about.licence"))),
            )
    }

    /// Sous le premier écran : ce que l'écran d'avant disait déjà.
    fn more(&self, width: Pixels) -> gpui::Div {
        let features = [
            "about:featurePlayer",
            "about:featureResume",
            "about:featureRequests",
            "about:featureDesktop",
            "about:featureAdaptive",
            "about:featureNotifications",
        ];
        let year = super::current_year();
        div()
            .w(width)
            .max_w_full()
            .children(self.updates.as_ref().map(|view| about_updates::section(view, width)))
            .child(heading(t!("about:features"), width))
            .child(prose(t!("about:description")).mb(px(16.0)))
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_x(px(24.0))
                    .gap_y(px(10.0))
                    .children(features.map(|key| feature(i18n::tr(key)))),
            )
            .child(heading(t!("about:contact"), width))
            .child(prose(t!("about:contactText")))
            .child(
                div()
                    .mt(px(40.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(theme::palette().text_tertiary)
                    .child(t!("about:copyright", version = APP_VERSION, year = year)),
            )
    }
}

/// « Version 1.50.0 », et son build quand le paquet en porte un.
fn version_words() -> String {
    match tentacle_gpui_kit::package::build_of(option_env!("TENTACLE_PACKAGE_BUILD")) {
        0 => t!("about:version", version = APP_VERSION),
        build => t!("about:versionBuild", version = APP_VERSION, build = build),
    }
}

/// Une ligne des fonctionnalités : la coche vive et son texte.
fn feature(text: String) -> AnyElement {
    let p = theme::palette();
    div()
        .min_w_0()
        .flex()
        .items_start()
        .gap(px(10.0))
        .child(
            div()
                .mt(px(3.0))
                .flex_none()
                .child(icon(Icon::CheckBold, px(15.0), p.accent)),
        )
        .child(prose(text).min_w_0())
        .into_any_element()
}

impl Render for AboutPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        comeback::name(t!("about:title"), cx);
        // Les couleurs de l'utilisateur à pleine voix, comme la maquette.
        theme::film::own_theme(cx);
        let (page_width, page_height) = (page::width(window), page::height(window));
        let words_width = (page_width - page::PAD_LEFT) * 0.52;
        // La mascotte tient l'écran : plus haute que la fenêtre, coupée en bas et des deux côtés. Dans une
        // boîte aussi large qu'elle, au milieu de la sienne : à l'étroit, elle se rangerait à droite.
        let (half, beast_width) = (page_width * 0.46, page_height * 1.4);
        let beast = div()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(half)
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left((half - beast_width) / 2.0)
                    .w(beast_width)
                    .child(great_mascot()),
            );
        let first = div().relative().w_full().h(page_height).child(beast).child(
            div()
                .h_full()
                .w(words_width)
                .ml(page::bleed() + page::PAD_LEFT)
                .flex()
                .flex_col()
                .justify_center()
                .child(Self::words(words_width)),
        );
        div()
            .id("about-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(first)
            .child(
                div()
                    .pl(page::bleed() + page::PAD_LEFT)
                    .pr(page::bleed_right() + page::PAD_RIGHT)
                    .pb(px(110.0))
                    .child(self.more(room(900.0, window))),
            )
    }
}
