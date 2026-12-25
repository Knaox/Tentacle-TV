//! La PILE d'une page d'extension : le volet de l'entrée, puis les pages qu'un geste `view` empile.
//! Trois cadres :
//!
//! - `Page` : une page de la coquille comme les autres. Elle va d'un bord à l'autre et défile par la poignée de la
//!   page (sa hauteur est rendue au retour) ; une page empilée y est une VRAIE adresse (`address.rs`) : le bouton de
//!   retour, Échap, la souris et le glissé à deux doigts la quittent comme n'importe quelle page ;
//! - `Embedded` : montée dans le cadre d'un hôte (Octave, administration) — hauteur naturelle,
//!   aucune marge, aucun défilement : l'hôte s'en charge ;
//! - `Sheet` : dans la modale du kit — elle défile dans la hauteur de la fenêtre ; la marge est
//!   celle du volet (un en-tête à fond d'image touche les bords de la feuille).
use gpui::{Context, Entity, IntoElement, Render, ScrollHandle, WeakEntity, Window, div, point, prelude::*, px};
use tentacle_gpui_kit::carry::carry_whole;
use tentacle_gpui_kit::components::{self, modal};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::{Grade, crown};
use tentacle_gpui_kit::{bench, motion, page, route, theme};

use crate::ask::ViewAddress;
use crate::pane::{Pane, PaneKind};
use crate::seed::Seed;

/// Au-delà, la plus ancienne page empilée cède (le moteur surveille huit vues au plus).
const MAX_STACKED: usize = 3;
/// La barre d'onglets accrochée : à la hauteur du bouton de retour.
pub(crate) const PINNED_TOP: f32 = 14.0;
/// Elle vient en fondu.
const PINNED_IN: std::time::Duration = std::time::Duration::from_millis(140);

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
    /// Un emplacement hors des pages : sa vue a-t-elle quelque chose à montrer ?
    says: bool,
    _watch: Option<gpui::Subscription>,
}

impl ViewStack {
    /// Une page de la coquille ; `scroll` : la poignée de la page, prise à sa naissance ; `stacked` : c'est une page
    /// qu'un geste a ouverte, pas celle de l'entrée.
    pub fn page(address: ViewAddress, stacked: bool, scroll: ScrollHandle, cx: &mut Context<Self>) -> Self {
        // Ses onglets accrochés passent sur le bandeau d'une page défilée.
        crown::claim(cx);
        let root = if stacked { PaneKind::Stacked } else { PaneKind::Page };
        Self::build(address, StackKind::Page, root, scroll, (None, None), cx)
    }

    pub fn new(address: ViewAddress, kind: StackKind, cx: &mut Context<Self>) -> Self {
        Self::build(address, kind, PaneKind::Page, ScrollHandle::new(), (None, None), cx)
    }

    /// Une feuille ; `opener` : le volet dont un geste l'ouvre, `seed` : ce qu'il sait déjà de ce qu'elle montrera.
    pub fn sheet(
        address: ViewAddress,
        opener: Option<WeakEntity<Pane>>,
        seed: Option<Seed>,
        cx: &mut Context<Self>,
    ) -> Self {
        let (kind, root) = (StackKind::Sheet, PaneKind::Sheet);
        Self::build(address, kind, root, ScrollHandle::new(), (opener, seed), cx)
    }

    fn build(
        address: ViewAddress,
        kind: StackKind,
        root: PaneKind,
        scroll: ScrollHandle,
        (opener, seed): (Option<WeakEntity<Pane>>, Option<Seed>),
        cx: &mut Context<Self>,
    ) -> Self {
        let me = cx.weak_entity();
        let root = cx.new(|cx| Pane::new(address, root, me, opener, seed, cx));
        Self {
            kind,
            panes: vec![root],
            scroll,
            says: false,
            _watch: None,
        }
    }

    /// Une vue posée hors des pages de son extension (`slots.rs`) : sans titre, sans place tant qu'elle ne dit rien.
    pub fn slot(address: ViewAddress, cx: &mut Context<Self>) -> Self {
        let kind = StackKind::Embedded;
        let mut stack = Self::build(address, kind, PaneKind::Slot, ScrollHandle::new(), (None, None), cx);
        let root = stack.panes[0].clone();
        stack.says = root.read(cx).doc.is_some();
        stack._watch = Some(cx.observe(&root, |stack, root, cx| {
            let says = root.read(cx).doc.is_some();
            if says != stack.says {
                stack.says = says;
                cx.notify();
            }
        }));
        stack
    }

    /// La vue a-t-elle quelque chose à montrer ?
    pub fn has_view(&self) -> bool {
        self.says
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
            says: true,
            _watch: None,
        }
    }

    /// La même, en page de la coquille (la galerie des exemples).
    pub fn fixed_page(
        address: ViewAddress,
        doc: std::rc::Rc<tentacle_client::ViewDocument>,
        scroll: ScrollHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        crown::claim(cx);
        Self {
            kind: StackKind::Page,
            scroll,
            ..Self::fixed(address, doc, cx)
        }
    }

    /// Empile une page (geste `view` en page) ; `from` : le volet dont le geste l'ouvre.
    pub fn push(&mut self, address: ViewAddress, from: WeakEntity<Pane>, seed: Option<Seed>, cx: &mut Context<Self>) {
        if self.kind == StackKind::Page {
            return crate::address::go(&address, cx);
        }
        if self.panes.len() > MAX_STACKED {
            self.panes.remove(1);
        }
        let me = cx.weak_entity();
        let pane = cx.new(|cx| Pane::new(address, PaneKind::Stacked, me, Some(from), seed, cx));
        self.panes.push(pane);
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        cx.notify();
    }

    /// Dépile la page du dessus ; faux s'il n'y a que le volet de l'entrée.
    pub fn pop(&mut self, cx: &mut Context<Self>) -> bool {
        if self.kind == StackKind::Page {
            return route::back(cx);
        }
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

    /// La pile est-elle une page de la coquille ?
    pub fn is_page(&self) -> bool {
        self.kind == StackKind::Page
    }

    /// Remonte en haut de la page (un autre onglet est une autre page).
    pub(crate) fn to_top(&self, cx: &mut Context<Self>) {
        if self.kind == StackKind::Page {
            self.scroll.set_offset(point(px(0.0), px(0.0)));
            cx.notify();
        }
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
                let scroll_top = -f32::from(self.scroll.offset().y);
                // Une barre d'onglets ACCROCHÉE (`tabs.sticky`) passée au bord : redessinée en haut de la page, sur sa
                // plaque — décidé au défilement de CETTE image.
                let pinned = top
                    .as_ref()
                    .and_then(|pane| pane.update(cx, |pane, cx| pane.pinned_tabs(scroll_top, cx)));
                let scroll = div()
                    .id("ext-page-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    // Portée d'un bloc : défiler la rejoue, sans la reconstruire.
                    .children(top.map(|top| carry_whole(top.into())));
                div()
                    .size_full()
                    .relative()
                    .child(scroll)
                    .child(crown::own())
                    .children(pinned.map(|bar| {
                        let place = div()
                            .absolute()
                            .top(px(PINNED_TOP))
                            .left(page::bleed())
                            .right(page::bleed_right())
                            .flex()
                            .justify_center()
                            .child(
                                glass::surface("ext.pinned-tabs", GlassSpec::surface().radius(24.0))
                                    // Occultante : un clic sur un onglet ne traverse pas jusqu'à la carte dessous.
                                    .occlude()
                                    .p(px(4.0))
                                    .plate(px(24.0), Grade::Deep)
                                    .shadow(theme::shadow_dropdown())
                                    .child(bar),
                            );
                        motion::fade_in("ext-pinned-tabs-in", place, PINNED_IN)
                    }))
                    .children(crate::trace::frame_end(frame))
                    .into_any_element()
            }
            StackKind::Sheet => {
                // La largeur que la vue du dessus demande (`width` du document), appliquée à la feuille.
                let width = top.as_ref().and_then(|pane| pane.read(cx).sheet_width(cx));
                if let Some(width) = width {
                    let me = cx.entity_id();
                    cx.defer(move |cx| modal::set_width(cx, me, crate::sheet::sheet_width(width)));
                }
                let room = crate::sheet::sheet_room(window, cx);
                let ground = (top.as_ref()).and_then(|pane| pane.update(cx, |pane, cx| pane.sheet_ground(cx)));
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
                    .children(ground.map(|ground| {
                        let ground = div().absolute().inset_0().bg(ground);
                        ground.rounded(crate::nodes::SHEET_RADIUS)
                    }))
                    .child(scroll)
                    .children(components::scroll_thumb(&self.scroll))
                    .into_any_element()
            }
        }
    }
}
