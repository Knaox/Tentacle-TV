//! L'HÔTE d'une page d'extension, par son `nav` : il attend que le registre sache quelle vue la
//! sert, puis monte sa pile. Tant que le moteur n'a pas répondu : RIEN (ni squelette, ni erreur) ;
//! une page qu'aucune extension ne sert à ce compte : un mot, sans reproche.
use gpui::{Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::{page, t, theme};

use crate::pane::memory::kept_state;
use crate::registry;
use crate::stack::{StackKind, ViewStack};

pub struct PageHost {
    nav: String,
    kind: StackKind,
    stack: Option<Entity<ViewStack>>,
    /// Le défilement de la page, pris à SA naissance (la liste des pages peut arriver après).
    scroll: ScrollHandle,
    _registry: Subscription,
}

impl PageHost {
    pub fn new(nav: String, kind: StackKind, cx: &mut Context<Self>) -> Self {
        // Une page de la coquille va d'un bord à l'autre ; sa scène, quand elle en a une, reste sombre en clair.
        if kind == StackKind::Page {
            page::claim_dark_scene(cx);
        }
        let mut host = Self {
            nav,
            kind,
            stack: None,
            scroll: page::scroll(cx),
            _registry: registry::observe(cx, |host: &mut PageHost, cx| {
                host.resolve(cx);
                cx.notify();
            }),
        };
        host.resolve(cx);
        // La liste a pu vieillir (une extension installée depuis) : on la redemande derrière.
        registry::refresh_if_stale(cx);
        host
    }

    /// Monte la pile dès que le registre connaît la page (une pile montée ne se remonte pas).
    fn resolve(&mut self, cx: &mut Context<Self>) {
        if self.stack.is_some() {
            return;
        }
        let Some((mut address, stacked)) = registry::address_of(&self.nav, cx) else {
            return;
        };
        let (kind, scroll) = (self.kind, self.scroll.clone());
        self.stack = Some(if kind == StackKind::Page {
            // De retour sur cette page : l'onglet, les filtres et la période qu'on y avait laissés.
            if let Some(state) = kept_state(cx) {
                address.state = state;
            }
            cx.new(|cx| ViewStack::page(address, stacked, scroll, cx))
        } else {
            cx.new(|cx| ViewStack::new(address, kind, None, cx))
        });
    }
}

impl Render for PageHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(stack) = &self.stack {
            // La page de la coquille remplit la fenêtre (elle défile) ; montée chez un hôte, elle
            // garde sa hauteur naturelle.
            let frame = if self.kind == StackKind::Page {
                div().size_full()
            } else {
                div().w_full()
            };
            return frame.child(stack.clone());
        }
        let frame = div().w_full();
        // Une lecture en vol (la prise relit avant de conclure) : rien encore.
        if !registry::may_say_missing(cx) {
            return frame;
        }
        frame
            .py(px(96.0))
            .flex()
            .justify_center()
            .text_size(px(15.0))
            .text_color(theme::palette().text_secondary)
            .child(t!("extensionViews:notFound"))
    }
}
