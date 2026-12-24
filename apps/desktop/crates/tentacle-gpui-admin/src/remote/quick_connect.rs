//! Admin › Accès à distance › « Connexion rapide » (F-23, zone `rapide`) : les trois interrupteurs
//! que l'administration peut couper — la connexion rapide, les sessions de COMPTE par code
//! (téléphones, ordinateurs), le passage par le relais. Lu et écrit par le moteur (`rapid/settings`,
//! `rapid/saveSettings`) ; rien du tout devant un serveur qui ne déclare pas `account.quickConnect`
//! (le moteur refuse `rapid_unavailable` : la section ne se montre pas). Quick Connect coupé sur
//! Jellyfin : les sessions de compte sont réglées mais éteintes, c'est DIT sous leur interrupteur.
use std::collections::HashSet;

use gpui::{
    AnyElement, AppContext, Context, Div, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{RapidAnswer, RapidIntent, RapidSettings};
use tentacle_gpui_kit::{bench, engine, t, theme};

use crate::pan;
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
        let name = toggle.key();
        let body = div()
            .max_w(px(620.0))
            .when(disabled, |body| body.opacity(0.55))
            .child(pan::name(t!(&format!("quickConnect:admin.{name}"))))
            .child(pan::hint(t!(&format!("quickConnect:admin.{name}Hint"))))
            .children(note.map(|note| pan::hint(note).text_color(theme::palette().status_warning_fg)));
        let toggle = switch(
            gpui::ElementId::Name(format!("quick-connect-{name}").into()),
            on,
            disabled || self.busy,
            self.moved.contains(&toggle),
            cx.listener(move |section, _, _, cx| section.toggle(toggle, cx)),
        );
        pan::line_with(None, body, Some(toggle.into_any_element()))
    }
}

impl Render for QuickConnectSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.absent {
            return div();
        }
        let p = theme::palette();
        let mut rows: Vec<AnyElement> = Vec::new();
        match self.settings {
            None => {
                let said = self.failed.map_or_else(|| t!("common:loading"), |key| t!(key));
                rows.push(pan::hint(said).py(px(14.0)).into_any_element());
            }
            Some(RapidSettings { settings, features }) => {
                let off = !settings.enabled;
                // Réglées mais éteintes : Quick Connect coupé sur Jellyfin (le serveur le constate).
                let jellyfin_off = settings.enabled && settings.account && !features.account;
                let note = jellyfin_off.then(|| t!("quickConnect:admin.accountJellyfinOff"));
                rows.push(
                    self.row(Toggle::Enabled, settings.enabled, false, None, cx)
                        .into_any_element(),
                );
                rows.push(
                    self.row(Toggle::Account, settings.account, off, note, cx)
                        .into_any_element(),
                );
                rows.push(
                    self.row(Toggle::Relay, settings.relay, off, None, cx)
                        .into_any_element(),
                );
                if let Some(key) = self.failed {
                    let refused = pan::hint(t!(key)).py(px(14.0)).text_color(p.status_error_fg);
                    rows.push(refused.into_any_element());
                }
            }
        }
        div().relative().children(bench::probe("admin.quickConnect")).child(
            pan::titled(t!("quickConnect:title"))
                .pb(px(10.0))
                .child(pan::hint(t!("quickConnect:admin.description")).max_w(px(640.0)))
                .child(pan::lines(rows)),
        )
    }
}
