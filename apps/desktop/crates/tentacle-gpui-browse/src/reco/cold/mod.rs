//! LE DÉMARRAGE À FROID — `ColdStart.tsx`, et ses phases dans `Recommendations.tsx` : sous cinq
//! signaux, une grille de titres de la bibliothèque à aimer en UN clic (toute la carte est la cible),
//! une jauge « 3 / 5 », « Plus tard » ; à cinq, une pilule « Voir mes recommandations » — la bascule
//! est VOLONTAIRE, jamais un écran qui se dérobe en pleine sélection. La grille s'impose une fois par
//! compte et par appareil (l'accusé du moteur) ; ensuite, le bandeau « Choisir des titres » la rouvre.
//! Grille, « aimé », notes, accusé et reconstruction du profil : au moteur (`door_cold`).
use std::collections::HashMap;

use gpui::{Context, Div, prelude::*};
use tentacle_client::{
    COLD_START_TARGET, ColdStartCard, ColdStartTitle, DiscoveryAnswer, DiscoveryColdAnswer, DiscoveryColdIntent,
    DiscoveryIntent, RecoPageView,
};
use tentacle_gpui_kit::components::Button;
use tentacle_gpui_kit::engine::{self, Resource};

use super::RecoPage;

mod view;

/// `PAGE_SIZE` : la grille se montre par paquets de 24.
const PAGE_SIZE: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Auto,
    /// La grille est à l'écran ; elle ne cède qu'au bouton.
    Hold,
    /// « Voir mes recommandations » : tenu tant que le serveur dit encore « cold ».
    Dismissed,
}

pub(super) struct Cold {
    pub phase: Phase,
    grid: Resource<Vec<ColdStartCard>>,
    /// Les « j'aime » posés ici, avant que la grille ne soit relue.
    liked: HashMap<String, bool>,
    visible: usize,
    /// L'accusé du moteur : `None` tant qu'il n'est pas lu.
    acked: Option<bool>,
    asked_ack: bool,
    marked: bool,
    /// Les signaux du profil, d'après la dernière page servie (la jauge).
    signals: u32,
}

impl Default for Cold {
    fn default() -> Self {
        Self {
            phase: Phase::Auto,
            grid: Resource::idle(),
            liked: HashMap::new(),
            visible: PAGE_SIZE,
            acked: None,
            asked_ack: false,
            marked: false,
            signals: 0,
        }
    }
}

async fn ask(client: tentacle_client::Client, intent: DiscoveryColdIntent) -> Option<DiscoveryColdAnswer> {
    match client.ask(DiscoveryIntent::Cold(intent)).await {
        Ok(DiscoveryAnswer::Cold(answer)) => Some(answer),
        _ => None,
    }
}

impl Cold {
    fn liked(&self, card: &ColdStartCard) -> bool {
        self.liked
            .get(&card.title.jellyfin_item_id)
            .copied()
            .unwrap_or(card.liked)
    }

    /// La jauge : les signaux du profil, plus les « j'aime » de la grille (approché par excès, comme le
    /// web : le serveur revérifie à la bascule).
    fn progress(&self, signals: u32) -> u32 {
        let picked = self
            .grid
            .get()
            .map_or(0, |cards| cards.iter().filter(|card| self.liked(card)).count());
        signals + picked as u32
    }
}

impl RecoPage {
    /// Les phases suivent la page servie (`Recommendations.tsx`) : « cold », une clé TMDB, et pas
    /// encore d'accusé → la grille s'impose ; le serveur a tourné → tout se réarme.
    pub(super) fn follow_cold(&mut self, view: &RecoPageView, cx: &mut Context<Self>) {
        self.cold.signals = view.signal_count;
        if view.state.as_deref() != Some("cold") {
            self.cold.phase = Phase::Auto;
            return;
        }
        if !self.cold.asked_ack {
            self.cold.asked_ack = true;
            let client = engine::client(cx);
            cx.spawn(async move |page, cx| {
                let acked = matches!(
                    ask(client, DiscoveryColdIntent::ColdStartAcked {}).await,
                    Some(DiscoveryColdAnswer::ColdStartAcked(true))
                );
                let _ = page.update(cx, |page, cx| {
                    page.cold.acked = Some(acked);
                    cx.notify();
                });
            })
            .detach();
        }
        if self.cold.phase == Phase::Auto && view.tmdb_configured && self.cold.acked == Some(false) {
            self.open_cold(cx);
        }
    }

    /// La grille s'ouvre (d'elle-même, ou par « Choisir des titres ») ; l'accusé se pose dès qu'elle est vue.
    pub(super) fn open_cold(&mut self, cx: &mut Context<Self>) {
        self.cold.phase = Phase::Hold;
        self.cold.visible = PAGE_SIZE;
        // Relue à chaque ouverture : les « j'aime » posés ailleurs depuis y paraissent.
        self.cold.liked.clear();
        self.cold.grid = Resource::load(
            cx,
            |page: &mut Self| &mut page.cold.grid,
            |client| async move {
                match ask(client, DiscoveryColdIntent::RecoColdStart {}).await {
                    Some(DiscoveryColdAnswer::RecoColdStart(cards)) => Ok(cards),
                    _ => Err(tentacle_client::Refused::internal()),
                }
            },
        );
        if !self.cold.marked {
            self.cold.marked = true;
            let client = engine::client(cx);
            cx.spawn(async move |_, _| {
                let _ = ask(client, DiscoveryColdIntent::MarkColdStartAck {}).await;
            })
            .detach();
        }
        cx.notify();
    }

    fn toggle_cold(&mut self, title: ColdStartTitle, liked: bool, cx: &mut Context<Self>) {
        self.cold.liked.insert(title.jellyfin_item_id.clone(), liked);
        cx.notify();
        let client = engine::client(cx);
        let id = title.jellyfin_item_id.clone();
        cx.spawn(async move |page, cx| {
            let done = ask(client, DiscoveryColdIntent::ColdStartLike { title, liked }).await;
            if done.is_none() {
                // Refusé : le titre reprend son état d'avant.
                let _ = page.update(cx, |page, cx| {
                    page.cold.liked.insert(id, !liked);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// « Voir mes recommandations » : la reconstruction part en fond, les rangées s'affichent aussitôt.
    fn finish_cold(&mut self, cx: &mut Context<Self>) {
        self.cold.phase = Phase::Dismissed;
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let _ = ask(client, DiscoveryColdIntent::RecoWarmup {}).await;
            let _ = page.update(cx, |page, cx| {
                engine::invalidate(cx, &super::page_key());
                page.view.reload(cx, |page| &mut page.view, super::reco_view);
            });
        })
        .detach();
        cx.notify();
    }
}

impl RecoPage {
    /// Ce qui flotte au bas de la page : pendant la grille, la pilule de bascule (le compte atteint) ;
    /// sinon « Nouvelles suggestions ».
    pub(super) fn floating_pill(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.cold.phase != Phase::Hold {
            return self.newer_pill(cx);
        }
        (self.cold.progress(self.cold.signals) >= TARGET).then(|| view::ready_pill(cx))
    }
}

/// La grille, si elle tient l'écran.
pub(super) fn held(
    page: &RecoPage,
    view: &RecoPageView,
    window: &gpui::Window,
    cx: &mut Context<RecoPage>,
) -> Option<gpui::AnyElement> {
    (page.cold.phase == Phase::Hold).then(|| view::screen(page, view, window, cx))
}

/// « Choisir des titres » du bandeau : rouvre la grille.
pub(super) fn reopen(button: Button, cx: &mut Context<RecoPage>) -> Button {
    button.on_click(cx.listener(|page, _, _, cx| page.open_cold(cx)))
}

/// Le seuil des recommandations personnalisées.
pub(super) const TARGET: u32 = COLD_START_TARGET;
