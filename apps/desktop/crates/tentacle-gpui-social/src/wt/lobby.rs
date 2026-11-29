//! LE SALON EN DIRECT (SyncPlay, bureau relié à Jellyfin sans serveur Tentacle) — CEF n'a pas de
//! mode direct : le dessin est celui de l'interface Dioxus (`tentacle-screens-ensemble/wt/lobby.rs`),
//! conçu d'après la boîte des invitations. Les groupes en cours du Jellyfin (nom, état,
//! participants), « Rejoindre », « Créer un groupe » ; le modèle, son ordre et les droits viennent
//! du moteur (`SyncplayLobby`). Rejoint ou créé : la salle s'ouvre.
use gpui::{App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px};
use tentacle_client::{Client, Refused, WatchTogetherAnswer, WatchTogetherIntent, WtAccess, WtLobby};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, eyebrow, modal, skeleton};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{i18n, t};

use super::{Seat, room};

pub struct Lobby {
    seat: Entity<Seat>,
    lobby: Resource<WtLobby>,
    busy: Option<String>,
    failure: Option<String>,
}

pub fn open(seat: Entity<Seat>, cx: &mut App) {
    modal::open(cx, 480.0, move |_, cx| cx.new(|cx| Lobby::new(seat, cx)).into());
}

async fn read(client: Client) -> Result<WtLobby, Refused> {
    match client.ask(WatchTogetherIntent::SyncplayLobby).await? {
        WatchTogetherAnswer::SyncplayLobby(lobby) => Ok(*lobby),
        _ => Err(Refused::internal()),
    }
}

impl Lobby {
    fn new(seat: Entity<Seat>, cx: &mut Context<Self>) -> Self {
        Self {
            seat,
            lobby: Resource::load(cx, |lobby| &mut lobby.lobby, read),
            busy: None,
            failure: None,
        }
    }

    /// Rejoindre ou créer : la salle s'ouvre ; un refus se dit dans le salon.
    fn run(&mut self, key: String, intent: WatchTogetherIntent, failed: &'static str, cx: &mut Context<Self>) {
        self.busy = Some(key);
        self.failure = None;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |lobby, cx| {
            let answer = client.ask(intent).await;
            let _ = lobby.update(cx, |lobby, cx| {
                lobby.busy = None;
                match answer {
                    Ok(_) => {
                        let seat = lobby.seat.clone();
                        modal::close(cx);
                        room::open(seat, room::View::Room { fresh: false }, cx);
                    }
                    Err(_) => {
                        lobby.failure = Some(i18n::tr(failed));
                        lobby.lobby.reload(cx, |lobby| &mut lobby.lobby, read);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn groups(&self, model: &WtLobby, cx: &mut Context<Self>) -> gpui::Div {
        let p = theme::palette();
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(eyebrow(t!("watchTogether:direct.groupsHeading")));
        if model.groups.is_empty() {
            list = list.child(
                div()
                    .py(px(16.0))
                    .text_center()
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(t!("watchTogether:direct.noGroups")),
            );
        }
        for group in &model.groups {
            let name = if group.name.is_empty() {
                t!("watchTogether:direct.unnamedGroup")
            } else {
                group.name.clone()
            };
            let detail = format!(
                "{} · {}",
                i18n::tr(&format!("watchTogether:{}", group.phase_label_key)),
                t!("watchTogether:direct.participants", count = group.participants.len())
            );
            let id = group.group_id.clone();
            let trailing = if group.mine {
                Some(
                    div()
                        .px(px(10.0))
                        .py(px(2.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.accent_soft)
                        .text_size(px(12.0))
                        .text_color(p.accent)
                        .child(t!("watchTogether:direct.joined"))
                        .into_any_element(),
                )
            } else {
                group.joinable.then(|| {
                    Button::new(
                        ("wt-lobby-join", list_index(&model.groups, &id)),
                        t!("watchTogether:direct.join"),
                    )
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .disabled(self.busy.is_some())
                    .on_click(cx.listener(move |lobby, _, _, cx| {
                        let intent = WatchTogetherIntent::SyncplayJoin { group_id: id.clone() };
                        lobby.run(id.clone(), intent, "watchTogether:direct.joinFailed", cx);
                    }))
                    .into_any_element()
                })
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .p(px(12.0))
                    .rounded(theme::RADIUS_LG)
                    .bg(p.surface_2)
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(14.0))
                                    .font_weight(WEIGHT_SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(name),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.0))
                                    .text_color(p.text_tertiary)
                                    .child(detail),
                            ),
                    )
                    .children(trailing),
            );
        }
        if model.access == WtAccess::JoinOnly {
            list = list.child(
                div()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(t!("watchTogether:direct.joinOnlyHint")),
            );
        }
        list
    }
}

fn list_index(groups: &[tentacle_client::WtLobbyGroup], id: &str) -> usize {
    groups.iter().position(|group| group.group_id == id).unwrap_or_default()
}

impl Render for Lobby {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let model = self.lobby.get().cloned();
        let body = match &model {
            Some(model) => self.groups(model, cx).into_any_element(),
            None if self.lobby.refusal().is_some() => div()
                .text_size(px(13.0))
                .text_color(p.status_error_fg)
                .child(t!("watchTogether:direct.loadFailed"))
                .into_any_element(),
            None => skeleton("wt-lobby-skeleton", px(432.0), px(56.0), theme::RADIUS_LG).into_any_element(),
        };
        let self_name = self
            .seat
            .read(cx)
            .view
            .as_ref()
            .and_then(|view| view.self_name.clone())
            .unwrap_or_default();
        let create = model.as_ref().filter(|model| model.may_create).map(|_| {
            Button::new("wt-lobby-create", t!("watchTogether:direct.create"))
                .variant(ButtonVariant::Solid)
                .size(ButtonSize::Small)
                .disabled(self.busy.is_some())
                .on_click(cx.listener(move |lobby, _, _, cx| {
                    let intent = WatchTogetherIntent::SessionCreate {
                        item_id: None,
                        group_name: t!("watchTogether:direct.defaultGroupName", name = self_name.clone()),
                    };
                    lobby.run("create".to_owned(), intent, "watchTogether:direct.createFailed", cx);
                }))
        });
        div()
            .flex()
            .flex_col()
            .max_h(px(620.0))
            .child(
                div()
                    .px(px(24.0))
                    .pt(px(20.0))
                    .pb(px(12.0))
                    .child(
                        div()
                            .text_scale(theme::HEADING_3)
                            .text_color(p.text_primary)
                            .child(t!("watchTogether:direct.title")),
                    )
                    .child(
                        div()
                            .mt(px(2.0))
                            .text_size(px(13.0))
                            .line_height(px(20.0))
                            .text_color(p.text_tertiary)
                            .child(t!("watchTogether:direct.lobbyHint")),
                    ),
            )
            .child(
                div()
                    .id("wt-lobby-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .px(px(24.0))
                    .py(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(body)
                    .children(self.failure.clone().map(|text| {
                        div()
                            .text_center()
                            .text_size(px(12.0))
                            .text_color(p.status_error_fg)
                            .child(text)
                    }))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .line_height(px(19.0))
                            .text_color(p.text_quaternary)
                            .child(t!("watchTogether:direct.noChatHint")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .px(px(24.0))
                    .py(px(12.0))
                    .child(
                        Button::new("wt-lobby-later", t!("watchTogether:later"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Small)
                            .on_click(|_, _, cx: &mut App| modal::close(cx)),
                    )
                    .children(create),
            )
    }
}
