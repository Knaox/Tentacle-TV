//! Le redémarrage du serveur en tête de la page (`ServerRestartPanel`, `useRestartTracker`) :
//! - À FAIRE : une activation de module serveur ne s'applique qu'au redémarrage — lesquels, et
//!   « Redémarrer maintenant », confirmé (les lectures s'interrompent) ;
//! - EN COURS : depuis combien de secondes, la page se remettra à jour d'elle-même ;
//! - TROP LONG (90 s) : sans superviseur, le serveur ne repart pas seul — « Ne plus attendre » ;
//! - REVENU : les modules serveur qui n'ont pas démarré, sinon l'annonce s'efface après 8 s.
//!
//! La sonde lit `/api/health` par l'appel d'administration du moteur ; une seule boucle à la fois.
//! Pas encore : la variante de l'app Windows (`restartStuckBody_windowsApp`).
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{AnyElement, App, AppContext, Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_client::AdminCallMethod;
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal, toast};
use tentacle_gpui_kit::{Icon, engine, t, theme};

use super::restart::{self, BACK_NOTICE_MS, HealthSample, RestartPhase};
use super::{PluginsPage, flag, text};
use crate::kit::{self, Tone};
use crate::remote::call;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

impl PluginsPage {
    /// Un geste vient de programmer un redémarrage : le suivre jusqu'au retour du serveur.
    pub(super) fn begin_restart(&mut self, boot_id: Option<String>, label: Option<String>, cx: &mut Context<Self>) {
        let was_waiting = matches!(self.restart, RestartPhase::Waiting { .. });
        self.restart = restart::start(&self.restart, boot_id, label, now_ms());
        if !was_waiting {
            self.poll_restart(cx);
        }
        cx.notify();
    }

    fn poll_restart(&mut self, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            loop {
                let Ok(delay) = page.read_with(cx, |page, _| restart::poll_delay_ms(&page.restart, now_ms())) else {
                    return;
                };
                if delay == 0 {
                    return;
                }
                cx.background_executor().timer(Duration::from_millis(delay)).await;
                let health = call(&client, AdminCallMethod::Get, "/api/health", None).await.ok();
                let back = page.update(cx, |page, cx| {
                    page.restart = restart::on_sample(&page.restart, HealthSample(health.as_ref()), now_ms());
                    cx.notify();
                    let back = match &page.restart {
                        RestartPhase::Back { at, failures, .. } => Some((*at, failures.is_empty())),
                        _ => None,
                    };
                    if back.is_some() {
                        // De retour : tout ce que le redémarrage a pu changer se relit.
                        page.reload(cx);
                    }
                    back
                });
                match back {
                    Ok(Some((at, true))) => {
                        cx.background_executor()
                            .timer(Duration::from_millis(BACK_NOTICE_MS))
                            .await;
                        let _ = page.update(cx, |page, cx| {
                            if matches!(&page.restart, RestartPhase::Back { at: shown, .. } if *shown == at) {
                                page.restart = RestartPhase::Idle;
                                cx.notify();
                            }
                        });
                        return;
                    }
                    Ok(Some(_)) | Err(_) => return,
                    Ok(None) => {}
                }
            }
        })
        .detach();
    }

    fn dismiss_restart(&mut self, cx: &mut Context<Self>) {
        self.restart = RestartPhase::Idle;
        cx.notify();
    }

    fn confirm_restart(&mut self, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        modal::open(cx, 400.0, move |_, cx| {
            cx.new(|_| crate::confirm::Confirm {
                title: t!("adminPlugins:restartConfirmTitle"),
                body: t!("adminPlugins:restartConfirmBody"),
                confirm: t!("adminPlugins:restartNow"),
                on_confirm: Box::new(move |cx: &mut App| {
                    let _ = weak.update(cx, |page, cx| page.restart_now(cx));
                }),
            })
            .into()
        });
    }

    fn restart_now(&mut self, cx: &mut Context<Self>) {
        if self.restarting {
            return;
        }
        self.restarting = true;
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = call(&client, AdminCallMethod::Post, "/api/plugins/restart", None).await;
            let _ = page.update(cx, |page, cx| {
                page.restarting = false;
                match answer {
                    Ok(info) => {
                        let boot_id = info.get("bootId").and_then(Value::as_str).map(str::to_owned);
                        page.begin_restart(boot_id, None, cx);
                    }
                    Err(_) => toast::failed(cx, t!("adminPlugins:failedRestart")),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Le bandeau, s'il y a quelque chose à dire ; `installed` donne les noms et ce qui attend.
    pub(super) fn restart_panel(&self, installed: &[Value], cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = theme::palette();
        let name_of = |plugin_id: &str| {
            installed
                .iter()
                .find(|plugin| text(plugin, "pluginId") == plugin_id)
                .map_or_else(|| plugin_id.to_owned(), |plugin| self.proper(plugin))
        };
        let close = |id: &'static str, label: String, cx: &mut Context<Self>| {
            Button::new(id, label)
                .variant(ButtonVariant::Soft)
                .on_click(cx.listener(|page, _, _, cx| page.dismiss_restart(cx)))
        };
        let panel = match &self.restart {
            RestartPhase::Waiting {
                started_at,
                label,
                stuck,
                ..
            } => {
                let seconds = now_ms().saturating_sub(*started_at) / 1000;
                let elapsed = t!("adminPlugins:elapsedSeconds", count = seconds);
                if *stuck {
                    let title = format!("{} · {elapsed}", t!("adminPlugins:restartStuckTitle"));
                    kit::notice(Tone::Warning, Some(title), t!("adminPlugins:restartStuckBody")).child(close(
                        "plugins-restart-stop",
                        t!("adminPlugins:stopWatching"),
                        cx,
                    ))
                } else {
                    let title = match label {
                        Some(name) => t!("adminPlugins:restartingFor", name = name.clone()),
                        None => t!("adminPlugins:restarting"),
                    };
                    kit::notice(
                        Tone::Info,
                        Some(format!("{title} · {elapsed}")),
                        t!("adminPlugins:restartingBody"),
                    )
                }
            }
            RestartPhase::Back { failures, .. } => {
                let body = if failures.is_empty() {
                    div().child(t!("adminPlugins:restartDoneBody"))
                } else {
                    div()
                        .child(t!("adminPlugins:restartDoneFailures"))
                        .children(failures.iter().map(|failure| {
                            div()
                                .mt(px(2.0))
                                .child(
                                    div()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(p.text_primary)
                                        .child(name_of(&failure.plugin_id)),
                                )
                                .children(failure.detail.clone().map(|detail| {
                                    div()
                                        .font_family(theme::FONT_MONO)
                                        .text_size(px(11.0))
                                        .text_color(p.text_tertiary)
                                        .child(format!("— {detail}"))
                                }))
                        }))
                };
                let tone = if failures.is_empty() {
                    Tone::Success
                } else {
                    Tone::Warning
                };
                kit::notice_with(tone, Some(t!("adminPlugins:restartDone")), body.into_any_element()).child(close(
                    "plugins-restart-close",
                    t!("common:close"),
                    cx,
                ))
            }
            RestartPhase::Idle => {
                let pending: Vec<&Value> = installed
                    .iter()
                    .filter(|plugin| flag(plugin, "restartRequired"))
                    .collect();
                if pending.is_empty() {
                    return None;
                }
                let lines = div().children(pending.iter().map(|plugin| {
                    let key = if flag(plugin, "enabled") {
                        "adminPlugins:restartWillStart"
                    } else {
                        "adminPlugins:restartWillStop"
                    };
                    div().child(t!(key, name = self.proper(plugin)))
                }));
                let action = Button::new(
                    "plugins-restart-now",
                    t!(if self.restarting {
                        "adminPlugins:restartRequesting"
                    } else {
                        "adminPlugins:restartNow"
                    }),
                )
                .icon(Icon::ArrowsClockwise)
                .variant(ButtonVariant::Accent)
                .disabled(self.restarting)
                .on_click(cx.listener(|page, _, _, cx| page.confirm_restart(cx)));
                kit::notice_with(
                    Tone::Warning,
                    Some(t!("adminPlugins:restartRequiredTitle")),
                    lines.into_any_element(),
                )
                .child(action)
            }
        };
        Some(div().mb(px(16.0)).child(panel).into_any_element())
    }
}
