//! Lecture › « Demander si vous regardez encore » (`StillWatchingSetting.tsx`) : réglage du COMPTE
//! (document `still-watching` du moteur) — l'interrupteur, puis, la question allumée, un encart
//! `--surface-2` avec « Demander après » (1 h, 1 h 30, 2 h, 3 h) et « Temps pour répondre » (10 s,
//! 30 s, 1 minute). La ligne n'existe que si le serveur le sait faire (le catalogue la retire).
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_client::{AccountPrefsAnswer, AccountPrefsIntent, AccountsAnswer, AccountsIntent, Client};
use tentacle_gpui_kit::engine::{self, Refused};
use tentacle_gpui_kit::{t, theme};

use super::controls::toggle_switch;
use super::page::SettingsPage;
use super::segmented::{Segment, segmented};

const DOCUMENT: &str = "still-watching";
const AFTER: [(&str, u64); 4] = [
    ("3600000", 3_600_000),
    ("5400000", 5_400_000),
    ("7200000", 7_200_000),
    ("10800000", 10_800_000),
];
const COUNTDOWN: [(&str, u64); 3] = [("10000", 10_000), ("30000", 30_000), ("60000", 60_000)];

pub async fn read_still_watching(client: Client) -> Result<Value, Refused> {
    let intent = AccountPrefsIntent::PrefRead {
        document: DOCUMENT.to_owned(),
    };
    match client.ask(AccountsIntent::Prefs(intent)).await? {
        AccountsAnswer::Prefs(AccountPrefsAnswer::PrefRead(read)) => Ok(read.value.unwrap_or(Value::Null)),
        _ => Err(Refused::internal()),
    }
}

/// Le document tel que la référence le remplit par défaut (`DEFAULT_STILL_WATCHING_SETTINGS`).
fn settings_of(document: &Value) -> (bool, u64, u64) {
    (
        document["enabled"].as_bool().unwrap_or(true),
        document["afterMs"].as_u64().unwrap_or(5_400_000),
        document["countdownMs"].as_u64().unwrap_or(10_000),
    )
}

fn after_label(ms: u64) -> String {
    match ms {
        5_400_000 => t!("preferences:stillWatchingHourHalf"),
        _ => t!("preferences:stillWatchingHours", count = ms / 3_600_000),
    }
}

fn countdown_label(ms: u64) -> String {
    match ms {
        60_000 => t!("preferences:stillWatchingMinute"),
        _ => t!("preferences:stillWatchingSeconds", count = ms / 1000),
    }
}

/// Une sous-ligne de l'encart (`SubSetting`) : son titre (14 / 600) et le choix segmenté.
fn sub(title: String, control: impl IntoElement) -> gpui::Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(20.0))
        .gap_y(px(8.0))
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(title),
        )
        .child(div().flex_none().child(control))
}

impl SettingsPage {
    /// L'interrupteur (à droite du libellé) ; `None` tant que le document n'est pas lu.
    pub(super) fn still_watching_toggle(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (enabled, _, _) = settings_of(self.docs.still_watching.get()?);
        let flips = self.flips.get("stillWatching").copied().unwrap_or(0);
        Some(
            toggle_switch(
                "settings.stillWatching",
                enabled,
                flips,
                Box::new(cx.listener(move |page, _, _, cx| {
                    *page.flips.entry("stillWatching").or_default() += 1;
                    page.write_still_watching("enabled", Value::Bool(!enabled), cx);
                })),
            )
            .into_any_element(),
        )
    }

    /// L'encart des deux durées, la question allumée.
    pub(super) fn still_watching_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (enabled, after, countdown) = settings_of(self.docs.still_watching.get()?);
        if !enabled {
            return None;
        }
        let page = cx.entity().downgrade();
        let choose = move |field: &'static str| {
            let page = page.clone();
            move |id: &'static str| -> super::group::Click {
                let page = page.clone();
                Box::new(move |_, _, cx| {
                    let ms = id.parse::<u64>().unwrap_or(0);
                    page.update(cx, |page, cx| page.write_still_watching(field, Value::from(ms), cx))
                        .ok();
                })
            }
        };
        let after_segments = AFTER
            .iter()
            .map(|(id, ms)| Segment {
                id,
                label: after_label(*ms).into(),
            })
            .collect();
        let countdown_segments = COUNTDOWN
            .iter()
            .map(|(id, ms)| Segment {
                id,
                label: countdown_label(*ms).into(),
            })
            .collect();
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .rounded(theme::RADIUS_XL)
                .bg(theme::palette().surface_2)
                .p(px(16.0))
                .child(sub(
                    t!("preferences:stillWatchingAfter"),
                    segmented(
                        "stillWatchingAfter",
                        &after.to_string(),
                        after_segments,
                        choose("afterMs"),
                    ),
                ))
                .child(sub(
                    t!("preferences:stillWatchingCountdown"),
                    segmented(
                        "stillWatchingCountdown",
                        &countdown.to_string(),
                        countdown_segments,
                        choose("countdownMs"),
                    ),
                ))
                .into_any_element(),
        )
    }

    /// Pose `field` tout de suite, puis l'écrit au moteur (lire avant d'écrire) ; sa réponse fait foi.
    fn write_still_watching(&mut self, field: &'static str, value: Value, cx: &mut Context<Self>) {
        let mut document = self.docs.still_watching.get().cloned().unwrap_or(Value::Null);
        if !document.is_object() {
            let (enabled, after, countdown) = settings_of(&document);
            document = serde_json::json!({ "enabled": enabled, "afterMs": after, "countdownMs": countdown });
        }
        document[field] = value;
        self.docs.still_watching.set(document.clone());
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = AccountPrefsIntent::PrefWrite {
                document: DOCUMENT.to_owned(),
                value: document,
            };
            let kept = match client.ask(AccountsIntent::Prefs(intent)).await {
                Ok(AccountsAnswer::Prefs(AccountPrefsAnswer::PrefWrite(kept))) => kept.value,
                _ => None,
            };
            let _ = page.update(cx, |page, cx| {
                if let Some(kept) = kept.filter(Value::is_object) {
                    page.docs.still_watching.set(kept);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
