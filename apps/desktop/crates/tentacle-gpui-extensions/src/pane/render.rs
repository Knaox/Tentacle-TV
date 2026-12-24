//! Le RENDU d'un volet : ses trois états (pas encore là, refusé, la vue), son en-tête (titre,
//! sous-titre, barre d'outils de la vue), puis ses nœuds. Hauteur naturelle, aucune marge
//! extérieure, aucun défilement à lui : c'est l'hôte (la page, la feuille, Octave, l'administration)
//! qui pose la gouttière et qui défile.
use gpui::{AnyElement, Context, Div, IntoElement, Render, Window, div, prelude::*, px};
use tentacle_client::{ViewDocument, ViewNode};
use tentacle_gpui_kit::cards::markers::ON_MEDIA_PILL;
use tentacle_gpui_kit::components::{Button, ButtonVariant, IconButton, TitleSize, modal, round_back, skeleton, title};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon, page, t};

use super::life::SKELETON_AFTER;
use super::{Pane, PaneKind};
use crate::ask;
use crate::parts::spinner;

impl Pane {
    /// La vue ne s'est pas lue : la cause en mots, et « Réessayer ».
    fn failed_view(&self, code: &str, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        div()
            .w_full()
            .py(px(64.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.0))
            .children(bench::probe("ext.failed"))
            .child(
                div()
                    .text_size(px(15.0))
                    .text_color(p.text_secondary)
                    .child(ask::refusal_text(code)),
            )
            .child(
                Button::new("ext-retry", t!("extensionViews:retry"))
                    .variant(ButtonVariant::Soft)
                    .on_click(cx.listener(|pane, _, _, cx| pane.retry(cx))),
            )
    }

    /// Le squelette à la forme d'une page : un titre, une ligne, des onglets, une rangée d'affiches.
    fn skeleton_view(&self) -> Div {
        let block = |id: &'static str, width: f32, height: f32, radius| skeleton(id, px(width), px(height), radius);
        let mut posters = div().flex().gap(px(12.0)).overflow_hidden();
        for index in 0..7_usize {
            posters = posters.child(skeleton(
                ("ext-sk-poster", index),
                px(168.0),
                px(252.0),
                theme::RADIUS_LG,
            ));
        }
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(block("ext-sk-title", 340.0, 70.0, theme::RADIUS_MD))
            .child(block("ext-sk-line", 420.0, 16.0, theme::RADIUS_SM))
            .child(block("ext-sk-tabs", 480.0, 40.0, theme::RADIUS_PILL))
            .child(posters)
    }

    /// L'en-tête : le Retour d'une page empilée, le titre à l'affiche et sa phrase, la barre d'outils à
    /// droite, au pied.
    fn header(&mut self, doc: &ViewDocument, window: &Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let page = self.kind == PaneKind::Page;
        let room = page::width(window) - page::PAD_LEFT - page::PAD_RIGHT;
        let words = if page {
            // Montée chez un hôte (l'administration), la page est moins large que la sienne.
            let embedded = self.stack.upgrade().is_some_and(|stack| stack.read(cx).is_embedded());
            let width = if embedded { room - EMBEDDED } else { room };
            title(doc.title.clone(), TitleSize::D1)
                .max_width(width.max(px(320.0)))
                .lines(2)
        } else {
            title(doc.title.clone(), TitleSize::D2).max_width(px(560.0)).lines(2)
        }
        .color(p.text_primary);
        let busy = (self.is_busy() || self.stale).then(|| {
            div()
                .child(spinner("ext-busy", 16.0, p.text_tertiary))
                .children(bench::probe("ext.busy"))
        });
        let mut text = div()
            .min_w(px(280.0))
            .flex_1()
            .child(div().flex().items_end().gap(px(14.0)).child(words).children(busy));
        if let Some(subtitle) = &doc.subtitle {
            text = text.child(
                div()
                    .mt(px(if page { 12.0 } else { 6.0 }))
                    .max_w(px(672.0))
                    .text_size(px(if page { 16.0 } else { 14.0 }))
                    .line_height(px(if page { 24.0 } else { 20.0 }))
                    .text_color(p.text_secondary)
                    .child(subtitle.clone()),
            );
        }
        let mut row = div().w_full().flex().gap(px(14.0));
        row = if page {
            row.flex_wrap().items_end()
        } else {
            row.items_start()
        };
        if self.kind == PaneKind::Stacked {
            row = row.child(round_back("ext-back", false).on_click(cx.listener(|pane, _, _, cx| pane.close(cx))));
        }
        row = row.child(text);
        if !doc.toolbar.is_empty() {
            let mut tools = div().flex_none().flex().flex_wrap().items_center().gap(px(8.0));
            for action in &doc.toolbar {
                tools = tools.child(self.action_button(action, "toolbar", cx));
            }
            row = row.child(tools);
        }
        if self.in_sheet(cx) {
            // La croix ferme la FEUILLE, quel que soit le volet montré dedans.
            row = row.child(IconButton::new("ext-sheet-close", Icon::X).on_click(|_, _, cx| modal::close(cx)));
        }
        row
    }
}

/// Ce que l'administration garde pour son sommaire, à gauche d'une page d'extension.
const EMBEDDED: gpui::Pixels = px(254.0);

/// La marge d'une feuille.
const SHEET_PAD: f32 = 24.0;

impl Pane {
    /// Les commandes d'une feuille PLEIN CADRE, posées sur l'image : la croix à droite, le Retour
    /// d'une page empilée à gauche (blanc et encre constants : c'est l'image qui commande).
    fn hero_controls(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let round = |id: &'static str, glyph: Icon| {
            div()
                .id(id)
                .absolute()
                .top(px(16.0))
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(ON_MEDIA_PILL)
                .cursor_pointer()
                .hover(|style| style.bg(theme::hex_alpha(0x0B0B0C, 0.9)))
                .child(icon(glyph, px(18.0), theme::hex(0xFFFFFF)))
        };
        let mut controls = vec![
            round("ext-sheet-close", Icon::X)
                .right(px(16.0))
                .on_click(|_, _, cx| modal::close(cx))
                .into_any_element(),
        ];
        if self.kind == PaneKind::Stacked {
            controls.push(
                div()
                    .absolute()
                    .top(px(16.0))
                    .left(px(16.0))
                    .child(round_back("ext-back", true).on_click(cx.listener(|pane, _, _, cx| pane.close(cx))))
                    .into_any_element(),
            );
        }
        controls
    }
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _clock = crate::trace::DrawClock::start("draw.pane", &self.address.path);
        let Some(doc) = self.doc.clone() else {
            let waiting: AnyElement = match self.failed.clone() {
                Some(code) => self.failed_view(&code, cx).into_any_element(),
                None if self.born.elapsed() < SKELETON_AFTER => div().w_full().into_any_element(),
                None => self.skeleton_view().into_any_element(),
            };
            return waiting;
        };
        let stamp = std::rc::Rc::as_ptr(&doc) as usize;
        if self.drawn != stamp {
            self.drawn = stamp;
            crate::trace::mark("render", &self.address.path, "");
        }
        let in_sheet = self.in_sheet(cx);
        // Une feuille dont la vue S'OUVRE sur un en-tête à fond d'image (la fiche d'un titre) : il
        // touche les bords de la feuille, porte la croix, et dit le titre — l'en-tête du volet se tait.
        let hero = in_sheet
            && doc.toolbar.is_empty()
            && matches!(doc.body.first(), Some(ViewNode::Header { backdrop: Some(_), .. }));
        self.ui.hero = hero;
        // La barre accrochée se redit à chaque rendu (une relecture peut l'avoir retirée).
        self.ui.sticky = None;
        let mut body = self.nodes(&doc.body, "n", window, cx);
        self.arm_progress(cx);
        let root = div()
            .w_full()
            .flex()
            .flex_col()
            .text_color(theme::palette().text_primary)
            .children(bench::probe("ext.page"));
        if hero {
            let banner = body.remove(0);
            return root
                .child(div().relative().w_full().child(banner).children(self.hero_controls(cx)))
                .child(
                    div()
                        .w_full()
                        .p(px(SHEET_PAD))
                        .flex()
                        .flex_col()
                        .gap(px(24.0))
                        .children(body),
                )
                .into_any_element();
        }
        // Montée chez un hôte et ouverte sur son en-tête : c'est lui qui dit le titre (CEF : la page
        // d'administration d'une extension n'a que l'en-tête de l'extension).
        let titled = self.kind == PaneKind::Page
            && doc.toolbar.is_empty()
            && matches!(doc.body.first(), Some(ViewNode::Header { .. }))
            && self.stack.upgrade().is_some_and(|stack| stack.read(cx).is_embedded());
        let header = (!titled).then(|| self.header(&doc, window, cx));
        let busy = titled && (self.is_busy() || self.stale);
        // L'en-tête d'un HUB (une page qui porte une barre d'onglets accrochée, `HubHeader.tsx`) : 16
        // de l'en-tête au premier nœud (`mt-4` de la recherche) et du dernier nœud aux onglets
        // (`pb-4`) — 24 partout ailleurs.
        let tighten = hub_tabs_at(&doc.body, self.kind == PaneKind::Page);
        let body = body.into_iter().enumerate().map(|(index, element)| match tighten {
            Some(tabs) if index == 0 || index == tabs => div().w_full().mt(px(-8.0)).child(element).into_any_element(),
            _ => element,
        });
        root.gap(px(24.0))
            .when(in_sheet, |root| root.p(px(SHEET_PAD)))
            .children(header)
            .when(busy, |root| root.children(bench::probe("ext.busy")))
            .children(body)
            .into_any_element()
    }
}

/// La place de la barre d'onglets ACCROCHÉE d'une page (le hub), si elle suit l'en-tête de près :
/// seuls des nœuds simples la précèdent (un élément par nœud), au plus deux. PUR, testé.
fn hub_tabs_at(body: &[ViewNode], page: bool) -> Option<usize> {
    if !page {
        return None;
    }
    let at = body.iter().position(|node| {
        matches!(node, ViewNode::Tabs { sticky: true, style, .. } if *style == tentacle_client::ViewTabsStyle::Tabs)
    })?;
    // La recherche du hub est un nœud `filters` (sa barre) ; un texte peut la précéder.
    let simple = body[..at]
        .iter()
        .all(|node| matches!(node, ViewNode::Filters { .. } | ViewNode::Text { .. }));
    (at <= 2 && simple).then_some(at)
}

#[cfg(test)]
mod tests {
    use super::hub_tabs_at;
    use tentacle_client::{ViewAlign, ViewNode, ViewTabsStyle};

    fn tabs(sticky: bool) -> ViewNode {
        ViewNode::Tabs {
            param: "tab".into(),
            style: ViewTabsStyle::Tabs,
            selected: None,
            tabs: Vec::new(),
            sticky,
            align: ViewAlign::Start,
        }
    }

    #[test]
    fn seul_un_hub_resserre_son_en_tete() {
        assert_eq!(hub_tabs_at(&[tabs(true)], true), Some(0));
        assert_eq!(hub_tabs_at(&[tabs(true)], false), None);
        assert_eq!(hub_tabs_at(&[tabs(false)], true), None);
        assert_eq!(hub_tabs_at(&[ViewNode::Divider, tabs(true)], true), None);
    }
}
