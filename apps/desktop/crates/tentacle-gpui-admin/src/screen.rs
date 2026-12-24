//! L'ÉCRAN d'une section : le rail (sections du moteur, gardées en cache) et la page de la section,
//! une vue à elle. Le rail reste en place pendant que la page défile (le `md:sticky` du web).
use std::time::Duration;

use gpui::{
    AnyView, App, Context, IntoElement, ParentElement, Render, ScrollHandle, Styled, Subscription, Window, div,
    prelude::*, px,
};
use tentacle_client::{AdminAnswer, AdminIntent, AdminSection, Client, Refused};
use tentacle_gpui_kit::carry::carry_whole;
use tentacle_gpui_kit::engine::{QueryKey, Resource};
use tentacle_gpui_kit::{bench, page, session, theme};

use crate::shell;

/// Les sections ne changent qu'avec le serveur : une réponse d'une minute sert sans redemander.
const FRESH: Duration = Duration::from_secs(60);

/// Ce qui peut déborder à gauche de la page sans être rogné (Retour en `-ml-1`, anneau de focus).
const BLEED: gpui::Pixels = px(8.0);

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
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let list: &[AdminSection] = self.sections.get().map_or(&[], Vec::as_slice);
        let top = theme::TOPNAV_HEIGHT + px(24.0);
        div()
            .size_full()
            .flex()
            .gap(px(24.0))
            .px(px(32.0))
            .children(bench::probe("admin.screen"))
            .child(div().pt(top).child(shell::rail(list, self.active, window)))
            .child(
                // D-35 : le conteneur défilant rogne AUSSI à l'horizontale ; le Retour de l'en-tête
                // déborde de 4 à gauche (`-ml-1`). La colonne s'élargit donc de `BLEED` vers la gauche
                // et rend cette place en marge intérieure : même géométrie, rien de rogné.
                div()
                    .id("admin-page")
                    .min_w_0()
                    .flex_1()
                    .h_full()
                    .ml(-BLEED)
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .pt(top)
                            .pb(px(64.0))
                            .pl(BLEED)
                            .child(carry_whole(self.page.clone())),
                    ),
            )
    }
}
