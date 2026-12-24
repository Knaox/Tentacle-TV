//! LE CORPS de « Pour vous » : la tête (la scène, ou le titre de la page), le temps qu'on a, le bandeau
//! d'état, les rangées, l'accroche d'Affiner au milieu d'elles, et « Vos acteurs ».
use std::rc::Rc;

use gpui::{AnyElement, Context, Div, Entity, Window, div, prelude::*, px};
use tentacle_client::RecoPageView;
use tentacle_gpui_kit::cards::CardShape;
use tentacle_gpui_kit::cards::sizes::CardSize;
use tentacle_gpui_kit::carry::carry_whole;
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::rail::{self, row_skeleton};
use tentacle_gpui_kit::theme;

use super::filters::RecoFiltersMenu;
use super::switch::{RecoSection, section_switch};
use super::{RecoPage, absent, rows, states, teaser};

/// Une page sans scène, après la colonne : « Pour vous · Affiner » en tête, les filtres en face.
pub(super) fn framed(filters: Option<Entity<RecoFiltersMenu>>) -> Div {
    div().pt(page::TOP).pl(page::bleed()).pr(page::bleed_right()).child(
        div()
            .pl(page::PAD_LEFT)
            .pr(page::PAD_RIGHT)
            .flex()
            .items_center()
            .justify_between()
            .child(section_switch(RecoSection::ForYou))
            .children(filters),
    )
}

impl RecoPage {
    pub(super) fn body(&mut self, view: &RecoPageView, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if let Some(screen) = states::full_screen(view, window) {
            no_scene(cx);
            // Sans recommandations, le temps qu'on a propose encore : il ne vit que de la bibliothèque.
            return framed(None)
                .pb(px(80.0))
                .child(screen)
                .child(div().pt(px(56.0)).child(carry_whole(self.time.clone().into())))
                .into_any_element();
        }
        let scene = self.scene(view, window, cx);
        // La scène se fond dans l'aplat ; sans elle, la page garde ses lumières.
        let head = match scene {
            Some(scene) => {
                ambient::set_backdrop(Backdrop::Plain, cx);
                div().child(scene)
            }
            None => {
                no_scene(cx);
                framed(Some(self.filters.clone())).child(states::compact_header(window))
            }
        };
        div()
            .min_h(page::height(window))
            .pb(px(80.0))
            .child(head)
            .child(
                div()
                    .pl(page::bleed())
                    .pr(page::bleed_right())
                    .pt(px(56.0))
                    // Deux blocs portés à part : régler son temps ne refait pas les rangées, la scène ni l'un ni l'autre.
                    .child(carry_whole(self.time.clone().into()))
                    .child(carry_whole(self.shelf.clone())),
            )
            .into_any_element()
    }

    /// Sous la scène et le temps : le bandeau d'état, les rangées, « Vos acteurs ».
    pub(super) fn below(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(view) = self.visit.current() else {
            return div().into_any_element();
        };
        let shelf = self.rows(&view, window, cx);
        div()
            .children(states::status_banner(&view, cx))
            .child(shelf)
            .children(self.actors_panel(&view, window, cx))
            .into_any_element()
    }

    fn rows(&mut self, view: &RecoPageView, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let page_width = f32::from(rail::page_width(window));
        let rows: Vec<_> = view
            .rows
            .iter()
            .filter(|row| row.for_you && !row.items.is_empty())
            .collect();
        if view.generating && rows.is_empty() {
            let waiting = (0..3).map(|index| {
                row_skeleton(
                    &format!("reco-{index}"),
                    CardShape::Poster,
                    CardSize::Medium,
                    page_width,
                )
            });
            return div().children(waiting).into_any_element();
        }
        let size = CardSize::from_density(&view.card_density);
        let width = rail::card_width(CardShape::Poster, size, window);
        // Les titres de la bibliothèque deviennent les cartes du kit (`cards.rs`).
        self.want_cards(&rows, cx);
        let page = cx.entity().downgrade();
        let dismiss: absent::Dismiss = Rc::new(move |key, cx| {
            let _ = page.update(cx, |page, cx| page.dismiss(key, cx));
        });
        // L'accroche « Affiner » après la rangée que le moteur désigne (`teaserAfter`).
        let teaser_after = view.teaser_after.map(|index| index as usize);
        let mut shelf = div();
        for (index, row) in rows.into_iter().enumerate() {
            let drawn = self.far.waits(&row.key, window, cx).unwrap_or_else(|| {
                let track = self.tracks.entry(row.key.clone()).or_default();
                let known = (&self.cards, self.dismissed.as_slice(), &dismiss);
                let row_view = rows::reco_row(row, width, track, known, window, cx);
                self.far.shown(&row.key, row_view)
            });
            shelf = shelf.child(drawn);
            if teaser_after == Some(index) {
                shelf = shelf.child(teaser::refine_teaser());
            }
        }
        shelf.into_any_element()
    }
}

/// Aucune image à la une : les couleurs du thème, et ses lumières.
pub(super) fn no_scene(cx: &mut Context<RecoPage>) {
    ambient::set_backdrop(Backdrop::Ours, cx);
    page::scene_height(px(0.0), cx);
    if page::speaks() {
        theme::film::clear(cx);
    }
}
