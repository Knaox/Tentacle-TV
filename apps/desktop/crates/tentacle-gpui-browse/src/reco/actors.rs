//! « VOS ACTEURS » — `LikedActorsPanel.tsx`, AU BAS de « Pour vous » (au contact des rangées, pas dans
//! les réglages) : la phrase, le champ (saisie retardée de 300 ms), les portraits aimés (cerclés de
//! marque, une croix pour retirer), puis « Acteurs connus — pour commencer » ou « Résultats » (un « + »
//! pour aimer). Le panneau est composé par le moteur (`recoActorsPanel`) ; un « j'aime » relit aussi
//! la page (les rangées « Avec {acteur} » suivent).
use std::time::Duration;

use gpui::{
    AnyElement, Context, Entity, EventEmitter, Render, SharedString, Subscription, Task, Window, div, prelude::*, px,
    size,
};
use tentacle_client::{
    ActorBubble, ActorsPanel as PanelView, DiscoveryAnswer, DiscoveryIntent, DiscoveryPeopleAnswer,
    DiscoveryPeopleIntent, DiscoveryRecoIntent, Refused,
};
use tentacle_gpui_kit::components::{InputEvent, InputState, SearchField, tip};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::rail::row_header;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

const DEBOUNCE: Duration = Duration::from_millis(300);
const BUBBLE: f32 = 96.0;

/// Une personne aimée ou retirée : la page se relit.
pub struct ActorsChanged;

pub struct ActorsPanel {
    input: Entity<InputState>,
    panel: Resource<PanelView>,
    debounce: Option<Task<()>>,
    _input: Subscription,
}

impl EventEmitter<ActorsChanged> for ActorsPanel {}

async fn panel(client: tentacle_client::Client, query: Option<String>) -> Result<PanelView, Refused> {
    let intent = DiscoveryIntent::People(DiscoveryPeopleIntent::RecoActorsPanel { query });
    match client.ask(intent).await? {
        DiscoveryAnswer::People(DiscoveryPeopleAnswer::RecoActorsPanel(view)) => Ok(view),
        _ => Err(Refused::internal()),
    }
}

impl ActorsPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = i18n::tr("reco:actorsSearchPlaceholder");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let subscription = cx.subscribe(&input, |panel: &mut Self, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                panel.debounce = Some(cx.spawn(async move |panel, cx| {
                    cx.background_executor().timer(DEBOUNCE).await;
                    let _ = panel.update(cx, |panel, cx| panel.reload(cx));
                }));
            }
        });
        let mut panel = Self {
            input,
            panel: Resource::idle(),
            debounce: None,
            _input: subscription,
        };
        panel.reload(cx);
        panel
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).value().to_string();
        let query = (!query.trim().is_empty()).then_some(query);
        self.panel
            .reload(cx, |panel| &mut panel.panel, move |client| panel(client, query));
    }

    /// Aimer (par le nom et la clé) ou ne plus aimer ; le champ se vide après un « j'aime ».
    fn act(&mut self, person: ActorBubble, like: bool, window: &mut Window, cx: &mut Context<Self>) {
        let intent = if like {
            DiscoveryRecoIntent::LikePerson {
                name: person.name,
                person_id: Some(person.person_id),
            }
        } else {
            DiscoveryRecoIntent::UnlikePerson {
                person_id: person.person_id,
            }
        };
        if like {
            self.input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        let client = engine::client(cx);
        cx.spawn(async move |panel, cx| {
            let _ = client.ask(DiscoveryIntent::Reco(intent)).await;
            let _ = panel.update(cx, |panel, cx| {
                panel.reload(cx);
                cx.emit(ActorsChanged);
            });
        })
        .detach();
    }

    fn bubble(&self, person: &ActorBubble, liked: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let id = person.person_id as i64;
        let portrait = div()
            .size(px(BUBBLE))
            .rounded(theme::RADIUS_PILL)
            .overflow_hidden()
            .bg(p.fill_soft)
            .when(liked, |portrait| portrait.border_2().border_color(p.brand))
            .when(!liked, |portrait| portrait.border_1().border_color(p.border_subtle))
            .child(match &person.profile_url {
                Some(url) => ImageBox::new(("reco-actor", id as usize), Some(url.clone()))
                    .display_size(size(px(BUBBLE), px(BUBBLE)))
                    .rounded(theme::RADIUS_PILL)
                    .into_any_element(),
                None => div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(24.0))
                    .text_color(p.text_quaternary)
                    .child(person.name.chars().next().map(String::from).unwrap_or_default())
                    .into_any_element(),
            });
        let label = i18n::tr_with(
            if liked { "reco:actorsRemove" } else { "reco:actorsLike" },
            &[("name", person.name.clone())],
        );
        let name = SharedString::from(format!("reco.actor.{id}"));
        let target = person.clone();
        let action = div()
            .id(name.clone())
            .children(bench::probe(name))
            .absolute()
            .top_0()
            .right_0()
            .size(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .tooltip(tip(label))
            .when(liked, |button| {
                button
                    .bg(theme::cta_brand_gradient())
                    .child(icon(Icon::X, px(13.0), p.cta_brand_fg))
            })
            .when(!liked, |button| {
                button
                    .bg(p.surface_modal)
                    .border_1()
                    .border_color(p.border_strong)
                    .child(icon(Icon::Plus, px(13.0), p.text_secondary))
            })
            .on_click(cx.listener(move |panel, _, window, cx| panel.act(target.clone(), !liked, window, cx)));
        div()
            .relative()
            .w(px(BUBBLE))
            .flex_none()
            .child(portrait)
            .child(action)
            .child(
                div()
                    .mt(px(8.0))
                    .truncate()
                    .text_size(px(12.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_primary)
                    .child(person.name.clone()),
            )
            .children(person.known_for.clone().map(|known| {
                div()
                    .truncate()
                    .text_size(px(11.0))
                    .text_color(p.text_quaternary)
                    .child(known)
            }))
            .into_any_element()
    }
}

fn strip(id: &'static str, bubbles: Vec<AnyElement>) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .gap(px(16.0))
        .pb(px(8.0))
        .horizontal_track()
        .children(bubbles)
}

impl Render for ActorsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let view = self.panel.get().cloned();
        let liked: Vec<AnyElement> = view
            .iter()
            .flat_map(|view| view.liked.iter())
            .map(|person| self.bubble(person, true, cx))
            .collect();
        let shown: Vec<AnyElement> = view
            .iter()
            .flat_map(|view| view.shown.iter())
            .map(|person| self.bubble(person, false, cx))
            .collect();
        let searching = view.as_ref().is_some_and(|view| view.searching);
        let empty = view.is_some() && shown.is_empty();
        div()
            .mb(px(40.0))
            .child(row_header("reco-actors", i18n::tr("reco:actorsTitle").into(), None))
            .child(
                div()
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .child(
                        div()
                            .mb(px(16.0))
                            .max_w(px(672.0))
                            .text_size(px(14.0))
                            .text_color(p.text_tertiary)
                            .child(i18n::tr("reco:actorsHint")),
                    )
                    .child(div().max_w(px(384.0)).child(SearchField::new(&self.input)))
                    .when(!liked.is_empty(), |body| {
                        body.child(div().mt(px(20.0)).child(strip("reco-actors-liked", liked)))
                    })
                    .child(
                        div()
                            .mt(px(20.0))
                            .mb(px(12.0))
                            .text_size(px(12.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_quaternary)
                            .child(
                                i18n::tr(if searching {
                                    "reco:actorsResults"
                                } else {
                                    "reco:actorsSuggested"
                                })
                                .to_uppercase(),
                            ),
                    )
                    .when(!shown.is_empty(), |body| body.child(strip("reco-actors-shown", shown)))
                    .when(empty, |body| {
                        body.child(
                            div()
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(if searching {
                                    i18n::tr("reco:actorsNoResult")
                                } else {
                                    "…".to_owned()
                                }),
                        )
                    }),
            )
    }
}

impl super::RecoPage {
    /// Le panneau, né à sa première apparition (son champ veut la fenêtre) ; un « j'aime » relit la page.
    pub(super) fn actors_panel(
        &mut self,
        view: &tentacle_client::RecoPageView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<ActorsPanel>> {
        if !view.can_personalize {
            return None;
        }
        if self.actors.is_none() {
            let panel = cx.new(|cx| ActorsPanel::new(window, cx));
            let changed = cx.subscribe(&panel, |page: &mut Self, _, _: &ActorsChanged, cx| {
                engine::invalidate(cx, &super::page_key());
                page.view.reload(cx, |page| &mut page.view, super::reco_view);
            });
            self.actors = Some((panel, changed));
        }
        self.actors.as_ref().map(|(panel, _)| panel.clone())
    }
}
