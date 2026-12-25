//! LES GESTES de la scène de « Pour vous ». Un titre de la bibliothèque : « Lire » (une série ouvre sa fiche ;
//! « Reprendre » s'il est en cours), « Voir la fiche ». Un titre à la demande : « Demander » — une série y choisit ses
//! saisons —, puis sa page. Pour les deux : Ma liste, J'aime, « Ne plus me proposer », les mots et les icônes de
//! partout.
use std::collections::HashMap;

use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::{
    AbsentFace, CardModel, CardStatusKind, MarkKind, RecoSpotlightItem, TitleRequestOffer, UserDataToggle,
};
use tentacle_gpui_kit::cards::ask::set_user_data;
use tentacle_gpui_kit::cards::tray::{toggle_glyph, toggle_label_key};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::{Icon, arrival, engine, i18n, route, t};

use super::RecoPage;
use super::words::Absent;
use crate::titles::{live, marks, request, store};

/// `[Ma liste, J'aime]` d'un titre de la bibliothèque, tels qu'un clic les a mis.
pub(super) type States = HashMap<String, [bool; 2]>;

const MARKS: [CardStatusKind; 2] = [CardStatusKind::Watchlist, CardStatusKind::Favorite];

fn round(id: impl Into<SharedString>, glyph: Icon, label: String) -> IconButton {
    IconButton::new(id.into(), glyph)
        .variant(ButtonVariant::OnMedia)
        .size(ButtonSize::Large)
        .title(label)
}

impl RecoPage {
    /// Le titre tel que Ma liste le redessinera : son affiche est celle de sa carte, plus bas dans la page.
    fn face_of(&self, item: &RecoSpotlightItem) -> AbsentFace {
        let rows = self.view.get().into_iter().flat_map(|view| &view.rows);
        let card = rows.flat_map(|row| &row.items).find(|card| card.key == item.key);
        AbsentFace {
            key: item.key.clone(),
            title: item.title.clone(),
            year: item.year.map(|year| year as i32),
            poster_url: card.and_then(|card| card.poster_url.clone()),
            backdrop_url: item.backdrop_url.clone(),
            vote: item.vote_average,
            ..AbsentFace::default()
        }
    }

    /// Ce qu'on dit d'un titre à la demande ; `None` : il est dans la bibliothèque.
    pub(super) fn absent_words(item: &RecoSpotlightItem, cx: &Context<Self>) -> Option<Absent> {
        item.jellyfin_item_id.is_none().then(|| Absent {
            state: live::told(&item.key, cx).map_or_else(|| t!("reco:onDemandBadge"), |told| told.label),
            overview: store::state(&item.key, cx).and_then(|state| state.overview.clone()),
        })
    }

    pub(super) fn gestures(&self, item: &RecoSpotlightItem, card: Option<&CardModel>, cx: &mut Context<Self>) -> Div {
        let row = div().flex().flex_none().items_center().gap(px(10.0));
        let row = match item.jellyfin_item_id.as_deref() {
            Some(id) => self.library_gestures(row, item, id, card, cx),
            None => self.absent_gestures(row, item, cx),
        };
        let key = item.key.clone();
        row.child(
            round("reco.spotlight.dismiss", Icon::EyeSlash, t!("reco:dismissAction"))
                .on_click(cx.listener(move |page, _, _, cx| page.dismiss(key.clone(), cx))),
        )
    }

    fn library_gestures(
        &self,
        row: Div,
        item: &RecoSpotlightItem,
        id: &str,
        card: Option<&CardModel>,
        cx: &mut Context<Self>,
    ) -> Div {
        let series = item.media_type == "tv";
        let started = !series && card.is_some_and(|card| card.progress_percent > 0.0);
        let detail = format!("/media/{id}");
        let play = if series { detail.clone() } else { format!("/watch/{id}") };
        let (played, handed) = (id.to_owned(), card.cloned().filter(|_| !series));
        let words = if started { "cards:resume" } else { "cards:play" };
        let row = row
            .child(
                Button::new("reco.spotlight.play", i18n::tr(words))
                    .variant(ButtonVariant::Play)
                    .size(ButtonSize::Large)
                    .icon(Icon::PlayFill)
                    .on_click(move |_, _, cx| {
                        // Un film : le lecteur montre aussitôt son titre et son décor (`kit::arrival`).
                        if let Some(card) = handed.clone() {
                            arrival::hand_over(cx, &played, card);
                        }
                        route::navigate(play.as_str(), cx)
                    }),
            )
            .child(
                Button::new("reco.spotlight.detail", t!("reco:heroOpenDetail"))
                    .variant(ButtonVariant::OnMedia)
                    .size(ButtonSize::Large)
                    .on_click(move |_, _, cx| route::navigate(detail.as_str(), cx)),
            );
        // Ses marques viennent avec sa carte : sans elle, on ne dit pas d'un titre qu'il n'est pas dans Ma liste.
        let Some(card) = card else { return row };
        let states = self.states_of(card);
        row.children(MARKS.into_iter().zip(states).map(|(kind, on)| {
            let card = card.clone();
            Self::mark(kind, on).on_click(cx.listener(move |page, _, _, cx| page.toggle(&card, kind, cx)))
        }))
    }

    fn absent_gestures(&self, row: Div, item: &RecoSpotlightItem, cx: &mut Context<Self>) -> Div {
        let state = store::state(&item.key, cx).cloned();
        let page = state
            .as_ref()
            .and_then(|state| state.page.as_ref())
            .map(|page| page.href.clone());
        let ask = self.ask_button(item, state.and_then(|state| state.request), cx);
        let leads = ask.is_some();
        let details = page.map(|href| {
            Button::new("reco.spotlight.detail", t!("reco:heroOpenDetail"))
                .variant(if leads {
                    ButtonVariant::OnMedia
                } else {
                    ButtonVariant::Play
                })
                .size(ButtonSize::Large)
                .on_click(move |_, _, cx| route::navigate(href.as_str(), cx))
        });
        let face = self.face_of(item);
        let states = marks::marks(&item.key, cx);
        let rounds = MARKS.into_iter().zip(states).map(|(kind, on)| {
            let (face, mark) = (face.clone(), mark_of(kind));
            Self::mark(kind, on).on_click(move |_, _, cx| marks::toggle(face.clone(), mark, cx))
        });
        row.children(ask).children(details).children(rounds)
    }

    /// « Demander », aux couleurs du film ; demandé d'ici, il le dit et reste à sa place.
    fn ask_button(
        &self,
        item: &RecoSpotlightItem,
        offer: Option<TitleRequestOffer>,
        cx: &Context<Self>,
    ) -> Option<Button> {
        let button = |words: String, glyph| {
            Button::new("reco.spotlight.request", words)
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .icon(glyph)
        };
        if live::requested(&item.key, cx) {
            return Some(button(t!("mue:absent.requested"), Icon::CheckBold).disabled(true));
        }
        let offer = offer?;
        let (key, name) = (item.key.clone(), item.title.clone());
        Some(
            button(offer.label.clone(), Icon::PlusBold)
                .on_click(move |_, _, cx| request::request(&key, &name, &offer, cx)),
        )
    }

    fn mark(kind: CardStatusKind, on: bool) -> IconButton {
        round(
            format!("reco.spotlight.{}", kind.as_str()),
            toggle_glyph(kind, on),
            i18n::tr(toggle_label_key(kind, on)),
        )
        .on(on)
    }

    fn states_of(&self, card: &CardModel) -> [bool; 2] {
        let told = MARKS.map(|kind| card.markers.statuses.contains(&kind));
        self.states.get(&card.list_target_id).copied().unwrap_or(told)
    }

    /// Ma liste ou J'aime d'un titre de la bibliothèque : l'état bascule tout de suite, un refus le rend.
    fn toggle(&mut self, card: &CardModel, kind: CardStatusKind, cx: &mut Context<Self>) {
        let slot = usize::from(kind == CardStatusKind::Favorite);
        let mut states = self.states_of(card);
        states[slot] = !states[slot];
        let on = states[slot];
        let target = card.list_target_id.clone();
        self.states.insert(target.clone(), states);
        cx.notify();
        let toggle = if slot == 0 {
            UserDataToggle::Watchlist
        } else {
            UserDataToggle::Favorite
        };
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            if set_user_data(&client, toggle, &target, on).await.is_ok() {
                return;
            }
            let _ = page.update(cx, |page, cx| {
                if let Some(states) = page.states.get_mut(&target).filter(|states| states[slot] == on) {
                    states[slot] = !on;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

fn mark_of(kind: CardStatusKind) -> MarkKind {
    match kind {
        CardStatusKind::Favorite => MarkKind::Like,
        _ => MarkKind::Watchlist,
    }
}
