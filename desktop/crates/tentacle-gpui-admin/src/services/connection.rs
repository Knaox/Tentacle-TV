//! Le formulaire de la connexion à Jellyfin (`JellyfinSection.tsx`) : l'adresse telle que le
//! serveur Tentacle la joint, la clé d'administration (masquée ; vide : celle enregistrée reste),
//! « Tester » puis « Enregistrer » (`/api/admin/test-jellyfin`, `/api/admin/jellyfin`). La clé tapée
//! part au SERVEUR et n'est gardée nulle part ici.
use gpui::{Context, Div, ParentElement, Styled, Window, div, prelude::FluentBuilder, px};
use serde_json::{Value, json};
use tentacle_client::AdminCallMethod;
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, toast};
use tentacle_gpui_kit::{engine, t, theme};

use super::ServicesPage;
use crate::remote::{call, text};

impl ServicesPage {
    fn body(&self, cx: &Context<Self>) -> Value {
        let url = self.url.read(cx).value().trim().trim_end_matches('/').to_owned();
        let key = self.key.read(cx).value().trim().to_owned();
        if key.is_empty() {
            json!({ "url": url })
        } else {
            json!({ "url": url, "apiKey": key })
        }
    }

    pub(super) fn test_jellyfin(&mut self, cx: &mut Context<Self>) {
        let body = self.body(cx);
        let client = engine::client(cx);
        self.busy = Some("test");
        self.said = None;
        cx.spawn(async move |page, cx| {
            let answer = call(&client, AdminCallMethod::Post, "/api/admin/test-jellyfin", Some(body)).await;
            let _ = page.update(cx, |page, cx| {
                page.busy = None;
                page.said = Some(match answer {
                    Ok(found) => (
                        t!(
                            "adminServices:jellyfinTestOk",
                            name = text(&found, "/serverName").to_owned(),
                            version = text(&found, "/version").to_owned()
                        ),
                        false,
                    ),
                    Err(_) => (t!("adminServices:jellyfinUnreachable"), true),
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn save_jellyfin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.body(cx);
        let client = engine::client(cx);
        self.busy = Some("save");
        self.said = None;
        let window_handle = window.window_handle();
        cx.spawn(async move |page, cx| {
            let saved = call(&client, AdminCallMethod::Put, "/api/admin/jellyfin", Some(body))
                .await
                .is_ok();
            let _ = page.update(cx, |page, cx| {
                page.busy = None;
                if saved {
                    toast::show(cx, t!("adminServices:jellyfinSaved"));
                    let key = page.key.clone();
                    let _ = window_handle.update(cx, |_, window, cx| {
                        key.update(cx, |state, cx| state.set_value("", window, cx));
                    });
                    page.recheck(cx);
                } else {
                    page.said = Some((t!("adminServices:jellyfinRejected"), true));
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn form(&self, key_kept: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let typed = !self.url.read(cx).value().trim().is_empty();
        let busy = self.busy.is_some();
        let hint = |said: String| {
            div()
                .mt(px(6.0))
                .text_size(px(12.0))
                .line_height(px(19.5))
                .text_color(p.text_tertiary)
                .child(said)
        };
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(16.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Field::new(&self.url).label(t!("adminServices:jellyfinUrlLabel")))
                            .child(hint(t!("adminServices:jellyfinUrlHint"))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Field::new(&self.key).label(t!("adminServices:jellyfinKeyLabel")))
                            .child(hint(if key_kept {
                                t!("adminServices:jellyfinKeyKeep")
                            } else {
                                t!("adminServices:jellyfinKeyHint")
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .pt(px(16.0))
                    .child(
                        div()
                            .mr_auto()
                            .min_w_0()
                            .when_some(self.said.clone(), |status, (said, refused)| {
                                status.child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(if refused {
                                            p.status_error_fg
                                        } else {
                                            p.status_success_fg
                                        })
                                        .child(said),
                                )
                            }),
                    )
                    .child(
                        Button::new(
                            "jellyfin-test",
                            t!(if self.busy == Some("test") {
                                "adminServices:testing"
                            } else {
                                "adminServices:test"
                            }),
                        )
                        .variant(ButtonVariant::Soft)
                        .disabled(!typed || busy)
                        .on_click(cx.listener(|page, _, _, cx| page.test_jellyfin(cx))),
                    )
                    .child(
                        Button::new("jellyfin-save", t!("adminServices:save"))
                            .variant(ButtonVariant::Solid)
                            .disabled(!typed || busy)
                            .on_click(cx.listener(|page, _, window, cx| page.save_jellyfin(window, cx))),
                    ),
            )
    }
}
