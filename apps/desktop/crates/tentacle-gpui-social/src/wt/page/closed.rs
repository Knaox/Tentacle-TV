//! LA SALLE FERMÉE : pas de groupe, un groupe du compte sur un autre appareil, ou un compte qui ne peut que
//! rejoindre. L'écran montre déjà de quoi regarder, ma place est prise et ceux qu'on pourrait inviter attendent
//! autour : prendre un titre, inviter quelqu'un ou créer le groupe ouvre la salle. Les invitations reçues, en tête.
use gpui::{AnyElement, App, Context, Div, ParentElement, Pixels, Styled, Window, div, px};
use tentacle_client::{WatchTogetherIntent, WtAvatarFace, WtInviteCandidate, WtLabel, WtSessionView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::{Icon, i18n, session, t, theme};

use super::super::hall::{Inks, Screen, hall, plan, seat};
use super::super::rows;
use super::HallPage;
use super::guests;
use super::view::{ABOUT, ABOVE, ASKING, lead};

/// Les fauteuils d'une salle vide.
const EMPTY_SEATS: usize = 5;

/// La hauteur d'une invitation reçue, au-dessus de la salle.
const INVITE: f32 = 92.0;

/// Mon visage hors d'un groupe : la photo du compte, sinon mon initiale.
fn my_face(view: &WtSessionView, cx: &App) -> WtAvatarFace {
    WtAvatarFace {
        photo: session::account_photo(cx),
        ..WtAvatarFace::of(view.self_name.as_deref().unwrap_or_default())
    }
}

/// Un libellé du moteur, dans la langue de l'app (sa clé vient sans son espace).
pub(in crate::wt) fn label_text(label: &WtLabel) -> String {
    let params: Vec<(&str, String)> = label
        .params
        .iter()
        .flatten()
        .map(|(name, value)| (*name, value.as_str().map_or_else(|| value.to_string(), str::to_owned)))
        .collect();
    i18n::tr_with(&format!("watchTogether:{}", label.key), &params)
}

impl HallPage {
    /// Ma place, ceux qu'on pourrait inviter, puis des fauteuils vides.
    fn closed_seats(
        &self,
        view: &WtSessionView,
        guests: &[WtInviteCandidate],
        rank: usize,
        width: f32,
        cx: &App,
    ) -> AnyElement {
        let inks = Inks::now();
        if rank == 0 {
            return seat::seat(
                seat::Seated {
                    id: "me".to_owned(),
                    name: t!("watchTogether:you"),
                    state: t!("watchTogether:seatReady"),
                    face: my_face(view, cx),
                    ring: None,
                    faded: false,
                    kick: None,
                },
                width,
                &inks,
            );
        }
        match guests.get(rank - 1) {
            Some(guest) => seat::beckon(
                &guest.user.id,
                guest.user.name.clone(),
                &guest.face,
                width,
                &inks,
                self.beckons(&guest.user),
            ),
            None => seat::empty(width, &inks),
        }
    }

    /// Le geste principal de la salle fermée : la rejoindre d'ici, ou l'ouvrir.
    fn opening(&self, view: &WtSessionView, cx: &mut Context<Self>) -> Option<Button> {
        let busy = self.seat.read(cx).busy;
        let intent = if view.elsewhere.is_some() {
            WatchTogetherIntent::SessionJoinHere
        } else if view.may_create && self.lobby.is_none() {
            WatchTogetherIntent::SessionCreate {
                item_id: None,
                group_name: guests::group_name(view),
            }
        } else {
            return None;
        };
        let button = match &intent {
            WatchTogetherIntent::SessionJoinHere => {
                Button::new("wt-join-here", t!("watchTogether:elsewhereJoinHere")).icon(Icon::DoorOpen)
            }
            _ if busy => Button::new("wt-create", t!("watchTogether:creating")).icon(Icon::PlusBold),
            _ => Button::new("wt-create", t!("watchTogether:createGroup")).icon(Icon::PlusBold),
        };
        let act = cx.listener(move |page: &mut Self, _: &gpui::ClickEvent, _, cx| {
            let intent = intent.clone();
            page.seat.clone().update(cx, |seat, cx| seat.ask(intent, cx));
        });
        Some(
            button
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .disabled(busy)
                .on_click(act),
        )
    }

    pub(super) fn closed(&self, view: &WtSessionView, wide: Pixels, tall: Pixels, cx: &mut Context<Self>) -> Div {
        let inks = Inks::now();
        let below = if view.elsewhere.is_some() { ABOUT } else { ASKING };
        let plan = plan(
            EMPTY_SEATS,
            f32::from(wide),
            f32::from(tall) - ABOVE - below - INVITE * view.invites.len() as f32,
        );
        let guests = self.guests(view, EMPTY_SEATS - 1);
        // Un groupe ailleurs : ce n'est pas ici qu'on choisit.
        let screen = if view.elsewhere.is_some() {
            Screen::Waiting
        } else {
            self.idea_screen()
        };
        let hall = hall(screen, EMPTY_SEATS, wide, plan, &inks, |rank, width| {
            self.closed_seats(view, &guests, rank, width, cx)
        });
        let (head, said) = match &view.elsewhere_label {
            Some(label) => (label_text(label), t!("watchTogether:hallElsewhereHint")),
            None if view.may_create => (t!("watchTogether:hallTitle"), t!("watchTogether:hallClosedHint")),
            None => (t!("watchTogether:hallTitle"), t!("watchTogether:joinOnlyHint")),
        };
        let opening = self.opening(view, cx);
        // Prendre un titre ouvre la salle, avec lui au programme.
        let ideas = (view.may_create && view.elsewhere.is_none())
            .then(|| {
                let (seat, name) = (self.seat.clone(), guests::group_name(view));
                self.tiles(wide, cx, move |item_id| {
                    let (seat, name) = (seat.clone(), name.clone());
                    move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                        let intent = WatchTogetherIntent::SessionCreate {
                            item_id: Some(item_id.clone()),
                            group_name: name.clone(),
                        };
                        seat.update(cx, |seat, cx| {
                            if !seat.busy {
                                seat.ask(intent, cx);
                            }
                        });
                    }
                })
            })
            .flatten();
        div()
            .child(hall)
            .child(
                div()
                    .mt(px(26.0))
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .justify_between()
                    .gap(px(18.0))
                    .child(
                        div()
                            .child(title(head, TitleSize::D1).max_width(wide))
                            .child(lead(said)),
                    )
                    .children(opening),
            )
            .children(ideas.map(|ideas| ideas.mt(px(20.0))))
            .children(self.lobby.clone())
    }

    /// Les invitations reçues, au-dessus de la salle.
    pub(super) fn invites(&self, view: &WtSessionView, cx: &mut Context<Self>) -> Option<Div> {
        if view.invites.is_empty() {
            return None;
        }
        let busy = self.seat.read(cx).busy;
        let cards = view.invites.iter().map(|invite| {
            let respond = |accept: bool| {
                let (seat, invite_id) = (self.seat.clone(), invite.invite_id.clone());
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    let intent = WatchTogetherIntent::SessionRespond {
                        invite_id: invite_id.clone(),
                        accept,
                    };
                    seat.update(cx, |seat, cx| seat.ask(intent, cx));
                }
            };
            div()
                .rounded(px(18.0))
                .bg(theme::palette().surface_1)
                .px(px(22.0))
                .py(px(16.0))
                .child(rows::invite("wt-page", invite, busy, respond))
        });
        Some(
            div()
                .mb(px(20.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .children(cards.collect::<Vec<_>>()),
        )
    }
}
