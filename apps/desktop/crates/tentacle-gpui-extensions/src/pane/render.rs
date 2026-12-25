//! Le RENDU d'un volet : ses trois états (pas encore là, refusé, la vue), sa tête (`head.rs`), sa scène s'il s'ouvre
//! sur une image, puis ses nœuds. Une page de la coquille pose ses gouttières (`place.rs`) ; montée chez un hôte
//! (Octave, l'administration) ou dans une feuille, elle a sa hauteur naturelle et n'en a aucune.
use gpui::{AnyElement, Context, Div, IntoElement, Render, Rgba, Window, div, prelude::*, px};
use tentacle_client::{ViewDocument, ViewImage, ViewNode};
use tentacle_gpui_kit::cards::markers::ON_MEDIA_PILL;
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal, round_back, skeleton};
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::paint::shore;
use tentacle_gpui_kit::theme::{self, Scope};
use tentacle_gpui_kit::{Icon, bench, comeback, icon, motion, page, t};

use super::head::{Lead, lead_of};
use super::life::SKELETON_AFTER;
use super::place::framed;
use super::seeded::ARRIVAL;
use super::{Pane, PaneKind};
use crate::ask;

/// La marge d'une feuille.
pub(super) const SHEET_PAD: f32 = 28.0;
/// Le pied d'une page.
const FOOT: f32 = 72.0;

/// L'image de l'en-tête sur lequel une vue s'ouvre.
pub(super) fn opening(doc: &ViewDocument) -> Option<&ViewImage> {
    match doc.body.first() {
        Some(ViewNode::Header { backdrop, .. }) => backdrop.as_ref(),
        _ => None,
    }
}

impl Pane {
    /// La vue ne s'est pas lue : la cause en mots, et « Réessayer ».
    pub(super) fn failed_view(&self, code: &str, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        div()
            .w_full()
            .py(px(120.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(18.0))
            .children(bench::probe("ext.failed"))
            .child(
                div()
                    .text_size(px(16.0))
                    .text_color(p.text_secondary)
                    .child(ask::refusal_text(code)),
            )
            .child(
                Button::new("ext-retry", t!("extensionViews:retry"))
                    .variant(ButtonVariant::Soft)
                    .on_click(cx.listener(|pane, _, _, cx| pane.retry(cx))),
            )
    }

    /// Le squelette à la forme d'une page : un nom, ses onglets, une rangée d'affiches.
    fn skeleton_view(&self) -> Div {
        let mut posters = div().flex().gap(px(14.0)).overflow_hidden();
        for index in 0..7_usize {
            posters = posters.child(skeleton(
                ("ext-sk-poster", index),
                px(190.0),
                px(285.0),
                theme::RADIUS_LG,
            ));
        }
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(26.0))
            .child(skeleton("ext-sk-title", px(320.0), px(78.0), theme::RADIUS_LG))
            .child(skeleton("ext-sk-tabs", px(480.0), px(36.0), theme::RADIUS_PILL))
            .child(posters)
    }

    /// Les commandes d'une feuille PLEIN CADRE, posées sur l'image : la croix à droite, le Retour
    /// d'une page empilée à gauche (blanc et encre constants : c'est l'image qui commande).
    fn hero_controls(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut controls = vec![
            div()
                .id("ext-sheet-close")
                .absolute()
                .top(px(18.0))
                .right(px(18.0))
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(ON_MEDIA_PILL)
                .cursor_pointer()
                .hover(|style| style.bg(theme::hex_alpha(0x0B0B0C, 0.9)))
                .child(icon(Icon::X, px(18.0), theme::hex(0xFFFFFF)))
                .on_click(|_, _, cx| modal::close(cx))
                .into_any_element(),
        ];
        if self.kind == PaneKind::Stacked {
            controls.push(
                div()
                    .absolute()
                    .top(px(18.0))
                    .left(px(18.0))
                    .child(round_back("ext-back", true).on_click(cx.listener(|pane, _, _, cx| pane.close(cx))))
                    .into_any_element(),
            );
        }
        controls
    }

    /// Le fond d'une feuille plein cadre, aux couleurs de son image. La feuille le pose SOUS ce qui défile : ses coins
    /// restent ronds en bas, où que l'on soit dans la fiche.
    pub(crate) fn sheet_ground(&mut self, cx: &mut Context<Self>) -> Option<Rgba> {
        let doc = self.shown_doc().filter(|doc| doc.toolbar.is_empty())?;
        let film = self.hero_skin(opening(&doc)?, cx);
        let ground = || theme::palette().surface_0;
        Some(film.map_or_else(ground, |skin| theme::in_scope(Scope::Film(skin), ground)))
    }

    /// Une feuille dont la vue s'ouvre sur un en-tête à fond d'image (la fiche d'un titre) : l'image touche ses
    /// bords et porte la croix, et toute la feuille prend les couleurs de cette image.
    fn hero_sheet(&mut self, doc: &ViewDocument, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let film = opening(doc).and_then(|image| self.hero_skin(image, cx));
        // Semée, elle a déjà sa hauteur : la vue qui arrive ne la fait ni grandir ni se recentrer.
        let waits = self.is_seeded();
        let room = waits.then(|| crate::sheet::sheet_room(window, cx));
        let build = |pane: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            let p = theme::palette();
            let mut body = pane.nodes(&doc.body, "n", 0, window, cx);
            let banner = body.remove(0);
            let rest = div()
                .w_full()
                .px(px(SHEET_PAD))
                .pt(px(8.0))
                .pb(px(SHEET_PAD))
                .flex()
                .flex_col()
                .gap(px(28.0))
                .children(body)
                .children(waits.then(|| pane.seeded_body(cx)));
            // Ce qui prend la place de l'attente vient en fondu, là où il restera.
            let rest = if pane.ui.sown && !waits {
                motion::fade_in("ext-sheet-rest", rest, ARRIVAL).into_any_element()
            } else {
                rest.into_any_element()
            };
            div()
                .w_full()
                .when_some(room, |sheet, room| sheet.min_h(room))
                .flex()
                .flex_col()
                .text_color(p.text_primary)
                .children(bench::probe(if waits { "ext.seed" } else { "ext.page" }))
                .child(div().relative().w_full().child(banner).children(pane.hero_controls(cx)))
                .child(rest)
        };
        match film {
            Some(skin) => theme::scoped(Scope::Film(skin), || build(self, window, cx)).into_any_element(),
            None => build(self, window, cx).into_any_element(),
        }
    }

    /// Une page de la coquille : sa scène d'un bord à l'autre si elle s'ouvre sur une image, sinon son nom en géant.
    fn shell_page(&mut self, doc: &ViewDocument, window: &mut Window, cx: &mut Context<Self>) -> Div {
        comeback::name(doc.title.clone(), cx);
        let gutters = self.gutters(cx);
        let lead = lead_of(&doc.body);
        let first = lead.map_or(0, |lead| lead.tabs + 1);
        let root = div()
            .w_full()
            .flex()
            .flex_col()
            .text_color(theme::palette().text_primary)
            .children(bench::probe("ext.page"));
        let scene = self.scene_of(doc, lead, first, window, cx);
        let (opening, from) = match scene {
            Some(scene) => (scene, first + 1),
            None => {
                self.ui.scene_height = px(0.0);
                let mut opening = framed(gutters)
                    .pt(page::TOP)
                    .flex()
                    .flex_col()
                    .gap(px(24.0))
                    .child(self.head(doc, lead, false, window, cx));
                if let Some(lead) = lead {
                    opening = opening.child(self.lead_tabs(doc, lead, window, cx));
                }
                (opening.into_any_element(), first)
            }
        };
        page::scene_height(self.ui.scene_height.max(px(1.0)), cx);
        // La scène se fond dans l'aplat ; sans elle, la page garde ses lumières.
        let backdrop = if self.ui.scene_height > px(0.0) {
            Backdrop::Plain
        } else {
            Backdrop::Ours
        };
        ambient::set_backdrop(backdrop, cx);
        let body = self.nodes(&doc.body, "n", from, window, cx);
        let width = doc.width.map(|_| self.content_width(doc, window));
        let shore = Some(())
            .filter(|()| self.ui.scene_height > px(0.0))
            .and_then(|()| shore::below(window));
        root.child(opening).children(shore).child(
            framed(gutters)
                .pt(px(if self.ui.scene_height > px(0.0) { 34.0 } else { 26.0 }))
                .pb(px(FOOT))
                .child(
                    div()
                        .w_full()
                        .when_some(width, |body, width| body.max_w(width))
                        .flex()
                        .flex_col()
                        .gap(px(24.0))
                        .children(body),
                ),
        )
    }

    /// La page d'un hôte, ou le corps d'une feuille ordinaire.
    fn plain(&mut self, doc: &ViewDocument, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let in_sheet = self.in_sheet(cx);
        // Montée chez un hôte et ouverte sur son en-tête : c'est lui qui dit le titre.
        let titled = self.kind == PaneKind::Page
            && doc.toolbar.is_empty()
            && matches!(doc.body.first(), Some(ViewNode::Header { .. }))
            && self.stack.upgrade().is_some_and(|stack| stack.read(cx).is_embedded());
        // Un emplacement hors des pages : la page qui le porte a son propre titre.
        let slot = self.kind == PaneKind::Slot;
        let head = (!titled && !slot).then(|| self.head(doc, None::<Lead>, false, window, cx));
        let busy = titled && (self.is_busy() || self.stale);
        let body = self.nodes(&doc.body, "n", 0, window, cx);
        div()
            .w_full()
            .flex()
            .flex_col()
            .text_color(theme::palette().text_primary)
            .children(bench::probe("ext.page"))
            .gap(px(if slot { 40.0 } else { 24.0 }))
            .when(in_sheet, |root| root.p(px(SHEET_PAD)))
            .children(head)
            .when(busy, |root| root.children(bench::probe("ext.busy")))
            .children(body)
    }
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _clock = crate::trace::DrawClock::start("draw.pane", &self.address.path);
        let shell = self.is_page(cx);
        let Some(doc) = self.shown_doc() else {
            let in_sheet = self.in_sheet(cx);
            let waiting: AnyElement = match self.failed.clone() {
                Some(code) => self.failed_view(&code, cx).into_any_element(),
                None if self.born.elapsed() < SKELETON_AFTER => div().w_full().into_any_element(),
                None if in_sheet => return self.sheet_skeleton(window, cx),
                None => self.skeleton_view().into_any_element(),
            };
            let top = if shell { page::TOP } else { px(0.0) };
            return framed(self.gutters(cx)).pt(top).child(waiting).into_any_element();
        };
        let stamp = std::rc::Rc::as_ptr(&doc) as usize;
        if self.drawn != stamp {
            self.drawn = stamp;
            let what = if self.is_seeded() { "graine" } else { "" };
            crate::trace::mark("render", &self.address.path, what);
        }
        let hero = self.in_sheet(cx) && doc.toolbar.is_empty() && opening(&doc).is_some();
        self.ui.hero = hero;
        if self.doc.is_some() && !hero {
            // La vue n'a pas la forme attendue : rien de la carte ne reste dessous.
            self.seed = None;
        }
        self.ui.film = None;
        (self.ui.skipped, self.ui.after_skip) = (false, false);
        // La barre accrochée se redit à chaque rendu (une relecture peut l'avoir retirée).
        self.ui.sticky = None;
        let root = if hero {
            self.hero_sheet(&doc, window, cx)
        } else if shell {
            self.shell_page(&doc, window, cx).into_any_element()
        } else {
            self.plain(&doc, window, cx).into_any_element()
        };
        if shell {
            self.light(cx);
        }
        self.arm_progress(cx);
        self.arm_skins(cx);
        root
    }
}
