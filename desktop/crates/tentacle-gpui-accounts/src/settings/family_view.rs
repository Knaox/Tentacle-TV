//! La famille lue, en carte (`FamilySection.tsx`) : sous chaque ligne, son droit, le rôle « Parent »
//! d'un membre, puis ses gestes (« Contrôle parental », « Code PIN », « Bibliothèques », retirer) ;
//! au pied, « Inviter un compte » et « Ajouter un invité ».
use gpui::{AnyElement, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::ServerFamily;
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::family_card::{family_card, short_date};
use super::page::SettingsPage;

impl SettingsPage {
    /// Le titre, la phrase et la liste de la famille, une fois lue (avec un serveur).
    pub(super) fn family_view(
        &self,
        cx: &mut gpui::Context<Self>,
    ) -> Option<(SharedString, Option<SharedString>, AnyElement)> {
        let found = self.docs.family.get()?.as_ref()?.clone();
        let viewer = tentacle_gpui_kit::session::view(cx)
            .map(|view| view.user_id)
            .unwrap_or_default();
        let profiles = found.overview["family"]["profiles"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let rights = profiles
            .iter()
            .map(|profile| {
                let right = self.right_block(&found, profile, cx);
                let role = self.role_block(&found, profile, cx);
                let parental = self.parental_button(&found, profile, cx);
                let remove = self.remove_button(profile, cx);
                let pin = self.guest_pin_button(profile, cx);
                let gestures = parental.is_some() || pin.is_some() || remove.is_some();
                (right.is_some() || role.is_some() || gestures).then(|| {
                    div()
                        .children(right)
                        .children(role)
                        .when(gestures, |block| {
                            block.child(
                                div()
                                    .mt(px(8.0))
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(8.0))
                                    .children(parental)
                                    .children(pin)
                                    .children(remove),
                            )
                        })
                        .into_any_element()
                })
            })
            .collect();
        let (title, caption, list) = family_card(&found, &viewer, rights, cx);
        let page = cx.entity().downgrade();
        // « Inviter un compte » (`showInvite` : session personnelle, la famille le permet).
        let personal = found.overview["account"]["personalSession"].as_bool() == Some(true);
        let invite_page = page.clone();
        let invite = (personal && found.reading.growth.invite).then(|| {
            // `BRAND_BUTTON` = `btn btn-solid` : l'action principale, NEUTRE (le dégradé du logo est
            // réservé à la lecture) — D-43, l'ancien violet.
            Button::new("settings.family.invite", t!("familyWeb:owned.invite"))
                .variant(ButtonVariant::Solid)
                .icon(Icon::UserPlus)
                .disabled(found.reading.actions.invite.is_some())
                .on_click(move |_, _, cx| super::invite_dialog::InviteDialog::open(invite_page.clone(), cx))
        });
        // « Ajouter un invité » (la session gère, la famille le permet) ; grisé s'il est refusé.
        let add = found.reading.growth.add_guest.then(|| {
            Button::new("settings.family.addGuest", t!("familyWeb:owned.addGuest"))
                .variant(ButtonVariant::Soft)
                .disabled(found.reading.actions.add_guest.is_some())
                .on_click(move |_, _, cx| {
                    super::guest_dialog::GuestDialog::open(super::family_direct::FamilyTarget::Server(page.clone()), cx)
                })
        });
        // « Invitations reçues » : sans famille, en session personnelle (`IncomingInvitationsSection`).
        let incoming = (personal && found.overview["family"].is_null()).then(|| incoming_rows(&found));
        let list = div()
            .children(incoming.flatten())
            .child(list)
            .when(invite.is_some() || add.is_some(), |list| {
                list.child(
                    div()
                        .px(px(16.0))
                        .py(px(12.0))
                        .border_t_1()
                        .border_color(theme::palette().border_subtle)
                        .child(div().flex().gap(px(8.0)).children(invite).children(add)),
                )
            })
            .into_any_element();
        Some((title, caption, list))
    }
}

/// Les invitations auxquelles on peut répondre : « Répondre » rouvre l'AFFICHE (`family_invite`).
fn incoming_rows(found: &ServerFamily) -> Option<Div> {
    let p = theme::palette();
    let rows: Vec<Div> = found.overview["incoming"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| {
            item["id"]
                .as_str()
                .is_some_and(|id| found.reading.answerable_invitations.iter().any(|known| known == id))
        })
        .map(|item| {
            let id = item["id"].as_str().unwrap_or_default().to_owned();
            let owner = item["ownerName"].as_str().unwrap_or_default().to_owned();
            let expires = short_date(item["expiresAt"].as_str().unwrap_or_default());
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .px(px(16.0))
                .py(px(12.0))
                .border_b_1()
                .border_color(p.border_subtle)
                .child(
                    div()
                        .size(px(36.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.accent_soft)
                        .child(icon(Icon::EnvelopeSimple, px(17.0), p.accent)),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(theme::WEIGHT_MEDIUM)
                                .text_color(p.text_primary)
                                .child(t!("familyWeb:incoming.row", owner = owner)),
                        )
                        .child(
                            div()
                                .mt(px(2.0))
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(t!("familyWeb:incoming.expires", date = expires)),
                        ),
                )
                .child(
                    Button::new(
                        SharedString::from(format!("family-incoming-{id}")),
                        t!("familyWeb:incoming.open"),
                    )
                    .variant(ButtonVariant::Solid)
                    .on_click(move |_, _, cx| crate::family_invite::request(id.clone(), cx)),
                )
        })
        .collect();
    (!rows.is_empty()).then(|| {
        div()
            .child(
                div()
                    .px(px(16.0))
                    .pt(px(12.0))
                    .pb(px(4.0))
                    .text_size(px(12.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(t!("familyWeb:incoming.title")),
            )
            .children(rows)
    })
}
