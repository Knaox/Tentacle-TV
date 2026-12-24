//! « Ajouter une source » (`AddSourceSheet`) : en feuille à droite (440), l'adresse du registre
//! (seule obligatoire — le serveur nomme la source d'après son hôte), un nom au besoin, la mise en
//! garde d'une source tierce. Le serveur lit le registre à l'ajout : l'avis dit aussitôt ce qu'il
//! publie, ou pourquoi il ne répond pas. Rouverte, la feuille repart vierge.
use gpui::{
    AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled, WeakEntity, Window, div, px,
};
use serde_json::{Value, json};
use tentacle_client::AdminCallMethod;
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, IconButton, InputEvent, InputState, toast};
use tentacle_gpui_kit::theme::TextScaleExt as _;
use tentacle_gpui_kit::{Icon, engine, t, theme};

use super::{PluginsPage, text};
use crate::kit::{self, Tone};
use crate::remote::call;

const WIDTH: f32 = 440.0;

/// L'adresse tapée, si c'est une adresse http(s) complète (`safeHttpUrl`) ; son hôte.
pub(super) fn http_host(typed: &str) -> Option<&str> {
    let typed = typed.trim();
    let rest = typed
        .strip_prefix("https://")
        .or_else(|| typed.strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.rsplit('@').next()?.split(':').next()?;
    let valid = !host.is_empty()
        && !typed.chars().any(char::is_whitespace)
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '[' | ']'));
    valid.then_some(host)
}

pub struct AddSource {
    page: WeakEntity<PluginsPage>,
    url: Entity<InputState>,
    name: Entity<InputState>,
    busy: bool,
    error: Option<String>,
    /// L'hôte posé en exemple dans le champ du nom (il ne se repose qu'au changement).
    shown_host: Option<String>,
}

impl PluginsPage {
    pub(super) fn open_add_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = cx.entity().downgrade();
        let sheet = cx.new(|cx| AddSource::new(page, window, cx));
        let url = sheet.read(cx).url.clone();
        crate::sheet::open_sized(sheet.into(), WIDTH, cx);
        // Le focus une fois la feuille posée (`autoFocus`) : avant, le champ n'est dans aucun arbre.
        window.defer(cx, move |window, cx| {
            url.update(cx, |state, cx| state.focus(window, cx))
        });
    }
}

impl AddSource {
    fn new(page: WeakEntity<PluginsPage>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut input = |placeholder: String| {
            let state = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
            cx.subscribe_in(
                &state,
                window,
                |sheet: &mut Self, _, event: &InputEvent, _, cx| match event {
                    InputEvent::PressEnter { .. } => sheet.submit(cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            )
            .detach();
            state
        };
        let url = input("https://registry.example.com/plugins.json".to_owned());
        let name = input(t!("adminPlugins:sourceNamePlaceholder"));
        Self {
            page,
            url,
            name,
            busy: false,
            error: None,
            shown_host: None,
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let url = self.url.read(cx).value().trim().to_owned();
        if self.busy || http_host(&url).is_none() {
            return;
        }
        let name = self.name.read(cx).value().trim().to_owned();
        let mut body = json!({ "url": url });
        if !name.is_empty() {
            body["name"] = Value::String(name);
        }
        self.busy = true;
        self.error = None;
        let client = engine::client(cx);
        let page = self.page.clone();
        cx.spawn(async move |sheet, cx| {
            let answer = call(&client, AdminCallMethod::Post, "/api/plugins/sources", Some(body)).await;
            let _ = sheet.update(cx, |sheet, cx| match answer {
                Ok(source) => {
                    crate::sheet::close(cx);
                    let name = text(&source, "name").to_owned();
                    let registry = source.get("registry");
                    let said = match registry
                        .and_then(|registry| registry.get("error"))
                        .and_then(Value::as_str)
                    {
                        Some(error) => t!("adminPlugins:sourceAddedUnreachable", name = name, error = error),
                        None => {
                            let count = registry
                                .and_then(|registry| registry.get("pluginCount"))
                                .and_then(Value::as_u64)
                                .unwrap_or(0);
                            t!("adminPlugins:sourceAdded", name = name, count = count)
                        }
                    };
                    toast::show(cx, said);
                    let _ = page.update(cx, |page, cx| page.reload(cx));
                }
                Err(refused) => {
                    sheet.busy = false;
                    let why = if refused.code == "server_unavailable" {
                        format!(" — {}", t!("adminPlugins:errorNetwork"))
                    } else {
                        String::new()
                    };
                    sheet.error = Some(format!("{}{why}", t!("adminPlugins:failedAddSource")));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
}

impl Render for AddSource {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let typed = self.url.read(cx).value().to_string();
        let host = http_host(&typed).map(str::to_owned);
        let wrong = !typed.trim().is_empty() && host.is_none();
        if host != self.shown_host {
            self.shown_host.clone_from(&host);
            let example = host.clone().unwrap_or_else(|| t!("adminPlugins:sourceNamePlaceholder"));
            self.name
                .update(cx, |state, cx| state.set_placeholder(example, window, cx));
        }
        let label = |text: String| {
            div()
                .mb(px(6.0))
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_secondary)
                .child(text)
        };
        let hint = div()
            .mt(px(6.0))
            .text_size(px(12.0))
            .text_color(if wrong { p.status_error_fg } else { p.text_tertiary })
            .child(t!(if wrong {
                "adminPlugins:invalidSourceUrlHint"
            } else {
                "adminPlugins:sourceUrlHint"
            }));
        let add = Button::new(
            "source-add-submit",
            t!(if self.busy {
                "adminPlugins:addingSource"
            } else {
                "adminPlugins:add"
            }),
        )
        .variant(ButtonVariant::Solid)
        .disabled(host.is_none() || self.busy)
        .on_click(cx.listener(|sheet, _, _, cx| sheet.submit(cx)));
        let cancel = Button::new("source-add-cancel", t!("common:cancel"))
            .variant(ButtonVariant::Soft)
            .on_click(|_, _, cx| crate::sheet::close(cx));
        div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .p(px(20.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_scale(theme::title_at(theme::TitleSize::D3, px(1440.0)))
                            .text_color(p.text_primary)
                            .child(t!("adminPlugins:addSourceTitle")),
                    )
                    .child(IconButton::new("source-add-close", Icon::X).on_click(|_, _, cx| crate::sheet::close(cx))),
            )
            .child(kit::notice(Tone::Warning, None, t!("adminPlugins:sourceWarning")))
            .child(
                div()
                    .child(label(t!("adminPlugins:sourceUrl")))
                    .child(Field::new(&self.url).invalid(wrong))
                    .child(hint),
            )
            .child(
                div()
                    .child(label(t!("adminPlugins:sourceName")))
                    .child(Field::new(&self.name)),
            )
            .children(
                self.error
                    .clone()
                    .map(|error| div().text_size(px(14.0)).text_color(p.status_error_fg).child(error)),
            )
            .child(div().flex().flex_wrap().gap(px(8.0)).child(add).child(cancel))
    }
}

#[cfg(test)]
mod tests {
    use super::http_host;

    #[test]
    fn only_a_complete_http_address_is_a_registry() {
        assert_eq!(
            http_host(" https://registry.example.com/plugins.json "),
            Some("registry.example.com")
        );
        assert_eq!(http_host("http://192.168.1.2:8080/r.json"), Some("192.168.1.2"));
        assert_eq!(http_host("registry.example.com/plugins.json"), None);
        assert_eq!(http_host("ftp://x.test/r.json"), None);
        assert_eq!(http_host("https:///r.json"), None);
        assert_eq!(http_host("https://bad host/r.json"), None);
    }
}
