//! « Bibliothèques de … » (`FamilyLibrariesDialog.tsx`, serveur 1.30.0) : ce qu'un invité voit dans la
//! médiathèque — « Toutes les bibliothèques » (celles qui viendront comprises) ou une liste ;
//! « Enregistrer » envoie la liste ENTIÈRE (`setProfileLibraries`), le serveur l'écrit dans la
//! politique Jellyfin du profil, jamais plus large que son plafond. Le brouillon suit
//! `familyLibrariesModel.ts` : au moins une, et rien à envoyer s'il n'a pas changé.
//! Ouvert pour un invité (mêmes droits que son code) ou un membre mineur (ceux de son contrôle parental).
use std::collections::BTreeMap;

use gpui::{
    AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled, WeakEntity, Window, div, prelude::*,
    px,
};
use serde_json::{Value, json};
use tentacle_client::{FamilyAnswer, FamilyIntent, FamilyServerAnswer, FamilyServerIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal, toast};
use tentacle_gpui_kit::{engine, t, theme};

/// `None` : toutes ; une liste : celles-là seulement.
type Draft = Option<Vec<String>>;

pub struct LibrariesDialog {
    page: WeakEntity<super::page::SettingsPage>,
    user_id: String,
    name: String,
    /// Les bibliothèques permises (identifiant, nom) ; `None` tant qu'elles se lisent.
    available: Option<Result<Vec<(String, String)>, String>>,
    initial: Draft,
    draft: Draft,
    pending: bool,
}

fn call(name: &str, user_id: &str, body: Option<Value>) -> FamilyIntent {
    FamilyIntent::Server(Box::new(FamilyServerIntent::ServerCall {
        name: name.to_owned(),
        params: BTreeMap::from([("userId".to_owned(), user_id.to_owned())]),
        query: BTreeMap::new(),
        body,
    }))
}

fn same(a: &Draft, b: &Draft) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.len() == b.len() && a.iter().all(|id| b.contains(id)),
        (None, None) => true,
        _ => false,
    }
}

impl LibrariesDialog {
    pub fn open(page: WeakEntity<super::page::SettingsPage>, user_id: String, name: String, cx: &mut gpui::App) {
        modal::open(cx, 480.0, move |_, cx| {
            cx.new(|cx| {
                let client = engine::client(cx);
                let id = user_id.clone();
                cx.spawn(async move |dialog, cx| {
                    let read = client.ask(call("profileLibraries", &id, None)).await;
                    let _ = dialog.update(cx, |dialog: &mut Self, cx| {
                        match read {
                            Ok(FamilyAnswer::Server(FamilyServerAnswer::ServerCall(value))) => {
                                let available: Vec<(String, String)> = value["available"]
                                    .as_array()
                                    .into_iter()
                                    .flatten()
                                    .filter_map(|library| {
                                        Some((library["id"].as_str()?.to_owned(), library["name"].as_str()?.to_owned()))
                                    })
                                    .collect();
                                // `initialDraft` : la liste du serveur, réduite à ce que le profil peut encore voir.
                                let initial = value["allowed"].as_array().map(|allowed| {
                                    allowed
                                        .iter()
                                        .filter_map(Value::as_str)
                                        .filter(|id| available.iter().any(|(known, _)| known == id))
                                        .map(str::to_owned)
                                        .collect()
                                });
                                dialog.initial = initial.clone();
                                dialog.draft = initial;
                                dialog.available = Some(Ok(available));
                            }
                            Ok(_) => dialog.available = Some(Err(t!("familyWeb:errors.generic"))),
                            Err(refused) => {
                                dialog.available = Some(Err(super::own_pin::refusal_text(&refused.code)));
                            }
                        }
                        cx.notify();
                    });
                })
                .detach();
                Self {
                    page,
                    user_id,
                    name,
                    available: None,
                    initial: None,
                    draft: None,
                    pending: false,
                }
            })
            .into()
        });
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if self.pending || same(&self.draft, &self.initial) {
            modal::close(cx);
            return;
        }
        if self.draft.as_ref().is_some_and(Vec::is_empty) {
            return;
        }
        self.pending = true;
        cx.notify();
        let client = engine::client(cx);
        let (user_id, allowed) = (self.user_id.clone(), self.draft.clone());
        cx.spawn(async move |dialog, cx| {
            let body = Some(json!({ "allowed": allowed }));
            let done = client.ask(call("setProfileLibraries", &user_id, body)).await;
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match done {
                    Ok(_) => {
                        toast::show(cx, t!("familyWeb:libraries.saved"));
                        modal::close(cx);
                        dialog.page.update(cx, |page, cx| page.reload_family(cx)).ok();
                    }
                    Err(refused) => toast::show(cx, super::own_pin::refusal_text(&refused.code)),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn note(text: String, color: gpui::Rgba) -> gpui::Div {
    div().text_size(px(14.0)).text_color(color).child(text)
}

impl Render for LibrariesDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let name = self.name.clone();
        let body = match &self.available {
            None => note(t!("familyWeb:libraries.loading"), p.text_tertiary),
            Some(Err(error)) => note(error.clone(), p.status_error_fg),
            Some(Ok(list)) if list.is_empty() => {
                note(t!("familyWeb:libraries.empty", name = name.clone()), p.text_tertiary)
            }
            Some(Ok(list)) => {
                let all = self.draft.is_none();
                let ids: Vec<String> = list.iter().map(|(id, _)| id.clone()).collect();
                let mut rows = div()
                    .ml(px(28.0))
                    .pl(px(12.0))
                    .border_l_1()
                    .border_color(p.border_subtle);
                for (id, label) in list {
                    let on = self.draft.as_ref().is_none_or(|draft| draft.contains(id));
                    let key = id.clone();
                    rows = rows.child(
                        div()
                            .id(SharedString::from(format!("family.libraries.{id}")))
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .px(px(8.0))
                            .py(px(6.0))
                            .rounded(theme::RADIUS_MD)
                            .text_size(px(14.0))
                            .text_color(p.text_primary)
                            .when(all, |row| row.opacity(0.6))
                            .when(!all, |row| row.cursor_pointer().hover(|s| s.bg(p.fill_subtle)))
                            .child(super::check_box::check(on, !all))
                            .child(label.clone())
                            .on_click(cx.listener(move |dialog, _, _, cx| {
                                if let Some(draft) = &mut dialog.draft {
                                    match draft.iter().position(|entry| *entry == key) {
                                        Some(at) => {
                                            draft.remove(at);
                                        }
                                        None => draft.push(key.clone()),
                                    }
                                    cx.notify();
                                }
                            })),
                    );
                }
                let empty = self.draft.as_ref().is_some_and(Vec::is_empty);
                div()
                    .child(
                        div()
                            .id("family.libraries.all")
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .px(px(8.0))
                            .py(px(8.0))
                            .rounded(theme::RADIUS_MD)
                            .cursor_pointer()
                            .hover(|s| s.bg(p.fill_subtle))
                            .child(div().mt(px(2.0)).child(super::check_box::check(all, true)))
                            .child(
                                div()
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .font_weight(theme::WEIGHT_SEMIBOLD)
                                            .text_color(p.text_primary)
                                            .child(t!("familyWeb:libraries.all")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(p.text_tertiary)
                                            .child(t!("familyWeb:libraries.allHint")),
                                    ),
                            )
                            .on_click(cx.listener(move |dialog, _, _, cx| {
                                dialog.draft = if dialog.draft.is_none() {
                                    Some(ids.clone())
                                } else {
                                    None
                                };
                                cx.notify();
                            })),
                    )
                    .child(rows)
                    .children(empty.then(|| {
                        div()
                            .pt(px(8.0))
                            .text_size(px(12.0))
                            .text_color(p.status_error_fg)
                            .child(t!("familyWeb:libraries.atLeastOne"))
                    }))
            }
        };
        let ready = self.available.as_ref().is_some_and(Result::is_ok)
            && !same(&self.draft, &self.initial)
            && !self.draft.as_ref().is_some_and(Vec::is_empty);
        div()
            .flex()
            .flex_col()
            .max_h(px(640.0))
            .child(
                div()
                    .p(px(24.0))
                    .pb(px(16.0))
                    .border_b_1()
                    .border_color(p.border_subtle)
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(theme::WEIGHT_BOLD)
                            .text_color(p.text_primary)
                            .child(t!("familyWeb:libraries.title", name = name.clone())),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_tertiary)
                            .child(t!("familyWeb:libraries.intro", name = name)),
                    ),
            )
            .child(
                div()
                    .id("family.libraries.body")
                    .flex_1()
                    .overflow_y_scroll()
                    .p(px(24.0))
                    .child(body),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .p(px(16.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .child(
                        Button::new("family.libraries.cancel", t!("familyWeb:parental.cancel"))
                            .variant(ButtonVariant::Soft)
                            .disabled(self.pending)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new("family.libraries.save", t!("familyWeb:libraries.save"))
                            .variant(ButtonVariant::Solid)
                            .disabled(self.pending || !ready)
                            .on_click(cx.listener(|dialog, _, _, cx| dialog.save(cx))),
                    ),
            )
    }
}
