//! LE SALON EN DIRECT (SyncPlay, bureau relié à Jellyfin sans serveur Tentacle), sous la salle éteinte : les
//! groupes en cours du Jellyfin (nom, état, participants), « Rejoindre », « Créer un groupe ». Le modèle, son
//! ordre et les droits viennent du moteur (`SyncplayLobby`). Rejoint ou créé : la salle s'allume d'elle-même.
use gpui::{AnyElement, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px};
use tentacle_client::{Client, Refused, WatchTogetherAnswer, WatchTogetherIntent, WtAccess, WtLobby, WtLobbyGroup};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, Tone, skeleton, tag, title};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::{Icon, i18n, t, theme};

use super::{Seat, rows_note};

pub struct Lobby {
    seat: Entity<Seat>,
    lobby: Resource<WtLobby>,
    busy: bool,
    failure: Option<&'static str>,
}

async fn read(client: Client) -> Result<WtLobby, Refused> {
    match client.ask(WatchTogetherIntent::SyncplayLobby).await? {
        WatchTogetherAnswer::SyncplayLobby(lobby) => Ok(*lobby),
        _ => Err(Refused::internal()),
    }
}

impl Lobby {
    pub fn new(seat: Entity<Seat>, cx: &mut Context<Self>) -> Self {
        Self {
            seat,
            lobby: Resource::load(cx, |lobby| &mut lobby.lobby, read),
            busy: false,
            failure: None,
        }
    }

    /// Rejoindre ou créer ; un refus se dit ici, et la liste est relue.
    fn run(&mut self, intent: WatchTogetherIntent, failed: &'static str, cx: &mut Context<Self>) {
        self.busy = true;
        self.failure = None;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |lobby, cx| {
            let answer = client.ask(intent).await;
            let _ = lobby.update(cx, |lobby, cx| {
                lobby.busy = false;
                match answer {
                    Ok(_) => lobby.seat.update(cx, |seat, cx| seat.refresh(cx)),
                    Err(why) => {
                        // La socket de Jellyfin fermée : ce qu'il faut faire, pas seulement « impossible ».
                        let blocked = why.code == "wt_channel_closed";
                        lobby.failure = Some(if blocked {
                            "watchTogether:channelBlocked"
                        } else {
                            failed
                        });
                        lobby.lobby.reload(cx, |lobby| &mut lobby.lobby, read);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn group(&self, rank: usize, group: &WtLobbyGroup, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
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
        let trailing: Option<AnyElement> = if group.mine {
            Some(tag(t!("watchTogether:direct.joined"), Tone::Key).into_any_element())
        } else {
            group.joinable.then(|| {
                let id = group.group_id.clone();
                let join = Button::new(("wt-lobby-join", rank), t!("watchTogether:direct.join"));
                join.variant(ButtonVariant::Soft)
                    .disabled(self.busy)
                    .on_click(cx.listener(move |lobby, _, _, cx| {
                        let intent = WatchTogetherIntent::SyncplayJoin { group_id: id.clone() };
                        lobby.run(intent, "watchTogether:direct.joinFailed", cx);
                    }))
                    .into_any_element()
            })
        };
        div()
            .flex()
            .items_center()
            .gap(px(14.0))
            .rounded(px(18.0))
            .bg(p.surface_1)
            .px(px(22.0))
            .py(px(16.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(16.0))
                            .font_weight(theme::WEIGHT_650)
                            .text_color(p.text_primary)
                            .child(name),
                    )
                    .child(rows_note(detail)),
            )
            .children(trailing)
    }

    fn create(&self, cx: &mut Context<Self>) -> Button {
        let seat = self.seat.read(cx);
        let name = seat
            .view
            .as_ref()
            .and_then(|view| view.self_name.clone())
            .unwrap_or_default();
        Button::new("wt-lobby-create", t!("watchTogether:direct.create"))
            .variant(ButtonVariant::Play)
            .icon(Icon::PlusBold)
            .disabled(self.busy)
            .on_click(cx.listener(move |lobby, _, _, cx| {
                let intent = WatchTogetherIntent::SessionCreate {
                    item_id: None,
                    group_name: t!("watchTogether:direct.defaultGroupName", name = name.clone()),
                };
                lobby.run(intent, "watchTogether:direct.createFailed", cx);
            }))
    }
}

impl Render for Lobby {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let model = self.lobby.get().cloned();
        let failed = |said: String| div().text_size(px(15.0)).text_color(p.status_error_fg).child(said);
        let list = div().mt(px(16.0)).flex().flex_col().gap(px(10.0));
        let list = match &model {
            Some(model) if model.groups.is_empty() => list.child(rows_note(t!("watchTogether:direct.noGroups"))),
            Some(model) => {
                let groups = model.groups.iter().enumerate();
                list.children(
                    groups
                        .map(|(rank, group)| self.group(rank, group, cx))
                        .collect::<Vec<_>>(),
                )
            }
            None if self.lobby.refusal().is_some() => list.child(failed(t!("watchTogether:direct.loadFailed"))),
            None => list.child(skeleton("wt-lobby-wait", px(420.0), px(72.0), px(18.0))),
        };
        let create = model
            .as_ref()
            .is_some_and(|model| model.may_create)
            .then(|| self.create(cx));
        let join_only = model.as_ref().is_some_and(|model| model.access == WtAccess::JoinOnly);
        div()
            .mt(px(44.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .child(title(t!("watchTogether:direct.groupsHeading"), TitleSize::D3))
                    .children(create),
            )
            .child(list)
            .children(self.failure.map(|key| failed(i18n::tr(key)).mt(px(12.0))))
            .when(join_only, |lobby| {
                lobby.child(rows_note(t!("watchTogether:direct.joinOnlyHint")).mt(px(12.0)))
            })
            .child(rows_note(t!("watchTogether:direct.noChatHint")).mt(px(12.0)))
    }
}
