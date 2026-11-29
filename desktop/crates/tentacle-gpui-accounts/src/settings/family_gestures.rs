//! Les gestes de la Famille qui se CONFIRMENT (`FamilySection.tsx`, `LeaveSection.tsx`,
//! `AccountSections.tsx` › `DissolveSection`) : retirer un membre, supprimer un invité, quitter la
//! famille (un membre), la dissoudre (le propriétaire, après la case « Je comprends… »). Le dialogue
//! est celui du kit (`confirm_dialog`) ; le serveur juge (`family/serverCall`), la famille se relit.
use std::collections::BTreeMap;

use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, WeakEntity, div, prelude::*, px};
use serde_json::{Value, json};
use tentacle_client::{FamilyIntent, FamilyServerIntent};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, ConfirmDialog, ConfirmSpec, confirm_dialog, modal, toast,
};
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use super::page::SettingsPage;

/// Une route de la Famille, puis la famille relue ; un refus se dit dans un avis.
fn call(
    page: WeakEntity<SettingsPage>,
    dialog: &WeakEntity<ConfirmDialog>,
    name: &'static str,
    params: BTreeMap<String, String>,
    body: Option<Value>,
    cx: &mut gpui::App,
) {
    dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let intent = FamilyServerIntent::ServerCall {
            name: name.to_owned(),
            params,
            query: BTreeMap::new(),
            body,
        };
        let done = client.ask(FamilyIntent::Server(Box::new(intent))).await;
        cx.update(|cx| {
            modal::close(cx);
            if let Err(refused) = done {
                toast::show(cx, super::own_pin::refusal_text(&refused.code));
            }
            page.update(cx, |page, cx| page.reload_family(cx)).ok();
        });
    })
    .detach();
}

fn spec(title: String, message: String, confirm: String) -> ConfirmSpec {
    ConfirmSpec {
        title: title.into(),
        message: message.into(),
        confirm: confirm.into(),
        cancel: t!("familyWeb:cancel").into(),
        danger: true,
    }
}

impl SettingsPage {
    /// « Code PIN » d'un invité (`onGuestPin`) : poser, changer ou retirer son code, sans l'actuel.
    pub(super) fn guest_pin_button(&self, profile: &Value, cx: &mut Context<Self>) -> Option<AnyElement> {
        let found = self.docs.family.get()?.as_ref()?;
        let user_id = profile["userId"].as_str()?.to_owned();
        let reading = found
            .reading
            .profiles
            .iter()
            .find(|reading| reading.user_id.eq_ignore_ascii_case(&user_id))?;
        let allowed = profile["kind"].as_str() == Some("guest") && reading.actions.pin;
        // Un membre mineur : ses bibliothèques, mêmes droits que son contrôle parental.
        let minor = reading.role_actions.member_parental;
        let personal = found.overview["account"]["personalSession"].as_bool() == Some(true);
        if !allowed && !(minor && personal) {
            return None;
        }
        let name = profile["name"].as_str().unwrap_or_default().to_owned();
        let has_pin = profile["hasPin"].as_bool() == Some(true);
        let page = cx.entity().downgrade();
        let (pin_page, pin_user, pin_name) = (page.clone(), user_id.clone(), name.clone());
        let button = allowed.then(|| {
            Button::new(
                SharedString::from(format!("family-pin-{user_id}")),
                t!("familyWeb:owned.setPin"),
            )
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| {
                super::own_pin::OwnPinDialog::open_guest(
                    super::family_direct::FamilyTarget::Server(pin_page.clone()),
                    has_pin,
                    pin_user.clone(),
                    pin_name.clone(),
                    cx,
                )
            })
        });
        // « Bibliothèques » (`onLibraries`) : en session personnelle, mêmes droits que son code.
        let libraries = personal.then(|| {
            Button::new(
                SharedString::from(format!("family-libraries-{user_id}")),
                t!("familyWeb:libraries.open"),
            )
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| {
                super::libraries_dialog::LibrariesDialog::open(page.clone(), user_id.clone(), name.clone(), cx)
            })
        });
        Some(
            div()
                .flex()
                .gap(px(8.0))
                .children(button)
                .children(libraries)
                .into_any_element(),
        )
    }

    /// « Retirer » (un membre) ou « Supprimer » (un invité) sous la ligne d'un profil.
    pub(super) fn remove_button(&self, profile: &Value, cx: &mut Context<Self>) -> Option<AnyElement> {
        let found = self.docs.family.get()?.as_ref()?;
        let user_id = profile["userId"].as_str()?.to_owned();
        let allowed = found
            .reading
            .profiles
            .iter()
            .find(|reading| reading.user_id.eq_ignore_ascii_case(&user_id))
            .is_some_and(|reading| reading.actions.remove);
        if !allowed {
            return None;
        }
        let guest = profile["kind"].as_str() == Some("guest");
        let name = profile["name"].as_str().unwrap_or_default().to_owned();
        let page = cx.entity().downgrade();
        let label = if guest {
            t!("familyWeb:owned.delete")
        } else {
            t!("familyWeb:owned.remove")
        };
        let button = Button::new(SharedString::from(format!("family-remove-{user_id}")), label)
            .variant(ButtonVariant::Danger)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| {
                let (title, body, action, route) = if guest {
                    (
                        t!("familyWeb:confirm.deleteGuestTitle", name = name),
                        t!("familyWeb:confirm.deleteGuestBody"),
                        t!("familyWeb:confirm.deleteGuestAction"),
                        "deleteGuest",
                    )
                } else {
                    (
                        t!("familyWeb:confirm.removeTitle", name = name),
                        t!("familyWeb:confirm.removeBody"),
                        t!("familyWeb:confirm.removeAction"),
                        "removeMember",
                    )
                };
                let (page, user_id) = (page.clone(), user_id.clone());
                confirm_dialog(cx, spec(title, body, action), move |dialog, _, cx| {
                    let params = BTreeMap::from([("userId".to_owned(), user_id.clone())]);
                    call(page.clone(), dialog, route, params, None, cx);
                });
            });
        Some(div().mt(px(8.0)).flex().child(button).into_any_element())
    }

    /// La ligne « Quitter la famille » (un membre) ou « Dissoudre » (le propriétaire, case cochée).
    pub(super) fn leave_control(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let found = self.docs.family.get()?.as_ref()?;
        let family = &found.overview["family"];
        if family.is_null() {
            return None;
        }
        let page = cx.entity().downgrade();
        if family["role"].as_str() == Some("member") {
            let family_id = family["id"].as_str()?.to_owned();
            let owner = family["owner"]["name"].as_str().unwrap_or_default().to_owned();
            let button = Button::new("family-leave", t!("familyWeb:shared.leave"))
                .variant(ButtonVariant::Danger)
                .size(ButtonSize::Small)
                .on_click(move |_, _, cx| {
                    let (page, family_id) = (page.clone(), family_id.clone());
                    let words = spec(
                        t!("familyWeb:confirm.leaveTitle", owner = owner),
                        t!("familyWeb:confirm.leaveBody"),
                        t!("familyWeb:confirm.leaveAction"),
                    );
                    confirm_dialog(cx, words, move |dialog, _, cx| {
                        let params = BTreeMap::from([("familyId".to_owned(), family_id.clone())]);
                        call(page.clone(), dialog, "leave", params, None, cx);
                    });
                });
            return Some(div().flex().child(button).into_any_element());
        }
        let p = theme::palette();
        let checked = self.dissolve_understood;
        let check = div()
            .id("family-dissolve-check")
            .flex()
            .items_center()
            .gap(px(10.0))
            .cursor_pointer()
            .text_size(px(13.0))
            .text_color(p.text_secondary)
            .child(
                div()
                    .size(px(18.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_SM)
                    .map(|square| {
                        if checked {
                            square
                                .bg(p.status_error_fg)
                                .child(icon(Icon::CheckBold, px(12.0), p.surface_1))
                        } else {
                            square.border(px(1.5)).border_color(p.fill_strong)
                        }
                    }),
            )
            .child(t!("familyWeb:confirm.dissolveCheck"))
            .on_click(cx.listener(|page, _, _, cx| {
                page.dissolve_understood = !page.dissolve_understood;
                cx.notify();
            }));
        let button = Button::new("family-dissolve", t!("familyWeb:danger.dissolve"))
            .variant(ButtonVariant::Danger)
            .size(ButtonSize::Small)
            .disabled(!checked)
            .on_click(move |_, _, cx| {
                let page = page.clone();
                let words = spec(
                    t!("familyWeb:confirm.dissolveTitle"),
                    t!("familyWeb:confirm.dissolveBody"),
                    t!("familyWeb:confirm.dissolveAction"),
                );
                confirm_dialog(cx, words, move |dialog, _, cx| {
                    let body = Some(json!({ "confirm": "dissolve" }));
                    call(page.clone(), dialog, "dissolve", BTreeMap::new(), body, cx);
                });
            });
        Some(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(12.0))
                .child(check)
                .child(button)
                .into_any_element(),
        )
    }
}
