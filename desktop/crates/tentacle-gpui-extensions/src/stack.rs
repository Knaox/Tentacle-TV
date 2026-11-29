//! La PILE d'une page d'extension : le volet de l'entrée, puis les pages qu'un geste `view` empile
//! (Retour les dépile). La page de l'entrée reste VIVANTE sous les pages empilées : son état ne se
//! perd pas, et le moteur continue de la relire. Trois cadres :
//!
//! - `Page` : sous la barre de Tentacle — elle défile elle-même et pose la gouttière de la coquille ;
//! - `Embedded` : montée dans le cadre d'un hôte (Octave, administration) — hauteur naturelle,
//!   aucune marge, aucun défilement : l'hôte s'en charge ;
//! - `Sheet` : dans la modale du kit — elle défile dans la hauteur de la fenêtre ; la marge est
//!   celle du volet (un en-tête à fond d'image touche les bords de la feuille).
use gpui::{Context, Entity, IntoElement, Render, ScrollHandle, WeakEntity, Window, div, point, prelude::*, px};
use tentacle_gpui_kit::{bench, page, theme};

use crate::ask::ViewAddress;
use crate::pane::{Pane, PaneKind};

/// Au-delà, la plus ancienne page empilée cède (le moteur surveille huit vues au plus).
const MAX_STACKED: usize = 3;
/// La gouttière d'une page d'extension : `md:px-8` de la référence (32), pas celle des rangées de l'app.
const PAGE_GUTTER: gpui::Pixels = px(32.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackKind {
    Page,
    Embedded,
    Sheet,
}

pub struct ViewStack {
    kind: StackKind,
    panes: Vec<Entity<Pane>>,
    scroll: ScrollHandle,
}

impl ViewStack {
    pub fn new(
        address: ViewAddress,
        kind: StackKind,
        opener: Option<WeakEntity<Pane>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let me = cx.weak_entity();
        let root_kind = if kind == StackKind::Sheet {
            PaneKind::Sheet
        } else {
            PaneKind::Page
        };
        let root = cx.new(|cx| Pane::new(address, root_kind, me, opener, cx));
        Self {
            kind,
            panes: vec![root],
            // La page de la coquille partage SA poignée de défilement (la barre du haut en tire son assise).
            scroll: if kind == StackKind::Page {
                page::scroll(cx)
            } else {
                ScrollHandle::new()
            },
        }
    }

    /// Une pile FIGÉE sur une vue donnée, sans moteur (la galerie des exemples).
    pub fn fixed(
        address: ViewAddress,
        doc: std::rc::Rc<tentacle_client::ViewDocument>,
        cx: &mut Context<Self>,
    ) -> Self {
        let me = cx.weak_entity();
        let root = cx.new(|cx| Pane::fixed(address, doc, me, cx));
        Self {
            kind: StackKind::Embedded,
            panes: vec![root],
            scroll: ScrollHandle::new(),
        }
    }

    /// Empile une page (geste `view` en page) ; `from` : le volet dont le geste l'ouvre.
    pub fn push(&mut self, address: ViewAddress, from: WeakEntity<Pane>, cx: &mut Context<Self>) {
        if self.panes.len() > MAX_STACKED {
            self.panes.remove(1);
        }
        let me = cx.weak_entity();
        let pane = cx.new(|cx| Pane::new(address, PaneKind::Stacked, me, Some(from), cx));
        self.panes.push(pane);
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        cx.notify();
    }

    /// Dépile la page du dessus ; faux s'il n'y a que le volet de l'entrée.
    pub fn pop(&mut self, cx: &mut Context<Self>) -> bool {
        if self.panes.len() < 2 {
            return false;
        }
        self.panes.pop();
        cx.notify();
        true
    }

    /// La pile vit-elle dans une feuille ? (Ses volets ont la croix ; une feuille ouverte depuis
    /// elle s'y empile au lieu d'en couvrir une autre.)
    pub fn is_sheet(&self) -> bool {
        self.kind == StackKind::Sheet
    }
}

impl Render for ViewStack {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Seul le volet du dessus est dessiné ; ceux du dessous gardent leur état.
        let top = self.panes.last().cloned();
        match self.kind {
            StackKind::Embedded => div().w_full().children(top).into_any_element(),
            StackKind::Page => {
                // Une barre d'onglets ACCROCHÉE (`tabs.sticky`) passée sous la barre du haut : redessinée
                // ici, par-dessus le défilement, sur le fond de la page (`sticky top-0 bg-surface-0`).
                let pinned = top
                    .as_ref()
                    .and_then(|pane| pane.update(cx, |pane, cx| pane.pinned_tabs(cx)));
                let scroll = div()
                    .id("ext-page-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .w_full()
                            .pt(theme::TOPNAV_HEIGHT + px(28.0))
                            .px(PAGE_GUTTER)
                            .pb(px(72.0))
                            .children(top),
                    );
                div()
                    .size_full()
                    .relative()
                    .child(scroll)
                    .children(pinned.map(|bar| {
                        // Opaque de la fenêtre jusqu'au filet des onglets : rien ne transparaît entre la
                        // barre du haut et eux (la référence est une page sous la barre).
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .pt(theme::TOPNAV_HEIGHT)
                            .px(PAGE_GUTTER)
                            .bg(theme::palette().surface_0)
                            .child(bar)
                    }))
                    .into_any_element()
            }
            StackKind::Sheet => {
                // La feuille défile en elle-même, dans la hauteur de la fenêtre (64 de marge).
                let room = (window.viewport_size().height - px(64.0)).max(px(240.0));
                div()
                    .id("ext-sheet-scroll")
                    .w_full()
                    .max_h(room)
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(bench::probe("ext.sheet"))
                    .child(div().w_full().children(top))
                    .into_any_element()
            }
        }
    }
}
