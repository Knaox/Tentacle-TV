//! « POUR VOUS » (`/recommendations`) : la scène du titre à la une (`scene`), « Combien de temps avez-vous ? »
//! (`time`), puis les rangées telles que le moteur les compose (`recoPageView`), l'accroche d'Affiner et
//! « Vos acteurs ». Rien de personnel à mettre à la une : le titre de la page prend la place de la scène ;
//! rien à montrer du tout (pas de clé TMDB, personnalisation coupée) : l'écran entier le dit (`states`).
//! La page paraît dans l'image du clic (la réponse gardée s'il y en a une) ; le squelette n'a lieu qu'à la
//! toute première visite.
mod absent;
mod actors;
mod body;
mod cards;
mod choices;
mod cold;
mod far;
mod filters;
mod gestures;
mod maquette;
mod prepare;
mod reason;
mod row_view;
mod rows;
mod scene;
mod states;
pub mod switch;
mod teaser;
mod time;
mod visit;
mod words;

use std::time::Duration;

use gpui::{
    AnyElement, AnyView, Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window, div, prelude::*,
};
use tentacle_client::{
    CardModel, Client, DiscoveryAnswer, DiscoveryIntent, DiscoveryRecoAnswer, DiscoveryRecoIntent, RecoFeedbackAction,
    RecoPageView, RecoSpotlightItem, Refused,
};
use tentacle_gpui_kit::carry::pane::{self, Pane};
use tentacle_gpui_kit::engine::{self, Loadable, QueryKey, Resource};
use tentacle_gpui_kit::paint::frost::crown;
use tentacle_gpui_kit::{comeback, components, i18n, page, session};

use crate::home::scene::decor::Decor;
pub(crate) use absent::Dismiss;
pub(crate) use cards::cards_by_ids;
pub(crate) use prepare::prepare;
pub(crate) use rows::{cells, row_title};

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

/// La carte d'un titre à la une.
fn card_key(id: &str) -> QueryKey {
    QueryKey::new("reco.card", &id.to_owned())
}

pub struct RecoPage {
    view: Resource<RecoPageView>,
    /// Le titre mis à la une par un clic dans « Ou bien » (sinon la une du moteur).
    picked: Option<String>,
    /// Où en est la bande « Ou bien », quand elle défile.
    strip: ScrollHandle,
    /// Les titres retirés ici (« Ne plus me proposer ») : ils partent TOUT DE SUITE.
    dismissed: Vec<String>,
    /// Le décor de la scène (celui de l'accueil), le titre qu'elle montre, l'habit de ses mots.
    decor: Entity<Decor>,
    staged: Option<String>,
    dressing: scene::Dressing,
    /// La carte du titre à la une (ses faits, son logo, son résumé), par identifiant Jellyfin ; `None` au
    /// second : elle n'est pas venue, la scène se passe d'elle.
    card: Option<(String, Option<CardModel>)>,
    /// Les cartes du kit des titres de la bibliothèque, par identifiant ; ceux déjà demandés.
    cards: std::collections::HashMap<String, Entity<tentacle_gpui_kit::cards::TitleCard>>,
    asked: std::collections::HashSet<String>,
    /// Ma liste et J'aime du titre à la une, tels qu'un clic d'ici les a mis, par identifiant.
    states: gestures::States,
    /// Chaque rangée, une vue à elle, et leur place dans la page (loin de l'écran, elles ne se dessinent pas).
    rows: std::collections::HashMap<String, Entity<row_view::RowView>>,
    far: far::FarRows,
    /// « Combien de temps avez-vous ? ».
    time: Entity<time::TimeBudget>,
    /// « Filtres » (plateformes) : un choix fait relire la page (REC-11).
    filters: Entity<filters::RecoFiltersMenu>,
    /// La page de la visite et celle qui attend (`visit.rs`) ; le démarrage à froid (`cold`) ; « Vos acteurs ».
    visit: visit::Visit,
    cold: cold::Cold,
    actors: Option<(Entity<actors::ActorsPanel>, Subscription)>,
    scroll: ScrollHandle,
    /// Ce qui défile, porté d'un bloc ; les rangées à part : la scène ou la glissière du temps qui s'animent ne
    /// les refont pas.
    pane: Pane,
    shelf: AnyView,
    _session: Subscription,
    /// Les titres hors bibliothèque (état, survol) : chaque arrivée redessine la page.
    _titles: crate::titles::store::Watch,
    _filters: Subscription,
}

impl RecoPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // Le décor passe sous la colonne, et reste sombre en clair.
        page::claim_dark_scene(cx);
        crown::claim(cx);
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
            picked: comeback::kept::<String>(scene::KEPT, cx),
            strip: ScrollHandle::new(),
            dismissed: Vec::new(),
            decor: cx.new(Decor::new),
            staged: None,
            dressing: Default::default(),
            card: None,
            cards: Default::default(),
            asked: Default::default(),
            states: Default::default(),
            rows: Default::default(),
            far: Default::default(),
            time: cx.new(time::TimeBudget::new),
            scroll: page::scroll(cx),
            pane: Pane::vertical("reco-scroll", &page::scroll(cx), Self::content, cx),
            shelf: pane::part(&cx.entity(), Self::below, cx),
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

    /// Le titre à la une : sa carte se demande, une fois.
    fn stage_item(&mut self, item: &RecoSpotlightItem, cx: &mut Context<Self>) {
        if self.staged.as_ref() == Some(&item.key) {
            return;
        }
        self.staged = Some(item.key.clone());
        let Some(id) = item.jellyfin_item_id.clone() else {
            return;
        };
        if self.card.as_ref().is_some_and(|(known, _)| known == &id) {
            return;
        }
        // Déjà lue (un retour, une vignette revue) : ses mots sont là avec l'image.
        if let Some(card) = engine::recall::<CardModel>(&card_key(&id)) {
            self.card = Some((id, Some(card)));
            return;
        }
        // La une sans ses faits : la page quittée tient jusqu'à eux (`INSTANTANE.md`).
        let first = self.card.is_none().then(tentacle_gpui_kit::activity::first_load);
        let (client, key) = (engine::client(cx), item.key.clone());
        cx.spawn(async move |page, cx| {
            let _first = first;
            let card = crate::ask::card_of(client, id.clone()).await.ok();
            let _ = page.update(cx, |page, cx| {
                // Un autre titre choisi entre-temps : sa carte est en route, celle-ci ne parle plus.
                if let Some(card) = &card {
                    engine::keep(&card_key(&id), card.clone());
                }
                if page.staged.as_ref() == Some(&key) {
                    page.card = Some((id, card));
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Render for RecoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pill = self.floating_pill(cx);
        let page = div().relative().size_full().child(self.pane.element());
        page.child(crown::own()).children(pill)
    }
}

impl RecoPage {
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.view.state() {
            // La toute première visite : la forme de la page.
            Loadable::Loading => states::page_skeleton(window, cx),
            Loadable::Failed(refused) => {
                body::no_scene(cx);
                let problem = components::error_state(i18n::tr("common:contentErrorTitle"), refused);
                body::framed(None)
                    .child(
                        div()
                            .min_h(page::height(window) * 0.6)
                            .pl(page::PAD_LEFT)
                            .pr(page::PAD_RIGHT)
                            .child(problem),
                    )
                    .into_any_element()
            }
            Loadable::Ready(served) => {
                let view = self.visit.show(served);
                self.follow_cold(&view, cx);
                cold::held(self, &view, window, cx).unwrap_or_else(|| self.body(&view, window, cx))
            }
        }
    }
}
