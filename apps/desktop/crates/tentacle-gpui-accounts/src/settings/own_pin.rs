//! Réglages › Famille › « Mon code PIN » (`MyPinSection`, `OwnPinDialog`, `PinDialog.tsx`) : la
//! ligne dit « Code PIN actif » / « Aucun code PIN » et ouvre la fenêtre — l'actuel (pour changer
//! ou retirer un code posé), le nouveau et sa confirmation, quatre chiffres ; « Retirer » à gauche.
//! Le serveur hache et vérifie seul (`family/serverCall` › `setOwnPin`) : rien n'est gardé ici.
use std::collections::BTreeMap;

use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px};
use serde_json::{Value, json};
use tentacle_client::{DirectFamilyIntent, FamilyIntent, FamilyServerIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, InputState, modal, toast};
use tentacle_gpui_kit::{engine, t, theme};

use super::family_direct::FamilyTarget;
use crate::auth::AuthField;

/// Un refus de la Famille en mots (`familyErrorKey`) ; sinon la phrase générique.
pub(crate) fn refusal_text(code: &str) -> String {
    code.strip_prefix("family.").map_or_else(
        || t!("familyWeb:errors.generic"),
        |rest| tentacle_gpui_kit::i18n::tr(&format!("family:errors.{rest}")),
    )
}

pub struct OwnPinDialog {
    /// La famille du serveur, ou celle gardée chez Jellyfin (D-26 : le code d'un invité en direct).
    target: FamilyTarget,
    has_pin: bool,
    /// Le code d'un INVITÉ (`setGuestPin`, son identifiant et son nom) : l'actuel n'est pas exigé.
    guest: Option<(String, String)>,
    current: Entity<InputState>,
    pin: Entity<InputState>,
    confirm: Entity<InputState>,
    error: Option<SharedString>,
    pending: bool,
    /// En direct, SON code est le code LOCAL de son compte (sa clé sur l'appareil, D-26).
    direct_own: Option<String>,
}

fn digits(state: &Entity<InputState>, cx: &gpui::App) -> String {
    state
        .read(cx)
        .value()
        .chars()
        .filter(char::is_ascii_digit)
        .take(4)
        .collect()
}

impl OwnPinDialog {
    pub fn open(page: gpui::WeakEntity<super::page::SettingsPage>, has_pin: bool, cx: &mut gpui::App) {
        Self::open_then(FamilyTarget::Server(page), has_pin, None, None, cx);
    }

    /// Le code d'un invité de la Famille (`onGuestPin`).
    pub fn open_guest(target: FamilyTarget, has_pin: bool, user_id: String, name: String, cx: &mut gpui::App) {
        Self::open_then(target, has_pin, Some((user_id, name)), None, cx);
    }

    /// SON code, depuis la proposition de la connexion (K-18) : aucune page à relire ; `closed` dit sa fermeture.
    pub fn open_at_startup(closed: fn(&mut gpui::App), cx: &mut gpui::App) {
        Self::open_then(
            FamilyTarget::Server(gpui::WeakEntity::new_invalid()),
            false,
            None,
            Some(closed),
            cx,
        );
    }

    fn open_then(
        target: FamilyTarget,
        has_pin: bool,
        guest: Option<(String, String)>,
        closed: Option<fn(&mut gpui::App)>,
        cx: &mut gpui::App,
    ) {
        let direct =
            tentacle_gpui_kit::session::view(cx).is_some_and(|view| view.mode == tentacle_client::SessionMode::Direct);
        let direct_own = direct
            .then(|| crate::profiles::offer::current(cx).and_then(|offer| offer.current))
            .flatten()
            .map(|(key, _)| key)
            .filter(|_| guest.is_none());
        modal::open(cx, 480.0, move |window, cx| {
            let direct_own = direct_own.clone();
            cx.new(|cx| {
                if let Some(closed) = closed {
                    cx.on_release(move |_: &mut Self, cx| closed(cx)).detach();
                }
                let field =
                    |window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| InputState::new(window, cx).masked(true));
                Self {
                    target,
                    has_pin,
                    guest,
                    current: field(window, cx),
                    pin: field(window, cx),
                    confirm: field(window, cx),
                    error: None,
                    pending: false,
                    direct_own,
                }
            })
            .into()
        });
    }

    /// `pin` : le nouveau code, `None` pour le retirer.
    fn send(&mut self, pin: Option<String>, cx: &mut Context<Self>) {
        let current = digits(&self.current, cx);
        let require_current = self.has_pin && self.guest.is_none();
        if require_current && current.len() != 4 {
            self.error = Some(t!("family:pin.currentMissing").into());
            cx.notify();
            return;
        }
        if let Some(key) = self.direct_own.clone() {
            self.send_direct(key, pin, require_current.then_some(current), cx);
            return;
        }
        let mut body = json!({ "pin": pin.clone().map_or(Value::Null, Value::from) });
        if require_current {
            body["currentPin"] = Value::from(current);
        }
        let (route, params) = match &self.guest {
            Some((user_id, _)) => ("setGuestPin", BTreeMap::from([("userId".to_owned(), user_id.clone())])),
            None => ("setOwnPin", BTreeMap::new()),
        };
        self.pending = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        // En direct, le code d'un invité se pose dans la famille gardée chez Jellyfin.
        let direct = match (&self.target, &self.guest) {
            (FamilyTarget::Direct(_), Some((user_id, _))) => Some(DirectFamilyIntent::DirectFamilySetGuestPin {
                user_id: user_id.clone(),
                next: pin.clone(),
            }),
            _ => None,
        };
        cx.spawn(async move |dialog, cx| {
            let done = match direct {
                Some(intent) => client
                    .ask(FamilyIntent::Direct(Box::new(intent)))
                    .await
                    .map(super::family_direct::view_of),
                None => {
                    let intent = FamilyServerIntent::ServerCall {
                        name: route.to_owned(),
                        params,
                        query: BTreeMap::new(),
                        body: Some(body),
                    };
                    client.ask(FamilyIntent::Server(Box::new(intent))).await.map(|_| None)
                }
            };
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match done {
                    Ok(view) => {
                        let said = if pin.is_some() {
                            t!("familyWeb:pin.saved")
                        } else {
                            t!("familyWeb:pin.removed")
                        };
                        toast::show(cx, said);
                        modal::close(cx);
                        dialog.target.settle(view, cx);
                    }
                    Err(refused) => {
                        dialog.error = Some(dialog.target.refusal(&refused.code).into());
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    /// En direct, le code LOCAL de son compte (`family_direct::set_own_pin`).
    fn send_direct(&mut self, key: String, pin: Option<String>, current: Option<String>, cx: &mut Context<Self>) {
        self.pending = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |dialog, cx| {
            let done = super::family_direct::set_own_pin(client, key, pin.clone(), current).await;
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match done {
                    Ok(()) => {
                        toast::show(
                            cx,
                            if pin.is_some() {
                                t!("familyWeb:pin.saved")
                            } else {
                                t!("familyWeb:pin.removed")
                            },
                        );
                        modal::close(cx);
                        crate::profiles::offer::refresh(cx);
                    }
                    Err(text) => {
                        dialog.error = Some(text.into());
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let (pin, confirm) = (digits(&self.pin, cx), digits(&self.confirm, cx));
        self.error = if pin.len() != 4 {
            Some(t!("familyWeb:pin.format").into())
        } else if pin != confirm {
            Some(t!("familyWeb:pin.mismatch").into())
        } else {
            None
        };
        if self.error.is_some() {
            cx.notify();
            return;
        }
        self.send(Some(pin), cx);
    }
}

impl Render for OwnPinDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let current = (self.has_pin && self.guest.is_none()).then(|| {
            div().mt(px(20.0)).max_w(px(200.0)).child(
                AuthField::new(&self.current, "own-pin.current", t!("family:pin.currentLabel"))
                    .mono()
                    .hint(t!("family:pin.currentHint")),
            )
        });
        let buttons = div()
            .mt(px(24.0))
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.0))
            .children(self.has_pin.then(|| {
                div().flex_1().child(
                    Button::new("own-pin.remove", t!("familyWeb:myPin.remove"))
                        .variant(ButtonVariant::Danger)
                        .disabled(self.pending)
                        .on_click(cx.listener(|dialog, _, _, cx| dialog.send(None, cx))),
                )
            }))
            .child(
                Button::new("own-pin.cancel", t!("familyWeb:cancel"))
                    .variant(ButtonVariant::Soft)
                    .disabled(self.pending)
                    .on_click(|_, _, cx| modal::close(cx)),
            )
            .child(
                Button::new("own-pin.save", t!("familyWeb:pin.save"))
                    .variant(ButtonVariant::Solid)
                    .disabled(self.pending)
                    .on_click(cx.listener(|dialog, _, _, cx| dialog.save(cx))),
            );
        div()
            .p(px(24.0))
            .child(
                div()
                    .text_size(px(18.0))
                    .line_height(px(28.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    .child(match &self.guest {
                        Some((_, name)) => t!("familyWeb:pin.titleGuest", name = name.clone()),
                        None => t!("familyWeb:pin.titleSelf"),
                    }),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_tertiary)
                    .child(format!("{} {}", t!("familyWeb:pin.hint"), t!("familyWeb:pin.effect"))),
            )
            .children(current)
            .child(
                div()
                    .mt(px(20.0))
                    .grid()
                    .grid_cols(2)
                    .gap(px(16.0))
                    .child(AuthField::new(&self.pin, "own-pin.new", t!("familyWeb:pin.label")).mono())
                    .child(AuthField::new(&self.confirm, "own-pin.confirm", t!("familyWeb:pin.confirmLabel")).mono()),
            )
            .children(self.error.clone().map(|error| {
                div()
                    .mt(px(16.0))
                    .text_size(px(14.0))
                    .text_color(p.status_error_fg)
                    .child(error)
            }))
            .child(buttons)
    }
}
