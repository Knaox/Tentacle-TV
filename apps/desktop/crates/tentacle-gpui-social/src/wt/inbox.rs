//! La BOÎTE des invitations reçues (`InviteInboxModal.tsx`, `useInboxAutoOpen`) : une modale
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
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, modal, title};
use tentacle_gpui_kit::{engine, route, t};

use super::{Seat, rows};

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

    /// À l'accueil seulement, jamais par-dessus une autre modale.
    fn inbox_may_open(&self, cx: &App) -> bool {
        route::current(cx).path == "/" && !modal::is_open(cx)
    }

    fn open_inbox(&mut self, cx: &mut Context<Self>) {
        let seat = cx.entity();
        modal::open(cx, 480.0, move |_, cx| {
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
        let seat = self.seat.read(cx);
        let busy = seat.busy;
        let invites = seat.view.as_ref().map(|view| view.invites.clone()).unwrap_or_default();
        let lines = invites.iter().map(|invite| {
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
            rows::invite("wt-inbox", invite, busy, respond)
        });
        let lines: Vec<_> = lines.collect();
        div()
            .max_h(px(640.0))
            .p(px(26.0))
            .flex()
            .flex_col()
            .child(title(t!("watchTogether:invitations"), TitleSize::D2).max_width(px(400.0)))
            .child(
                div()
                    .id("wt-inbox-list")
                    .mt(px(20.0))
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .children(lines),
            )
            .child(
                div().mt(px(20.0)).flex().justify_end().child(
                    Button::new("wt-inbox-later", t!("watchTogether:later"))
                        .variant(ButtonVariant::Ghost)
                        .on_click(|_, _, cx| modal::close(cx)),
                ),
            )
    }
}
