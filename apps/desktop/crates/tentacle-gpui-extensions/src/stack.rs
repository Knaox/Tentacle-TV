//! La PILE d'une page d'extension : le volet de l'entrée, puis les pages qu'un geste `view` empile
//! (Retour les dépile). La page de l'entrée reste VIVANTE sous les pages empilées : son état ne se
//! perd pas, et le moteur continue de la relire. Trois cadres :
//!
//! - `Page` : sous la barre de Tentacle — elle défile dans SON cadre, qui commence sous la barre
//!   (le cadre de la référence), pleine largeur, sa barre de défilement en surimpression ;
//! - `Embedded` : montée dans le cadre d'un hôte (Octave, administration) — hauteur naturelle,
//!   aucune marge, aucun défilement : l'hôte s'en charge ;
//! - `Sheet` : dans la modale du kit — elle défile dans la hauteur de la fenêtre ; la marge est
//!   celle du volet (un en-tête à fond d'image touche les bords de la feuille).
use gpui::{Context, Entity, IntoElement, Render, ScrollHandle, WeakEntity, Window, div, point, prelude::*, px};
use tentacle_gpui_kit::components::{self, modal};
use tentacle_gpui_kit::{bench, page, route, theme};

use crate::ask::ViewAddress;
use crate::pane::{Pane, PaneKind};

/// Au-delà, la plus ancienne page empilée cède (le moteur surveille huit vues au plus).
const MAX_STACKED: usize = 3;
/// La gouttière d'une page d'extension : `md:px-8` de la référence (32), pas celle des rangées de l'app.
const PAGE_GUTTER: gpui::Pixels = px(32.0);
/// Le haut du contenu, sous la barre : `pt-7` de l'en-tête du hub de la référence (28).
const PAGE_TOP: gpui::Pixels = px(28.0);

/// Le fond du cadre : le `--surface-0` d'ORIGINE (`tokens.css`) — le document de l'extension ne
/// reçoit pas la surcharge du verre (`paneShell.css` : l'encre `#07050c` sous le verre).
fn frame_ink() -> gpui::Rgba {
    theme::palette_of(theme::mode()).surface_0
}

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
        let scroll = ScrollHandle::new();
        // La page de la coquille défile dans SON cadre, comme celui de la référence : la coquille ne
        // lui réserve pas de gouttière, la barre du haut ne prend pas d'assise, et la barre de
        // défilement se pose en surimpression sur ce cadre (`page::own_scroll`).
        if kind == StackKind::Page {
            page::set_own_scroll(&scroll, cx);
        }
        Self {
            kind,
            panes: vec![root],
            scroll,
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
        // Le volet redécouvert se ré-abonne si sa surveillance s'est perdue pendant qu'il était caché.
        if let Some(top) = self.panes.last().cloned() {
            top.update(cx, |pane, cx| pane.resume_if_orphan(cx));
        }
        cx.notify();
        true
    }

    /// Le volet du dessus (celui qu'on voit).
    pub(crate) fn top_id(&self) -> Option<gpui::EntityId> {
        self.panes.last().map(Entity::entity_id)
    }

    /// La poignée du défilement de la pile (la barre accrochée s'y mesure).
    pub(crate) fn scroll_handle(&self) -> ScrollHandle {
        self.scroll.clone()
    }

    /// La pile vit-elle dans une feuille ? (Ses volets ont la croix ; une feuille ouverte depuis
    /// elle s'y empile au lieu d'en couvrir une autre.)
    pub fn is_sheet(&self) -> bool {
        self.kind == StackKind::Sheet
    }

    /// La pile est-elle montée dans le cadre d'un hôte (administration, Octave) ?
    pub fn is_embedded(&self) -> bool {
        self.kind == StackKind::Embedded
    }
}

impl Render for ViewStack {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _clock = crate::trace::DrawClock::start("draw.stack", "");
        let frame = crate::trace::frame_start();
        // Seul le volet du dessus est dessiné ; ceux du dessous gardent leur état.
        let top = self.panes.last().cloned();
        match self.kind {
            StackKind::Embedded => div().w_full().children(top).into_any_element(),
            StackKind::Page => {
                // Comme la référence (le cadre de l'extension sous `pt-[68px]`, qui défile en lui-même) :
                // la page défile dans une fenêtre qui COMMENCE sous la barre du haut — son contenu ne
                // passe jamais sous le verre de la barre (G-6 : ses onglets s'y mêlaient au texte de la
                // barre), et le fond d'ambiance reste derrière la barre.
                let scroll_top = -f32::from(self.scroll.offset().y);
                let hub = top.as_ref().is_some_and(|pane| pane.read(cx).is_hub());
                // Une barre d'onglets ACCROCHÉE (`tabs.sticky`) passée au bord : redessinée au bord haut
                // de la fenêtre, par-dessus le défilement, sur le fond de la page (`sticky top-0
                // bg-surface-0`) — décidé au défilement de CETTE image.
                let pinned = top
                    .as_ref()
                    .and_then(|pane| pane.update(cx, |pane, cx| pane.pinned_tabs(scroll_top, cx)));
                // La largeur que la vue demande (`width`) : une COLONNE centrée (« Mes ajouts en cours » de la
                // référence : `max-w-3xl px-6`, 768 moins deux gouttières de 24 — 720 mesurés), sinon toute la largeur.
                let column = match top
                    .as_ref()
                    .and_then(|pane| pane.read(cx).doc.as_ref().and_then(|doc| doc.width))
                {
                    Some(tentacle_client::ViewWidth::Medium) => Some(720.0),
                    Some(tentacle_client::ViewWidth::Narrow) => Some(512.0),
                    _ => None,
                };
                let body = div()
                    .w_full()
                    .when_some(column, |body, width| body.max_w(px(width)).mx_auto())
                    .children(top);
                let scroll = div()
                    .id("ext-page-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .pt(PAGE_TOP)
                            .px(PAGE_GUTTER)
                            .pb(px(72.0))
                            // Le halo de marque sous l'en-tête d'un hub (`HubHeader.tsx`), qui défile
                            // avec lui ; pleine largeur (un hub n'a pas de colonne).
                            .when(hub, |content| content.child(crate::pane::halo::layer()))
                            .child(body),
                    );
                div()
                    .size_full()
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .top(theme::TOPNAV_HEIGHT)
                            .left_0()
                            .right_0()
                            .bottom_0()
                            // Le cadre de la référence est OPAQUE : l'ambiance s'arrête à la barre du haut.
                            .bg(frame_ink())
                            .child(scroll)
                            .children(pinned.map(|bar| {
                                // OCCULTANTE (H-26) : sans elle, un clic sur un onglet accroché traversait la
                                // bande jusqu'à la carte défilée dessous, et ouvrait sa fiche.
                                div()
                                    .occlude()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .right_0()
                                    .px(PAGE_GUTTER)
                                    .bg(frame_ink())
                                    .border_b_1()
                                    .border_color(theme::palette().border_subtle)
                                    .child(bar)
                            }))
                            .children(crate::trace::frame_end(frame)),
                    )
                    .into_any_element()
            }
            StackKind::Sheet => {
                // La largeur que la vue du dessus demande (`width` du document), appliquée à la feuille.
                let width = top
                    .as_ref()
                    .and_then(|pane| pane.read(cx).doc.as_ref().map(|doc| doc.width));
                if let Some(width) = width {
                    let me = cx.entity_id();
                    cx.defer(move |cx| modal::set_width(cx, me, crate::sheet::sheet_width(width)));
                }
                // La feuille défile en elle-même. Sous la barre du haut (`modal::open_in_page`) : dans la
                // hauteur du cadre de la page, 40 de marge en haut et en bas (la fiche de la référence :
                // 145 → 860 dans 900) ; ailleurs, dans la fenêtre (64 de marge).
                let height = window.viewport_size().height;
                let room = if route::chrome(cx) == route::Chrome::Shell {
                    height - theme::BAND_HEIGHT - theme::TOPNAV_HEIGHT - px(80.0)
                } else {
                    height - px(64.0)
                };
                let room = room.max(px(240.0));
                let scroll = div()
                    .id("ext-sheet-scroll")
                    .w_full()
                    .max_h(room)
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(bench::probe("ext.sheet"))
                    .child(div().w_full().children(top));
                // Son pouce, toujours visible tant qu'il y a une suite (L-12) : redessiné à chaque défilement.
                div()
                    .relative()
                    .w_full()
                    .child(scroll)
                    .children(components::scroll_thumb(&self.scroll))
                    .into_any_element()
            }
        }
    }
}
