//! Admin › Accès à distance › « Connexion rapide » (F-23, zone `rapide`) : les trois interrupteurs
//! que l'administration peut couper — la connexion rapide, les sessions de COMPTE par code
//! (téléphones, ordinateurs), le passage par le relais. Lu et écrit par le moteur (`rapid/settings`,
//! `rapid/saveSettings`) ; rien du tout devant un serveur qui ne déclare pas `account.quickConnect`
//! (le moteur refuse `rapid_unavailable` : la section ne se montre pas). Quick Connect coupé sur
//! Jellyfin : les sessions de compte sont réglées mais éteintes, c'est DIT sous leur interrupteur.
use std::collections::HashSet;

use gpui::{
    AppContext, Context, Div, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{RapidAnswer, RapidIntent, RapidSettings};
use tentacle_gpui_kit::{bench, engine, t, theme};

use crate::kit;
use crate::switch::switch;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Toggle {
    Enabled,
    Account,
    Relay,
}

impl Toggle {
    fn key(self) -> &'static str {
        match self {
            Self::Enabled => "enabled",
            Self::Account => "account",
            Self::Relay => "relay",
        }
    }
}

pub struct QuickConnectSection {
    settings: Option<RapidSettings>,
    /// Le serveur ne propose pas la connexion rapide : rien à montrer.
    absent: bool,
    failed: Option<&'static str>,
    busy: bool,
    moved: HashSet<Toggle>,
}

pub fn section(cx: &mut gpui::App) -> gpui::Entity<QuickConnectSection> {
    cx.new(|cx| {
        let mut section = QuickConnectSection {
            settings: None,
            absent: false,
            failed: None,
            busy: false,
            moved: HashSet::new(),
        };
        section.send(RapidIntent::Settings, "quickConnect:admin.loadError", cx);
        section
    })
}

impl QuickConnectSection {
    fn send(&mut self, intent: RapidIntent, failure: &'static str, cx: &mut Context<Self>) {
        self.busy = true;
        let client = engine::client(cx);
        cx.spawn(async move |section, cx| {
            let answer = client.ask(intent).await;
            let _ = section.update(cx, |section, cx| {
                section.busy = false;
                match answer {
                    Ok(RapidAnswer::Settings(next) | RapidAnswer::SaveSettings(next)) => {
                        section.failed = None;
                        section.settings = Some(next);
                    }
                    Err(refused) if refused.code == "rapid_unavailable" => section.absent = true,
                    _ => section.failed = Some(failure),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn toggle(&mut self, toggle: Toggle, cx: &mut Context<Self>) {
        let Some(settings) = self.settings.map(|settings| settings.settings) else {
            return;
        };
        if self.busy {
            return;
        }
        self.moved.insert(toggle);
        let intent = match toggle {
            Toggle::Enabled => RapidIntent::SaveSettings {
                enabled: Some(!settings.enabled),
                account: None,
                relay: None,
            },
            Toggle::Account => RapidIntent::SaveSettings {
                enabled: None,
                account: Some(!settings.account),
                relay: None,
            },
            Toggle::Relay => RapidIntent::SaveSettings {
                enabled: None,
                account: None,
                relay: Some(!settings.relay),
            },
        };
        self.send(intent, "quickConnect:admin.saveError", cx);
        cx.notify();
    }

    fn row(&self, toggle: Toggle, on: bool, disabled: bool, note: Option<String>, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let name = toggle.key();
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if disabled { p.text_tertiary } else { p.text_primary })
                            .child(t!(&format!("quickConnect:admin.{name}"))),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .line_height(px(19.5))
                            .text_color(p.text_tertiary)
                            .child(t!(&format!("quickConnect:admin.{name}Hint"))),
                    )
                    .when_some(note, |block, note| {
                        block.child(div().text_size(px(12.0)).text_color(p.status_warning_fg).child(note))
                    }),
            )
            .child(switch(
                gpui::ElementId::Name(format!("quick-connect-{name}").into()),
                on,
                disabled || self.busy,
                self.moved.contains(&toggle),
                cx.listener(move |section, _, _, cx| section.toggle(toggle, cx)),
            ))
    }
}

impl Render for QuickConnectSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.absent {
            return div();
        }
        let p = theme::palette();
        let mut content = div()
            .px(px(20.0))
            .pb(px(20.0))
            .pt(px(16.0))
            .flex()
            .flex_col()
            .gap(px(20.0));
        match self.settings {
            None => {
                content = content.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(self.failed.map_or_else(|| t!("common:loading"), |key| t!(key))),
                );
            }
            Some(RapidSettings { settings, features }) => {
                let off = !settings.enabled;
                // Réglées mais éteintes : Quick Connect coupé sur Jellyfin (le serveur le constate).
                let jellyfin_off = settings.enabled && settings.account && !features.account;
                content = content
                    .child(self.row(Toggle::Enabled, settings.enabled, false, None, cx))
                    .child(self.row(
                        Toggle::Account,
                        settings.account,
                        off,
                        jellyfin_off.then(|| t!("quickConnect:admin.accountJellyfinOff")),
                        cx,
                    ))
                    .child(self.row(Toggle::Relay, settings.relay, off, None, cx));
                if let Some(key) = self.failed {
                    content = content.child(div().text_size(px(14.0)).text_color(p.status_error_fg).child(t!(key)));
                }
            }
        }
        div().children(bench::probe("admin.quickConnect")).child(
            kit::section(
                Some(t!("quickConnect:title")),
                Some(t!("quickConnect:admin.description")),
                false,
            )
            .child(content),
        )
    }
}
