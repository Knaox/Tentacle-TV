//! Le formulaire de la connexion à Jellyfin (`JellyfinSection.tsx`) : l'adresse telle que le
//! serveur Tentacle la joint, la clé d'administration (masquée ; vide : celle enregistrée reste),
//! « Tester » puis « Enregistrer » (`/api/admin/test-jellyfin`, `/api/admin/jellyfin`). La clé tapée
//! part au SERVEUR et n'est gardée nulle part ici.
use gpui::{Context, Window};
use serde_json::{Value, json};
use tentacle_client::AdminCallMethod;
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, t};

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
}
