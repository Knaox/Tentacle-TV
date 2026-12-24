//! L'ÉCRAN d'une section : le sommaire à gauche, qui reste en place, et la page de la section, une vue à
//! elle, qui défile. Page étroite : le sommaire passe au-dessus et défile avec le reste.
use std::time::Duration;

use gpui::{
    AnyView, App, Context, IntoElement, ParentElement, Pixels, Render, ScrollHandle, Styled, Subscription, Window, div,
    prelude::*, px,
};
use tentacle_client::{AdminAnswer, AdminIntent, AdminSection, Client, Refused};
use tentacle_gpui_kit::carry::carry_whole;
use tentacle_gpui_kit::engine::{QueryKey, Resource};
use tentacle_gpui_kit::{bench, comeback, page, session};

use crate::shell;

/// Les sections ne changent qu'avec le serveur : une réponse d'une minute sert sans redemander.
const FRESH: Duration = Duration::from_secs(60);

/// `.set.adm` : 1 280 au plus, 210 de sommaire, 44 d'écart.
const FRAME: Pixels = px(1280.0);
const RAIL: Pixels = px(210.0);
const GAP: Pixels = px(44.0);
/// En dessous, le sommaire passe au-dessus.
const STACKED: Pixels = px(860.0);
const BOTTOM: Pixels = px(110.0);

fn available(window: &Window) -> Pixels {
    page::width(window) - page::PAD_LEFT - page::PAD_RIGHT
}

fn stacked(window: &Window) -> bool {
    available(window) < STACKED
}

/// La largeur d'une page d'administration dans cette fenêtre, sommaire retiré.
pub fn room(window: &Window) -> Pixels {
    let frame = available(window).min(FRAME);
    if stacked(window) { frame } else { frame - RAIL - GAP }
}

/// La page est-elle étroite ? (deux colonnes au lieu de quatre, une au lieu de deux)
pub fn narrow(window: &Window) -> bool {
    room(window) < px(760.0)
}

pub struct AdminScreen {
    active: &'static str,
    sections: Resource<Vec<AdminSection>>,
    page: AnyView,
    scroll: ScrollHandle,
    _session: Subscription,
}

async fn sections(client: Client) -> Result<Vec<AdminSection>, Refused> {
    match client.ask(AdminIntent::Sections).await? {
        AdminAnswer::Sections(list) => Ok(list),
        _ => Err(Refused::internal()),
    }
}

impl AdminScreen {
    pub fn new(
        active: &'static str,
        build: impl FnOnce(&mut Window, &mut App) -> AnyView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::faces::warm(cx);
        let page = build(window, cx);
        Self {
            active,
            sections: Resource::cached(
                cx,
                QueryKey::new("admin.sections", &()),
                FRESH,
                |screen| &mut screen.sections,
                sections,
            ),
            page,
            scroll: page::scroll(cx),
            _session: session::observe(cx, |screen: &mut AdminScreen, cx| {
                screen.sections.reload(cx, |screen| &mut screen.sections, sections);
            }),
        }
    }
}

impl Render for AdminScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        comeback::name(shell::section_name(self.active), cx);
        let list: &[AdminSection] = self.sections.get().map_or(&[], Vec::as_slice);
        let stacked = stacked(window);
        let rail = shell::rail(list, self.active, stacked);
        let content = div().w(room(window)).max_w_full().child(carry_whole(self.page.clone()));
        let scroll = div()
            .id("admin-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        let screen = div().size_full().relative().children(bench::probe("admin.screen"));
        if stacked {
            return screen.child(
                scroll.child(
                    div()
                        .pt(page::TOP)
                        .pb(BOTTOM)
                        .pl(page::PAD_LEFT)
                        .pr(page::PAD_RIGHT)
                        .flex()
                        .flex_col()
                        .gap(px(20.0))
                        .child(rail)
                        .child(content),
                ),
            );
        }
        screen
            .child(
                scroll.child(
                    div()
                        .pt(page::TOP)
                        .pb(BOTTOM)
                        .pl(page::PAD_LEFT + RAIL + GAP)
                        .child(content),
                ),
            )
            .child(
                div()
                    .absolute()
                    .left(page::PAD_LEFT)
                    .top(page::TOP)
                    .w(RAIL)
                    .child(rail.w(RAIL)),
            )
    }
}
