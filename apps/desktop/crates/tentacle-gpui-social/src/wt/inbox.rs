//! La BOÎTE des invitations reçues (`InviteInboxModal.tsx`, `useInboxAutoOpen`) : une modale de 448
//! qui s'ouvre d'elle-même à l'ACCUEIL — une fois par invitation sur cet appareil, jamais par-dessus
//! une autre modale ni ailleurs (une fiche, une lecture : le compteur de la barre suffit). Les mêmes
//! gestes que le panneau (Accepter, Refuser) ; « Plus tard » la ferme ; plus rien à répondre : elle
//! se referme d'elle-même. Les invitations déjà montrées sont retenues sur l'APPAREIL par le moteur
//! (`inbox_shown`, clé `tentacle_wt_invites_shown`, comme la référence).
use std::collections::BTreeSet;

use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div,
    prelude::*, px,
};
use tentacle_client::{WatchTogetherAnswer, WatchTogetherIntent};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, modal};
use tentacle_gpui_kit::{Icon, bench, engine, icon, route, t, theme};

use super::Seat;

pub struct Inbox {
    seat: Entity<Seat>,
    _seat: Subscription,
}

impl Seat {
    /// Les invitations ont changé : la boîte s'ouvre-t-elle d'elle-même ? Une invitation déjà
    /// présentée SUR CET APPAREIL ne revient pas (le moteur la retient : `InboxClaim`).
    pub(super) fn consider_inbox(&mut self, cx: &mut Context<Self>) {
        let Some(view) = &self.view else { return };
        if !view.may_join || view.invites.is_empty() {
            return;
        }
        let fresh: Vec<String> = view
            .invites
            .iter()
            .map(|invite| invite.invite_id.clone())
            .filter(|id| !self.inbox_seen.contains(id))
            .collect();
        if fresh.is_empty() || !Self::inbox_may_open(self, cx) {
            return;
        }
        // Demandées une fois par lancement : la réponse du moteur fait foi pour l'appareil.
        self.inbox_seen.extend(fresh.iter().cloned());
        let client = engine::client(cx);
        cx.spawn(async move |seat, cx| {
            let Ok(WatchTogetherAnswer::InboxClaim(new)) =
                client.ask(WatchTogetherIntent::InboxClaim { invite_ids: fresh }).await
            else {
                return;
            };
            let _ = seat.update(cx, |seat, cx| {
                if !new.is_empty() && Self::inbox_may_open(seat, cx) {
                    seat.open_inbox(cx);
                }
            });
        })
        .detach();
    }

    /// À l'accueil seulement, jamais par-dessus une autre modale ni le panneau ouvert.
    fn inbox_may_open(&self, cx: &App) -> bool {
        route::current(cx).path == "/" && !modal::is_open(cx) && !self.open
    }

    fn open_inbox(&mut self, cx: &mut Context<Self>) {
        let seat = cx.entity();
        modal::open(cx, 448.0, move |_, cx| {
            cx.new(|cx| Inbox {
                _seat: cx.observe(&seat, |_, seat, cx| {
                    // Plus rien à répondre (ici ou ailleurs) : la boîte se referme.
                    if seat.read(cx).view.as_ref().is_none_or(|view| view.invites.is_empty()) {
                        modal::close(cx);
                    }
                    cx.notify();
                }),
                seat,
            })
            .into()
        });
    }
}

/// Les invitations déjà soumises au moteur dans ce lancement (la mémoire de l'APPAREIL est au moteur).
pub(super) type Seen = BTreeSet<String>;

impl Render for Inbox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let seat = self.seat.read(cx);
        let busy = seat.busy;
        let invites = seat.view.as_ref().map(|view| view.invites.clone()).unwrap_or_default();
        let mut list = div()
            .flex()
            .flex_col()
            .border_t_1()
            .border_color(p.border_subtle)
            .py(px(4.0));
        for (index, invite) in invites.iter().enumerate() {
            let said = match &invite.item_name {
                Some(title) => t!(
                    "watchTogether:invitedByWithItem",
                    name = invite.from_username.clone(),
                    title = title.clone()
                ),
                None => t!("watchTogether:invitedBy", name = invite.from_username.clone()),
            };
            let respond = |accept: bool| {
                let (seat, id) = (self.seat.clone(), invite.invite_id.clone());
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                    let intent = WatchTogetherIntent::SessionRespond {
                        invite_id: id.clone(),
                        accept,
                    };
                    seat.update(cx, |seat, cx| seat.ask(intent, cx));
                }
            };
            list = list.child(
                div()
                    .px(px(24.0))
                    .py(px(12.0))
                    .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .text_color(p.text_secondary)
                            .child(said),
                    )
                    .child(
                        div()
                            .mt(px(8.0))
                            .flex()
                            .gap(px(8.0))
                            .child(
                                Button::new(
                                    gpui::ElementId::Name(format!("wt-inbox-accept-{index}").into()),
                                    t!("watchTogether:accept"),
                                )
                                .variant(ButtonVariant::Solid)
                                .size(ButtonSize::Small)
                                .disabled(busy)
                                .on_click(respond(true)),
                            )
                            .child(
                                Button::new(
                                    gpui::ElementId::Name(format!("wt-inbox-decline-{index}").into()),
                                    t!("watchTogether:decline"),
                                )
                                .variant(ButtonVariant::Soft)
                                .size(ButtonSize::Small)
                                .disabled(busy)
                                .on_click(respond(false)),
                            ),
                    ),
            );
        }
        div()
            .max_h(px(640.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(24.0))
                    .pt(px(20.0))
                    .pb(px(12.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_family(theme::FONT_DISPLAY)
                            .text_size(theme::HEADING_3.size)
                            .font_weight(theme::WEIGHT_BOLD)
                            .text_color(p.text_primary)
                            .child(t!("watchTogether:invitations")),
                    )
                    .child(
                        div()
                            .id("wt-inbox-close")
                            .relative()
                            .children(bench::probe("wt.inbox.close"))
                            .mr(px(-8.0))
                            .size(px(36.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(theme::RADIUS_PILL)
                            .cursor_pointer()
                            .hover(|style| style.bg(p.fill_soft))
                            .child(icon(Icon::X, px(20.0), p.text_secondary))
                            .on_click(|_, _, cx| modal::close(cx)),
                    ),
            )
            .child(div().id("wt-inbox-list").overflow_y_scroll().child(list))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .px(px(24.0))
                    .py(px(12.0))
                    .child(
                        Button::new("wt-inbox-later", t!("watchTogether:later"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Small)
                            .on_click(|_, _, cx| modal::close(cx)),
                    ),
            )
    }
}
