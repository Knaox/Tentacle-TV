//! « Adresses » (`AddressesForm`) : le lien public de Tentacle, la lecture directe, les deux
//! adresses de Jellyfin ; « Annuler » tant que le formulaire diffère, « Tester », « Enregistrer ».
//! Les CorsHosts de Jellyfin suivent seuls, côté serveur.
use gpui::{App, Context, Div, Entity, FontWeight, ParentElement, Styled, Window, div, prelude::FluentBuilder, px};
use serde_json::{Value, json};
use tentacle_client::{AdminCallMethod, admin_is_http_url};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Field, InputState, toast};
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use super::{RemoteData, RemotePage, call, text};
use crate::kit;
use crate::switch::switch;

/// `clean` : sans espaces autour ni barre finale.
fn clean(state: &Entity<InputState>, cx: &App) -> String {
    state.read(cx).value().trim().trim_end_matches('/').to_owned()
}

/// Une adresse vide, ou complète en http(s).
fn invalid(url: &str) -> bool {
    !url.is_empty() && !admin_is_http_url(url)
}

/// Le champ avec son libellé, son refus (rouge) ou son indice (gris).
fn url_field(state: &Entity<InputState>, label: String, error: Option<String>, hint: String) -> Div {
    let p = theme::palette();
    let refused = error.is_some();
    div()
        .min_w_0()
        .flex_1()
        .child(Field::new(state).label(label).invalid(refused))
        .child(
            div()
                .mt(px(6.0))
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(if refused { p.status_error_fg } else { p.text_tertiary })
                .child(error.unwrap_or(hint)),
        )
}

struct Draft {
    public_url: String,
    private_url: String,
    jellyfin_public: String,
    enabled: bool,
}

impl RemotePage {
    fn draft(&self, data: &RemoteData, cx: &App) -> Draft {
        Draft {
            public_url: clean(&self.public_url, cx),
            private_url: clean(&self.private_url, cx),
            jellyfin_public: clean(&self.jellyfin_public, cx),
            enabled: self
                .enabled
                .unwrap_or(data.direct.get("enabled") == Some(&Value::Bool(true))),
        }
    }

    fn save(&mut self, data: &RemoteData, cx: &mut Context<Self>) {
        let draft = self.draft(data, cx);
        let public_dirty = draft.public_url != text(&data.public, "/publicUrl");
        let client = engine::client(cx);
        self.busy = Some("save");
        self.failure = false;
        cx.spawn(async move |page, cx| {
            let mut ok = true;
            if public_dirty {
                let body = json!({ "publicUrl": draft.public_url });
                ok = call(&client, AdminCallMethod::Put, "/api/admin/public-url", Some(body))
                    .await
                    .is_ok();
            }
            if ok {
                // Vide, l'adresse publique de Jellyfin est effacée : hors de chez soi, on lit par Tentacle.
                let public = (!draft.jellyfin_public.is_empty()).then_some(draft.jellyfin_public);
                let body = json!({ "enabled": draft.enabled, "privateUrl": draft.private_url, "publicUrl": public });
                ok = call(&client, AdminCallMethod::Put, "/api/admin/direct-streaming", Some(body))
                    .await
                    .is_ok();
            }
            let _ = page.update(cx, |page, cx| {
                page.busy = None;
                if ok {
                    toast::show(cx, t!("remoteAccess:addressesSaved"));
                    page.reload(cx);
                } else {
                    page.failure = true;
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn test(&mut self, data: &RemoteData, cx: &mut Context<Self>) {
        let draft = self.draft(data, cx);
        let client = engine::client(cx);
        self.busy = Some("test");
        self.tested = None;
        self.failure = false;
        cx.spawn(async move |page, cx| {
            let body = json!({ "publicUrl": draft.jellyfin_public, "privateUrl": draft.private_url });
            let result = call(
                &client,
                AdminCallMethod::Post,
                "/api/admin/test-direct-streaming",
                Some(body),
            )
            .await;
            let _ = page.update(cx, |page, cx| {
                page.busy = None;
                match result {
                    Ok(value) => page.tested = Some(value),
                    Err(_) => page.failure = true,
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filled = false;
        self.failure = false;
        if let Some(data) = self.data.get().cloned() {
            self.fill(&data, window, cx);
        }
        cx.notify();
    }

    pub(super) fn addresses(&self, data: &RemoteData, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let draft = self.draft(data, cx);
        let url_error = |url: &str| invalid(url).then(|| t!("remoteAccess:urlInvalid"));
        let missing_lan = draft.enabled && draft.private_url.is_empty();
        let has_error = invalid(&draft.public_url) || invalid(&draft.private_url) || invalid(&draft.jellyfin_public);
        let server_enabled = data.direct.get("enabled") == Some(&Value::Bool(true));
        let dirty = draft.public_url != text(&data.public, "/publicUrl")
            || draft.enabled != server_enabled
            || draft.private_url != text(&data.direct, "/privateUrl")
            || draft.jellyfin_public != text(&data.direct, "/publicUrl");
        let busy = self.busy.is_some();
        let can_save = dirty && !has_error && !missing_lan && !busy;
        let can_test = (!draft.private_url.is_empty() || !draft.jellyfin_public.is_empty()) && !has_error && !busy;
        let env = text(&data.public, "/envFallback");
        let public_hint = if env.is_empty() {
            t!("remoteAccess:publicLinkHint")
        } else {
            format!(
                "{} {}",
                t!("remoteAccess:publicLinkHint"),
                t!("remoteAccess:publicLinkHintEnv", url = env.to_owned())
            )
        };
        let enabled = draft.enabled;
        let direct = div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(16.0))
            .rounded(px(14.0))
            .bg(p.fill_subtle)
            .p(px(16.0))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_primary)
                            .child(t!("remoteAccess:directLabel")),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_size(px(13.0))
                            .line_height(px(19.0))
                            .text_color(p.text_tertiary)
                            .child(t!("remoteAccess:directHint")),
                    ),
            )
            .child(switch(
                "remote-direct",
                enabled,
                false,
                self.enabled.is_some(),
                cx.listener(move |page, _, _, cx| {
                    page.enabled = Some(!enabled);
                    page.failure = false;
                    cx.notify();
                }),
            ));
        let data_test = data.clone();
        let data_save = data.clone();
        let footer = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .pt(px(16.0))
            .child(div().mr_auto().min_w_0().when(self.failure, |status| {
                status.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(6.0))
                        .text_size(px(12.0))
                        .text_color(p.status_error_fg)
                        .child(icon(Icon::WarningCircleBold, px(14.0), p.status_error_fg))
                        .child(t!("remoteAccess:saveFailed")),
                )
            }))
            .when(dirty, |footer| {
                footer.child(
                    Button::new("remote-cancel", t!("remoteAccess:addressesCancel"))
                        .size(ButtonSize::Small)
                        .variant(ButtonVariant::Soft)
                        .disabled(busy)
                        .on_click(cx.listener(|page, _, window, cx| page.cancel(window, cx))),
                )
            })
            .child(
                Button::new(
                    "remote-test",
                    t!(if self.busy == Some("test") {
                        "remoteAccess:addressesTesting"
                    } else {
                        "remoteAccess:addressesTest"
                    }),
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Soft)
                .disabled(!can_test)
                .on_click(cx.listener(move |page, _, _, cx| page.test(&data_test, cx))),
            )
            .child(
                Button::new(
                    "remote-save",
                    t!(if self.busy == Some("save") {
                        "remoteAccess:saving"
                    } else {
                        "remoteAccess:save"
                    }),
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Solid)
                .disabled(!can_save)
                .on_click(cx.listener(move |page, _, _, cx| page.save(&data_save, cx))),
            );
        let body = div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(url_field(
                &self.public_url,
                t!("remoteAccess:publicLinkLabel"),
                url_error(&draft.public_url),
                public_hint,
            ))
            .child(direct)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(16.0))
                    .child(url_field(
                        &self.private_url,
                        t!("remoteAccess:jellyfinLanLabel"),
                        url_error(&draft.private_url)
                            .or_else(|| missing_lan.then(|| t!("remoteAccess:jellyfinLanRequired"))),
                        t!("remoteAccess:jellyfinLanHint"),
                    ))
                    .child(url_field(
                        &self.jellyfin_public,
                        t!("remoteAccess:jellyfinPublicLabel"),
                        url_error(&draft.jellyfin_public),
                        t!("remoteAccess:jellyfinPublicHint"),
                    )),
            )
            .children(self.tested.as_ref().map(super::tested::test_results))
            .child(footer);
        kit::scoped_section(
            t!("remoteAccess:addressesTitle"),
            Some(t!("remoteAccess:addressesDescription")),
            Vec::new(),
            body,
        )
    }
}
