//! La recherche d'Octave — `views/SearchView.tsx` : le champ (pilule de 48 px, loupe à gauche,
//! effacer à droite ; `.octave-field`), puis les résultats (`search_results` : puces, « Tout », une sorte).
//! La recherche vit dans l'adresse (`?q=`, la puce `?f=`) : Entrée en ouvre une NOUVELLE (une page de plus)
//! et la garde en tête des recherches récentes (`search_home`).

use gpui::{
    AnyElement, Context, Entity, Focusable, IntoElement, Render, Subscription, Window, canvas, div, prelude::*, px,
};
use gpui_base::input::{InputEvent, InputState};
use tentacle_gpui_kit::engine::{Loadable, Refused, Resource};
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{components, t, theme};

use super::home_parts::shelf;
use crate::components::cards::{CardItem, card_grid, columns_for};
use crate::components::hover::HoverTrack;
use crate::data::models::{Album, Artist};
use crate::data::music::{self, Found};

use super::search_flow::{self, Flow};
use crate::paths;

pub struct SearchView {
    pub(super) query: String,
    /// La puce choisie (`?f=`).
    filter: &'static str,
    input: Entity<InputState>,
    pub(super) found: Resource<Found>,
    /// L'extension de musique à côté de la bibliothèque, et la page mise en page (`search_flow`).
    pub(super) flow: Flow,
    /// Avant la frappe : les albums et les artistes consultés (`SearchHome`).
    home: Resource<(Vec<Album>, Vec<Artist>)>,
    pub(super) width: f32,
    pub(super) hover: HoverTrack,
    /// Les suggestions pendant la frappe.
    suggest: super::search_suggest::Suggest,
    _input: Subscription,
    /// Un état d'Octave a changé hors de la vue (l'historique relu) : elle se redessine.
    _poke: Subscription,
}

async fn load(client: tentacle_client::Client, query: String) -> Result<Found, Refused> {
    music::search(client, query, 20).await.map_err(Refused::new)
}

impl SearchView {
    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        let wanted = self.query.clone();
        self.found
            .reload(cx, |view| &mut view.found, move |client| load(client, wanted));
    }

    pub fn new(route: &Route, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = route.query_value("q").unwrap_or_default().to_owned();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("music:search.placeholder"))
                .default_value(query.clone())
        });
        let subscription = cx.subscribe_in(&input, window, |view, state, event: &InputEvent, _, cx| {
            if let InputEvent::Change = event {
                let draft = state.read(cx).value().to_string();
                super::search_suggest::typed(view, draft, cx);
            }
            if let InputEvent::PressEnter { .. } = event {
                // La suggestion désignée par les flèches, sinon la saisie.
                let text = super::search_suggest::chosen(&view.suggest)
                    .unwrap_or_else(|| state.read(cx).value().trim().to_owned());
                view.suggest.open = false;
                crate::data::search_history::remember(&text, cx);
                let to = if text.is_empty() {
                    paths::SEARCH.to_owned()
                } else {
                    format!("{}?q={}", paths::SEARCH, paths::encode(&text))
                };
                // Une nouvelle recherche est une page de plus (`setParams(…, { replace: false })`).
                route::navigate(to.as_str(), cx);
            }
        });
        input.update(cx, |state, cx| state.focus(window, cx));
        let found = if query.trim().is_empty() {
            Resource::idle()
        } else {
            let wanted = query.clone();
            Resource::load(cx, |view| &mut view.found, move |client| load(client, wanted))
        };
        let (stored, owner) = crate::data::visits::source(cx);
        let home = Resource::load(
            cx,
            |view| &mut view.home,
            move |client| async move { Ok(crate::data::visits::recent(client, stored, owner).await) },
        );
        let start = (!query.trim().is_empty()).then(|| query.clone());
        let mut view = Self {
            home,
            filter: super::search_results::parse_filter(route.query_value("f")),
            query,
            input,
            found,
            flow: Flow::default(),
            width: 0.0,
            hover: HoverTrack::default(),
            suggest: super::search_suggest::Suggest::default(),
            _input: subscription,
            _poke: crate::components::fade::observe(cx),
        };
        if let Some(query) = start {
            search_flow::start(&mut view, query, cx);
        }
        view
    }

    /// Tab : la suggestion désignée, sinon la première, remplit la barre (curseur au bout) ; la liste suit la
    /// nouvelle saisie. Sans suggestion montrée, Tab garde son rôle (le contrôle suivant).
    fn accept_suggestion(
        &mut self,
        _: &tentacle_gpui_kit::focus::FocusNext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focused = self.input.read(cx).focus_handle(cx).is_focused(window);
        match super::search_suggest::tab_pick(&self.suggest).filter(|_| focused) {
            Some(text) => {
                // `set_value` n'émet aucun `Change` : la liste suit la nouvelle saisie ici (`onChange` du web).
                self.input
                    .update(cx, |state, cx| state.set_value(text.clone(), window, cx));
                super::search_suggest::typed(self, text, cx);
            }
            None => cx.propagate(),
        }
    }

    pub(super) fn suggest_mut(&mut self) -> &mut super::search_suggest::Suggest {
        &mut self.suggest
    }
}

impl Render for SearchView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let me: Entity<Self> = cx.entity();
        let measure = me.downgrade();
        let field = super::search_field::field(&self.input, window, cx);
        let focused = self.input.read(cx).focus_handle(cx).is_focused(window);
        let suggestions = super::search_suggest::list(&self.suggest, focused, cx);
        let mut sections: Vec<AnyElement> = Vec::new();
        if !self.query.trim().is_empty() && self.found.get().is_some() {
            search_flow::library_ready(self, cx);
        }
        match self.found.state() {
            _ if self.query.trim().is_empty() => {
                let (albums, artists) = self.home.get().cloned().unwrap_or_default();
                let recent = super::search_home::recent_searches(cx);
                if albums.is_empty() && artists.is_empty() && recent.is_none() {
                    if self.home.get().is_some() {
                        sections.push(
                            div()
                                .px_2()
                                .py_10()
                                .child(crate::components::display(t!("music:search.emptyTitle"), 24.0))
                                .child(
                                    div()
                                        .mt_2()
                                        .text_sm()
                                        .text_color(p.text_tertiary)
                                        .child(t!("music:search.emptyHint")),
                                )
                                .into_any_element(),
                        );
                    }
                } else {
                    sections.extend(recent);
                    let (columns, _) = columns_for(self.width);
                    let mut shelf_of =
                        |title: String, items: Vec<CardItem>, window: &mut Window, cx: &mut Context<Self>| {
                            if items.is_empty() {
                                return;
                            }
                            let items: Vec<CardItem> = items.into_iter().take(columns.max(1)).collect();
                            let cards =
                                card_grid(&items, self.width, &self.hover, &me, |view| &mut view.hover, window, cx);
                            sections.push(shelf(title, None, cards.into_any_element()));
                        };
                    // Les albums et artistes vus sont des pages du CATALOGUE : hors ligne, la règle ne l'offre pas.
                    let (albums, artists) = if crate::data::scope::offers("library", cx) {
                        (albums, artists)
                    } else {
                        (Vec::new(), Vec::new())
                    };
                    shelf_of(
                        t!("music:octaveHome.viewedAlbums"),
                        albums.into_iter().map(CardItem::Album).collect(),
                        window,
                        cx,
                    );
                    shelf_of(
                        t!("music:octaveHome.viewedArtists"),
                        artists.into_iter().map(CardItem::Artist).collect(),
                        window,
                        cx,
                    );
                }
            }
            Loadable::Loading => sections.push(components::loading_state().into_any_element()),
            Loadable::Failed(_) => sections.push(
                crate::components::empty::error(t!("music:common.error"), cx.listener(|view, _, _, cx| view.retry(cx)))
                    .into_any_element(),
            ),
            Loadable::Ready(_) => match self.flow.layout.clone() {
                // La bibliothèque a répondu ; l'extension a encore 1,5 s pour arriver avec elle (`revealDecision`).
                None => sections.push(components::loading_state().into_any_element()),
                Some(layout) => {
                    let (filter, pending) = (self.filter, self.flow.external_pending);
                    sections.extend(super::search_results::results(
                        self, layout, pending, filter, window, cx,
                    ));
                }
            },
        }
        div()
            .relative()
            .flex()
            .flex_col()
            .gap_8()
            .px_6()
            .pb_10()
            .pt_6()
            .child(
                canvas(
                    move |bounds, _, cx| {
                        let width = f32::from(bounds.size.width);
                        let _ = measure.update(cx, |view, cx| {
                            if (view.width - width).abs() > 0.5 {
                                view.width = width;
                                cx.notify();
                            }
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .left(px(24.0))
                .right(px(24.0))
                .h(px(1.0)),
            )
            .child(
                div()
                    .pb_2()
                    .pt_1()
                    .child(
                        div()
                            .relative()
                            .max_w(px(672.0))
                            // Les flèches parcourent les suggestions, Échap les ferme (`OctaveSearchBox`).
                            // Tab prend la suggestion : il arrive en action `FocusNext` (GPUI joue les liaisons avant tout `key_down`).
                            .key_context(tentacle_gpui_kit::completion::CONTEXT)
                            .on_action(cx.listener(Self::accept_suggestion))
                            .capture_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, _, cx| {
                                let count = view.suggest.items.len();
                                let step = match event.keystroke.key.as_str() {
                                    "down" => 1,
                                    "up" => -1,
                                    "escape" if view.suggest.open && count > 0 => {
                                        view.suggest.open = false;
                                        view.suggest.active = -1;
                                        cx.stop_propagation();
                                        cx.notify();
                                        return;
                                    }
                                    _ => return,
                                };
                                view.suggest.open = true;
                                view.suggest.active =
                                    super::search_suggest::move_active(view.suggest.active, count, step);
                                cx.stop_propagation();
                                cx.notify();
                            }))
                            .child(field)
                            .children(suggestions),
                    )
                    .child(div().mt_2().h(px(2.0))),
            )
            .children(sections)
    }
}
