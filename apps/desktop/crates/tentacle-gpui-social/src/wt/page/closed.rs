//! LA SALLE FERMÉE : pas de groupe, un groupe du compte sur un autre appareil, ou un compte qui ne peut que
//! rejoindre. L'écran est éteint, les fauteuils sont vides, un seul geste. Et les invitations reçues, en tête.
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Pixels, Styled, Window, div, px};
use tentacle_client::{WatchTogetherIntent, WtLabel, WtSessionView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::{Icon, i18n, t, theme};

use super::super::hall::{Inks, Screen, hall, plan, seat};
use super::super::rows;
use super::HallPage;
use super::view::{ABOUT, ABOVE, lead};

/// Les fauteuils d'une salle vide.
const EMPTY_SEATS: usize = 5;

/// La hauteur d'une invitation reçue, au-dessus de la salle.
const INVITE: f32 = 92.0;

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
    pub(super) fn closed(&self, view: &WtSessionView, wide: Pixels, tall: Pixels, cx: &mut Context<Self>) -> Div {
        let inks = Inks::now();
        let plan = plan(
            EMPTY_SEATS,
            f32::from(wide),
            f32::from(tall) - ABOVE - ABOUT - INVITE * view.invites.len() as f32,
        );
        let hall = hall(Screen::Waiting, EMPTY_SEATS, wide, plan, &inks, |_, width| {
            seat::empty(width, &inks)
        });
        let busy = self.seat.read(cx).busy;
        let direct = self.lobby.is_some();
        let (head, said) = match &view.elsewhere_label {
            Some(label) => (label_text(label), t!("watchTogether:hallElsewhereHint")),
            None if direct => (t!("watchTogether:hallTitle"), t!("watchTogether:direct.lobbyHint")),
            None if view.may_create => (t!("watchTogether:hallTitle"), t!("watchTogether:noGroupHint")),
            None => (t!("watchTogether:hallTitle"), t!("watchTogether:joinOnlyHint")),
        };
        let act: Option<AnyElement> = if view.elsewhere.is_some() {
            let join = Button::new("wt-join-here", t!("watchTogether:elsewhereJoinHere"))
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .icon(Icon::DoorOpen)
                .disabled(busy)
                .on_click(cx.listener(|page, _, _, cx| {
                    let seat = page.seat.clone();
                    seat.update(cx, |seat, cx| seat.ask(WatchTogetherIntent::SessionJoinHere, cx));
                }));
            Some(join.into_any_element())
        } else if view.may_create && !direct {
            let label = if busy {
                t!("watchTogether:creating")
            } else {
                t!("watchTogether:createGroup")
            };
            let name = view.self_name.clone().unwrap_or_default();
            let create = Button::new("wt-create", label)
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .icon(Icon::PlusBold)
                .disabled(busy)
                .on_click(cx.listener(move |page, _, _, cx| {
                    let intent = WatchTogetherIntent::SessionCreate {
                        item_id: None,
                        group_name: name.clone(),
                    };
                    let seat = page.seat.clone();
                    seat.update(cx, |seat, cx| seat.ask(intent, cx));
                }));
            Some(create.into_any_element())
        } else {
            None
        };
        div()
            .child(hall)
            .child(
                div()
                    .mt(px(26.0))
                    .child(title(head, TitleSize::D1).max_width(wide))
                    .child(lead(said))
                    .children(act.map(|act| div().mt(px(20.0)).flex().child(act))),
            )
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
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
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
