//! « POUR VOUS » (`/recommendations`) — `pages/Recommendations.tsx` + `RecoPageBody.tsx` : le
//! segment « Pour vous · Affiner », puis la page telle que le moteur la compose (`recoPageView`) :
//! « À la une ce soir » (D-17) ou l'en-tête compact, le bandeau d'état, les rangées ; et les
//! écrans entiers quand il n'y a rien à montrer (pas de clé TMDB, personnalisation coupée).
//! L'INSTANTANÉ : la page paraît dans l'image du clic (le segment, puis la réponse en cache du
//! moteur s'il en a une) ; le squelette n'a lieu qu'à la toute première visite.
mod absent;
mod actors;
mod cards;
mod cold;
mod filters;
mod maquette;
mod reason;
mod rows;
mod side;
mod spotlight;
mod states;
pub mod switch;
mod teaser;
mod visit;

use std::time::Duration;

use gpui::{AnyElement, Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window, div, prelude::*, px};
use tentacle_client::{
    CardModel, Client, DiscoveryAnswer, DiscoveryIntent, DiscoveryRecoAnswer, DiscoveryRecoIntent, RecoFeedbackAction,
    RecoPageView, RecoSpotlightItem, Refused,
};
use tentacle_gpui_kit::cards::CardShape;
use tentacle_gpui_kit::cards::sizes::{self, CardSize};
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::engine::{self, Loadable, QueryKey, Resource};
use tentacle_gpui_kit::rail::{self, row_skeleton};
use tentacle_gpui_kit::{components, i18n, page, session, theme};

use crate::home::hero::stage::{self, HeroStage, StageSlide};
pub(crate) use absent::{Dismiss, absent_card};
pub(crate) use cards::cards_by_ids;
pub(crate) use reason::reason_line;
pub(crate) use rows::{reco_card, row_title};
use switch::{RecoSection, section_switch};

/// La fraîcheur de la page (les recommandations bougent peu).
pub(crate) const FRESH: Duration = Duration::from_secs(60);

pub(crate) async fn reco_view(client: Client) -> Result<RecoPageView, Refused> {
    let intent = DiscoveryIntent::Reco(DiscoveryRecoIntent::RecoPageView {});
    match client.ask(intent).await? {
        DiscoveryAnswer::Reco(DiscoveryRecoAnswer::RecoPageView(view)) => Ok(view),
        _ => Err(Refused::internal()),
    }
}

/// La clé de cache de la page (l'accueil lit ses rangées reco dans la même réponse).
pub(crate) fn page_key() -> QueryKey {
    QueryKey::new("reco.page", &())
}

pub struct RecoPage {
    view: Resource<RecoPageView>,
    /// Le titre mis à la une par un clic dans « Ou bien » (sinon la une du moteur).
    picked: Option<String>,
    /// Les titres retirés ici (« Ne plus me proposer ») : ils partent TOUT DE SUITE.
    dismissed: Vec<String>,
    /// LA bannière de l'accueil (`home::hero::stage`), et la clé qu'elle montre.
    stage: Entity<HeroStage>,
    staged: Option<String>,
    /// La carte du titre à la une (ses faits, son résumé), par identifiant Jellyfin.
    card: Option<(String, CardModel)>,
    /// Les cartes du kit des titres de la bibliothèque, par identifiant ; ceux déjà demandés.
    cards: std::collections::HashMap<String, Entity<tentacle_gpui_kit::cards::TitleCard>>,
    asked: std::collections::HashSet<String>,
    /// « Filtres » (plateformes) : un choix fait relire la page (REC-11).
    filters: Entity<filters::RecoFiltersMenu>,
    /// La page de la visite et celle qui attend (`visit.rs`) ; le démarrage à froid (`cold`) ; « Vos acteurs ».
    visit: visit::Visit,
    cold: cold::Cold,
    actors: Option<(Entity<actors::ActorsPanel>, Subscription)>,
    scroll: ScrollHandle,
    pane: Pane,
    _session: Subscription,
    /// Les titres hors bibliothèque (état, survol) : chaque arrivée redessine la page.
    _titles: Subscription,
    _stage: Subscription,
    _filters: Subscription,
}

impl RecoPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let stage = cx.new(HeroStage::new);
        let filters = cx.new(filters::RecoFiltersMenu::new);
        Self {
            _filters: cx.subscribe(&filters, |page: &mut Self, _, _: &filters::FiltersChanged, cx| {
                engine::invalidate(cx, &page_key());
                page.view.reload(cx, |page| &mut page.view, reco_view);
            }),
            filters,
            visit: Default::default(),
            cold: Default::default(),
            actors: None,
            view: Resource::cached(cx, page_key(), FRESH, |page: &mut Self| &mut page.view, reco_view)
                .remembering(page_key()),
            picked: None,
            dismissed: Vec::new(),
            // Le décor bat pendant un travelling ou un fondu : la page se redessine avec lui.
            _stage: cx.observe(&stage, |_, _, cx| cx.notify()),
            stage,
            staged: None,
            card: None,
            cards: Default::default(),
            asked: Default::default(),
            scroll: page::scroll(cx),
            pane: Pane::vertical("reco-scroll", &page::scroll(cx), Self::content, cx),
            _titles: crate::titles::store::observe(cx),
            _session: session::observe(cx, |page, cx| {
                page.view.reload(cx, |page| &mut page.view, reco_view);
            }),
        }
    }

    /// « Ne plus me proposer » : le titre sort de la une aussitôt, le moteur le dit au serveur, la page se relit.
    fn dismiss(&mut self, key: String, cx: &mut Context<Self>) {
        self.dismissed.push(key.clone());
        if self.picked.as_deref() == Some(key.as_str()) {
            self.picked = None;
        }
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = DiscoveryIntent::Reco(DiscoveryRecoIntent::RecoFeedback {
                item_key: key,
                action: RecoFeedbackAction::Dismissed,
            });
            let _ = client.ask(intent).await;
            let _ = page.update(cx, |page, cx| {
                engine::invalidate(cx, &page_key());
                page.view.reload(cx, |page| &mut page.view, reco_view);
            });
        })
        .detach();
    }

    /// Le titre à la une passe au décor (fondu enchaîné) et sa carte se demande, une fois.
    fn stage_item(&mut self, item: &RecoSpotlightItem, cx: &mut Context<Self>) {
        if self.staged.as_deref() != Some(item.key.as_str()) {
            self.staged = Some(item.key.clone());
            let slide = StageSlide {
                key: item.key.clone(),
                image_url: item.backdrop_url.clone(),
                halo_url: item.halo_url.clone(),
            };
            self.stage.update(cx, |stage, cx| stage.show(slide, cx));
        }
        let Some(id) = item.jellyfin_item_id.clone() else {
            return;
        };
        if self.card.as_ref().is_some_and(|(known, _)| known == &id) {
            return;
        }
        // La une sans ses faits : la page quittée tient jusqu'à eux (`INSTANTANE.md`).
        let first = self.card.is_none().then(tentacle_gpui_kit::activity::first_load);
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let _first = first;
            if let Ok(card) = crate::ask::card_of(client, id.clone()).await {
                let _ = page.update(cx, |page, cx| {
                    page.card = Some((id, card));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// La une et « Ou bien » ; rien quand le moteur n'a rien de personnel à mettre en avant.
    fn spotlight(
        &mut self,
        view: &RecoPageView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let served = view.spotlight.clone().or_else(|| maquette::spotlight(view))?;
        let choices: Vec<_> = served
            .choices
            .into_iter()
            .filter(|choice| !self.dismissed.contains(&choice.key))
            .collect();
        let item = self
            .picked
            .as_ref()
            .and_then(|key| choices.iter().find(|choice| &choice.key == key))
            .or_else(|| choices.first())?
            .clone();
        self.stage_item(&item, cx);
        let frame = stage::frame_size(window);
        let viewport_width = f32::from(tentacle_gpui_kit::page::width(window));
        let page = cx.entity().downgrade();
        let dismiss_key = item.key.clone();
        let on_dismiss = move |cx: &mut gpui::App| {
            let key = dismiss_key.clone();
            let _ = page.update(cx, |page, cx| page.dismiss(key, cx));
        };
        let page = cx.entity().downgrade();
        let on_pick = move |key: String, cx: &mut gpui::App| {
            let _ = page.update(cx, |page, cx| {
                page.picked = Some(key);
                cx.notify();
            });
        };
        let card = self
            .card
            .as_ref()
            .filter(|(id, _)| item.jellyfin_item_id.as_deref() == Some(id.as_str()))
            .map(|(_, card)| card);
        let content = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(frame.height * 0.12)
            .px(px(56.0))
            .flex()
            .items_end()
            .justify_between()
            .gap(px(32.0))
            .child(spotlight::content(&item, card, viewport_width, on_dismiss))
            .children(side::alternatives(&choices, &item.key, on_pick));
        let section = stage::section(self.stage.read(cx), frame, vec![content.into_any_element()], window);
        Some(div().pt(px(24.0)).child(section).into_any_element())
    }

    fn body(&mut self, view: &RecoPageView, window: &mut Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        if let Some(screen) = states::full_screen(view, window) {
            return screen;
        }
        let page_width = f32::from(rail::page_width(window));
        let size = CardSize::from_density(&view.card_density);
        let width = sizes::fitted_width(
            sizes::poster_widths(size),
            sizes::POSTER_VW,
            page_width,
            f32::from(theme::ROW_GUTTER_DESKTOP),
        );
        let rows: Vec<_> = view
            .rows
            .iter()
            .filter(|row| row.for_you && !row.items.is_empty())
            .collect();
        let head = self
            .spotlight(view, window, cx)
            .unwrap_or_else(|| states::compact_header().into_any_element());
        let shelf = if view.generating && rows.is_empty() {
            div()
                .children((0..3).map(|index| {
                    row_skeleton(
                        &format!("reco-{index}"),
                        CardShape::Poster,
                        CardSize::Medium,
                        page_width,
                    )
                }))
                .into_any_element()
        } else {
            // Les titres de la bibliothèque deviennent les cartes du kit (`cards.rs`).
            self.want_cards(&rows, cx);
            // L'accroche « Affiner » après la rangée que le moteur désigne (`teaserAfter`).
            let teaser_after = view.teaser_after.map(|index| index as usize);
            let mut shelf = div();
            let page = cx.entity().downgrade();
            let dismiss: absent::Dismiss = std::rc::Rc::new(move |key, cx| {
                let _ = page.update(cx, |page, cx| page.dismiss(key, cx));
            });
            for (index, row) in rows.into_iter().enumerate() {
                let known = (&self.cards, self.dismissed.as_slice(), &dismiss);
                shelf = shelf.child(rows::reco_row_with(row, width, known, window, cx));
                if teaser_after == Some(index) {
                    shelf = shelf.child(teaser::refine_teaser());
                }
            }
            shelf.into_any_element()
        };
        div()
            .min_h(window.viewport_size().height)
            .pb(px(80.0))
            .child(head)
            .child(self.filters.clone())
            .children(states::status_banner(view, cx))
            .child(shelf)
            .children(self.actors_panel(view, window, cx))
            .into_any_element()
    }
}

impl Render for RecoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pill = self.floating_pill(cx);
        div().relative().size_full().child(self.pane.element()).children(pill)
    }
}

impl RecoPage {
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let body = match self.view.state() {
            // La toute première visite : la forme de la page (`RecoPageSkeleton`).
            Loadable::Loading => states::page_skeleton(window),
            Loadable::Failed(refused) => div()
                .min_h(tentacle_gpui_kit::page::height(window) * 0.6)
                .child(components::error_state(i18n::tr("common:contentErrorTitle"), refused))
                .into_any_element(),
            Loadable::Ready(served) => {
                let view = self.visit.show(&served.clone());
                self.follow_cold(&view, cx);
                cold::held(self, &view, window, cx).unwrap_or_else(|| self.body(&view, window, cx))
            }
        };
        div()
            .pt(theme::TOPNAV_HEIGHT)
            .child(section_switch(RecoSection::ForYou))
            .child(body)
            .into_any_element()
    }
}
