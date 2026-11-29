//! « Inviter un compte » (`InviteDialog.tsx`), le propriétaire seul : TOUS les comptes du serveur
//! affichés d'emblée (`family/candidates`), la saisie affine (300 ms après la dernière touche) ; un
//! compte déjà dans une famille ou qu'une invitation attend est grisé avec sa raison
//! (`candidate_view` du moteur) et ne s'invite pas ; « Inviter » envoie (`invite`), l'avis le dit.
//! Écart : les comptes ont leur initiale, pas leur photo.
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Task,
    WeakEntity, Window, div, prelude::*, px,
};
use serde_json::{Value, json};
use tentacle_client::{FamilyAnswer, FamilyIntent, FamilyServerAnswer, FamilyServerIntent, candidate_view};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputEvent, InputState, modal, toast};
use tentacle_gpui_kit::{Icon, engine, i18n, t, theme};

use crate::auth::AuthField;

pub struct InviteDialog {
    page: WeakEntity<super::page::SettingsPage>,
    query: Entity<InputState>,
    /// `None` : la liste se lit ; `Some(Err)` : refusée.
    candidates: Option<Result<Vec<Value>, ()>>,
    sent: BTreeSet<String>,
    error: Option<SharedString>,
    pending: bool,
    _typing: Subscription,
    _search: Option<Task<()>>,
}

fn call(name: &str, query: BTreeMap<String, String>, body: Option<Value>) -> FamilyIntent {
    FamilyIntent::Server(Box::new(FamilyServerIntent::ServerCall {
        name: name.to_owned(),
        params: BTreeMap::new(),
        query,
        body,
    }))
}

impl InviteDialog {
    pub fn open(page: WeakEntity<super::page::SettingsPage>, cx: &mut gpui::App) {
        modal::open(cx, 480.0, move |window, cx| {
            cx.new(|cx| {
                let query =
                    cx.new(|cx| InputState::new(window, cx).placeholder(t!("familyWeb:invite.searchPlaceholder")));
                let typing = cx.subscribe(&query, |dialog: &mut Self, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        dialog.search(Duration::from_millis(300), cx);
                    }
                });
                let mut dialog = Self {
                    page,
                    query,
                    candidates: None,
                    sent: BTreeSet::new(),
                    error: None,
                    pending: false,
                    _typing: typing,
                    _search: None,
                };
                dialog.search(Duration::ZERO, cx);
                dialog
            })
            .into()
        });
    }

    /// Relit les candidats après `delay` (une nouvelle frappe annule la lecture d'avant).
    fn search(&mut self, delay: Duration, cx: &mut Context<Self>) {
        let text = self.query.read(cx).value().trim().to_owned();
        let client = engine::client(cx);
        self._search = Some(cx.spawn(async move |dialog, cx| {
            cx.background_executor().timer(delay).await;
            let query = if text.is_empty() {
                BTreeMap::new()
            } else {
                BTreeMap::from([("q".to_owned(), text)])
            };
            let read = match client.ask(call("candidates", query, None)).await {
                Ok(FamilyAnswer::Server(FamilyServerAnswer::ServerCall(Value::Array(list)))) => Ok(list),
                Ok(FamilyAnswer::Server(FamilyServerAnswer::ServerCall(Value::Null))) => Ok(Vec::new()),
                _ => Err(()),
            };
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.candidates = Some(read);
                cx.notify();
            });
        }));
    }

    fn send(&mut self, user_id: String, name: String, cx: &mut Context<Self>) {
        if self.pending {
            return;
        }
        self.pending = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |dialog, cx| {
            let done = client
                .ask(call("invite", BTreeMap::new(), Some(json!({ "userId": user_id }))))
                .await;
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match done {
                    Ok(_) => {
                        dialog.sent.insert(user_id);
                        toast::show(cx, t!("familyWeb:invite.sent", name = name));
                        dialog.page.update(cx, |page, cx| page.reload_family(cx)).ok();
                    }
                    Err(refused) => dialog.error = Some(super::own_pin::refusal_text(&refused.code).into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn row(&self, candidate: &Value, last: bool, cx: &mut Context<Self>) -> gpui::Div {
        let p = theme::palette();
        let text = |key: &str| candidate[key].as_str().unwrap_or("").to_owned();
        let (user_id, name) = (text("userId"), text("name"));
        let view = candidate_view(candidate["status"].as_str());
        let done = self.sent.contains(&user_id);
        let initial = name
            .chars()
            .next()
            .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().collect());
        let button = view.invitable.then(|| {
            let (id, who) = (user_id.clone(), name.clone());
            Button::new(
                SharedString::from(format!("family.invite.{user_id}")),
                t!("familyWeb:invite.send"),
            )
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .disabled(done || self.pending)
            .on_click(cx.listener(move |dialog, _, _, cx| dialog.send(id.clone(), who.clone(), cx)))
        });
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(16.0))
            .py(px(10.0))
            .when(!last, |row| row.border_b_1().border_color(p.border_subtle))
            .child(
                div()
                    .size(px(32.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.surface_4)
                    .text_size(px(13.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    .when(!view.invitable, |round| round.opacity(0.5))
                    .child(initial),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(14.0))
                            .font_weight(theme::WEIGHT_MEDIUM)
                            .text_color(if view.invitable {
                                p.text_primary
                            } else {
                                p.text_tertiary
                            })
                            .child(name),
                    )
                    .children(view.note_key.map(|key| {
                        div()
                            .text_size(px(12.0))
                            .text_color(p.text_quaternary)
                            .child(i18n::tr(key))
                    })),
            )
            .children(button)
    }
}

impl Render for InviteDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let typed = self.query.read(cx).value().trim().to_owned();
        let body = match &self.candidates {
            None => div().h(px(120.0)),
            Some(Err(())) => div()
                .px(px(16.0))
                .py(px(24.0))
                .flex()
                .justify_center()
                .text_size(px(14.0))
                .text_color(p.status_error_fg)
                .child(t!("familyWeb:invite.loadError")),
            Some(Ok(list)) if list.is_empty() => div()
                .px(px(16.0))
                .py(px(24.0))
                .flex()
                .justify_center()
                .text_size(px(14.0))
                .text_color(p.text_tertiary)
                .child(if typed.is_empty() {
                    t!("familyWeb:invite.empty")
                } else {
                    t!("familyWeb:invite.noMatch", query = typed)
                }),
            Some(Ok(list)) => {
                let list = list.clone();
                let count = list.len();
                div().children(
                    list.iter()
                        .enumerate()
                        .map(|(index, candidate)| self.row(candidate, index + 1 == count, cx))
                        .collect::<Vec<_>>(),
                )
            }
        };
        div()
            .p(px(24.0))
            .flex()
            .flex_col()
            .max_h(px(640.0))
            .child(
                div()
                    .text_size(px(18.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    .child(t!("familyWeb:invite.title")),
            )
            .child(
                div()
                    .mt(px(16.0))
                    .child(AuthField::search(&self.query, "family.invite.search").icon(Icon::MagnifyingGlass)),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(12.0))
                    .line_height(px(19.5))
                    .text_color(p.text_tertiary)
                    .child(t!("familyWeb:invite.hint")),
            )
            .child(
                div()
                    .id("family.invite.list")
                    .mt(px(16.0))
                    .min_h(px(120.0))
                    .flex_1()
                    .overflow_y_scroll()
                    .rounded(theme::RADIUS_XL)
                    .bg(p.surface_2)
                    .child(body),
            )
            .children(self.error.clone().map(|error| {
                div()
                    .mt(px(12.0))
                    .text_size(px(14.0))
                    .text_color(p.status_error_fg)
                    .child(error)
            }))
            .child(
                div().mt(px(20.0)).flex().justify_end().child(
                    Button::new("family.invite.close", t!("familyWeb:close"))
                        .variant(ButtonVariant::Soft)
                        .on_click(|_, _, cx| modal::close(cx)),
                ),
            )
    }
}
