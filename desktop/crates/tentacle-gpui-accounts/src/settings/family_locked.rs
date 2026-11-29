//! Réglages › Famille quand le serveur ne la montre pas à CETTE session (`SettingsFamily.tsx`) :
//! en séance d'un PROFIL dont la gestion est fermée (`family.manage_locked`), la carte « Gestion
//! verrouillée » (`ManageUnlockCard.tsx`) — SON code la rouvre, le serveur le vérifie seul
//! (`tvManageUnlock`), le code ne vit que dans ce champ ; un profil sans code apprend qu'il lui en
//! faut un (`family.manage_pin_required`) ; « Voir en tant que » : la Famille n'est pas lisible.
use std::collections::BTreeMap;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use serde_json::json;
use tentacle_client::{FamilyIntent, FamilyServerIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::engine::{self, Loadable};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::page::SettingsPage;
use crate::auth::AuthField;

/// Un avis (`Notice`) : une phrase sur `--surface-2`.
fn notice(text: String) -> AnyElement {
    let p = theme::palette();
    div()
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .px(px(16.0))
        .py(px(12.0))
        .text_size(px(14.0))
        .line_height(px(22.0))
        .text_color(p.text_secondary)
        .child(text)
        .into_any_element()
}

impl SettingsPage {
    /// Ce que la ligne des profils montre quand la Famille est refusée à cette session.
    pub(super) fn family_refusal(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Loadable::Failed(refused) = self.docs.family.state() else {
            return None;
        };
        match refused.code.as_str() {
            "family.personal_session_required" => Some(notice(t!("familyWeb:notice.personalOnly"))),
            "family.manage_pin_required" => Some(notice(t!("family:errors.manage_pin_required"))),
            "family.manage_locked" => Some(self.manage_unlock(cx)),
            _ => None,
        }
    }

    fn manage_unlock(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let error = self.manage_error.clone();
        div()
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .p(px(20.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_size(px(14.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(icon(Icon::Lock, px(16.0), p.text_tertiary))
                    .child(t!("familyWeb:manageUnlock.title")),
            )
            .child(
                div()
                    .mt(px(4.0))
                    .text_size(px(14.0))
                    .line_height(px(22.0))
                    .text_color(p.text_tertiary)
                    .child(t!("familyWeb:manageUnlock.body")),
            )
            .child(
                div()
                    .mt(px(16.0))
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .gap(px(8.0))
                    .child(div().w(px(160.0)).child(AuthField::new(
                        &self.manage_pin.state,
                        "family.manageUnlock.pin",
                        t!("familyWeb:manageUnlock.label"),
                    )))
                    .child(
                        Button::new("family.manageUnlock.submit", t!("familyWeb:manageUnlock.submit"))
                            .variant(ButtonVariant::Solid)
                            .disabled(self.manage_busy)
                            .on_click(cx.listener(|page, _, window, cx| page.unlock_manage(window, cx))),
                    ),
            )
            .children(error.map(|error| {
                div()
                    .mt(px(12.0))
                    .text_size(px(14.0))
                    .text_color(p.status_error_fg)
                    .child(error)
            }))
            .into_any_element()
    }

    /// « Déverrouiller » : quatre chiffres, puis le serveur juge ; la Famille se relit.
    fn unlock_manage(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let pin = self.manage_pin.value(cx);
        if pin.len() != 4 || !pin.bytes().all(|b| b.is_ascii_digit()) {
            self.manage_error = Some(t!("familyWeb:pin.format"));
            cx.notify();
            return;
        }
        self.manage_error = None;
        self.manage_busy = true;
        // Le code ne reste nulle part : le champ se vide aussitôt.
        self.manage_pin
            .state
            .update(cx, |state, cx| state.set_value("", window, cx));
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = FamilyServerIntent::ServerCall {
                name: "tvManageUnlock".to_owned(),
                params: BTreeMap::new(),
                query: BTreeMap::new(),
                body: Some(json!({ "pin": pin })),
            };
            let done = client.ask(FamilyIntent::Server(Box::new(intent))).await;
            let _ = page.update(cx, |page, cx| {
                page.manage_busy = false;
                match done {
                    Ok(_) => page.reload_family(cx),
                    Err(refused) => page.manage_error = Some(super::own_pin::refusal_text(&refused.code)),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
