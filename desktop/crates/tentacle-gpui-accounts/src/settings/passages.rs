//! Lecture › « Avancé » › « Passages un par un » (`SkipPassagesPanel`, `SegmentSettingsRow.tsx`) :
//! intro, résumé, générique d'un épisode, générique d'un film, aperçu — chacun son choix à plat, À
//! DROITE du titre (« Bouton », « Auto », « Rien ») ; en « Auto », un encart `--surface-2` avec le
//! décompte et le délai (0 à 15 s, au pas de 0,5). Puis « En savoir plus » replié. Réglages du
//! COMPTE (`accounts/playbackPrefs`), écrits ENTIERS (le moteur normalise).
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{AccountsAnswer, AccountsIntent, PlaybackPrefsAnswer, PlaybackPrefsIntent};
use tentacle_gpui_kit::components::Range;
use tentacle_gpui_kit::{engine, t, theme};

use super::controls::toggle_switch;
use super::page::SettingsPage;
use super::segmented::{Segment, segmented};
use super::setting_parts::{delay_slider, leak_group, leak_probe, sub_setting};

/// Dans l'ordre où ils surviennent : la clé du réglage, son titre et sa phrase.
const PASSAGES: [(&str, &str, &str); 5] = [
    ("intro", "segmentIntroTitle", "segmentIntroHint"),
    ("recap", "segmentRecapTitle", "segmentRecapHint"),
    ("outro", "segmentOutroTitle", "segmentOutroHint"),
    ("outroFilm", "segmentOutroFilmTitle", "segmentOutroFilmHint"),
    ("preview", "segmentPreviewTitle", "segmentPreviewHint"),
];
const DELAY_MAX_S: f32 = 15.0;
/// Le repli « En savoir plus » (`open_folds`).
const MORE_FOLD: &str = "skipPassages.more";

/// « 5 s », « 2.5 s » ; 0 : « Tout de suite ».
fn seconds_label(seconds: f32) -> String {
    if seconds <= 0.0 {
        return t!("preferences:segmentDelayImmediate");
    }
    // Le nombre tel que JavaScript l'écrit (`{{seconds}}` : « 2.5 », « 5 »).
    t!("preferences:segmentDelayValue", seconds = seconds)
}

impl SettingsPage {
    /// Les cinq passages ; `None` tant que les réglages ne sont pas lus.
    pub(super) fn skip_passages(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let settings = serde_json::to_value(&self.docs.playback.get()?.settings).ok()?;
        let p = theme::palette();
        let mut list = div().flex().flex_col();
        for (index, (key, title, hint)) in PASSAGES.into_iter().enumerate() {
            let passage = &settings[key];
            list = list.child(
                div()
                    .py(px(20.0))
                    .when(index == 0, |row| row.pt(px(4.0)))
                    .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
                    .child(self.passage_row(key, title, hint, passage, cx)),
            );
        }
        let open = self.open_folds.contains(MORE_FOLD);
        let more = div()
            .border_t_1()
            .border_color(p.border_subtle)
            .pt(px(12.0))
            .child(
                div()
                    .id("settings.skipPassages.more")
                    .relative()
                    .children(tentacle_gpui_kit::bench::probe("settings.skipPassages.more"))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_secondary)
                    .hover(|style| style.text_color(p.text_primary))
                    .child(tentacle_gpui_kit::icon(
                        if open {
                            tentacle_gpui_kit::Icon::CaretDown
                        } else {
                            tentacle_gpui_kit::Icon::CaretRight
                        },
                        px(12.0),
                        p.text_tertiary,
                    ))
                    .child(t!("preferences:segmentsMoreTitle"))
                    .on_click(cx.listener(|page, _, _, cx| {
                        if !page.open_folds.remove(MORE_FOLD) {
                            page.open_folds.insert(MORE_FOLD.to_owned());
                        }
                        cx.notify();
                    })),
            )
            .when(open, |more| {
                more.child(
                    div()
                        .mt(px(8.0))
                        .max_w(px(560.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .text_size(px(13.0))
                        .line_height(px(21.0))
                        .text_color(p.text_tertiary)
                        .children(
                            ["segmentsMoreNothing", "segmentsMoreDismiss", "segmentsMoreOutro"]
                                .map(|key| div().child(SharedString::from(t!(&format!("preferences:{key}"))))),
                        ),
                )
            });
        Some(div().child(list).child(more).into_any_element())
    }

    fn passage_row(
        &self,
        key: &'static str,
        title: &str,
        hint: &str,
        passage: &Value,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let action = passage["action"].as_str().unwrap_or("button").to_owned();
        let page = cx.entity().downgrade();
        let segments = [
            ("button", "segmentActionButton"),
            ("auto", "segmentActionAuto"),
            ("off", "segmentActionOff"),
        ]
        .map(|(id, label)| Segment {
            id,
            label: t!(&format!("preferences:{label}")).into(),
        })
        .into_iter()
        .collect();
        let choice = segmented(
            leak_group(key),
            &action,
            segments,
            move |id: &'static str| -> super::group::Click {
                let page = page.clone();
                Box::new(move |_, _, cx| {
                    page.update(cx, |page, cx| {
                        page.patch_playback(&[key, "action"], Value::from(id), cx)
                    })
                    .ok();
                })
            },
        );
        let row = sub_setting(
            t!(&format!("preferences:{title}")),
            Some(t!(&format!("preferences:{hint}"))),
            Some(choice.into_any_element()),
        );
        if action != "auto" {
            return row;
        }
        let countdown = passage["countdownVisible"].as_bool().unwrap_or(true);
        let delay = (passage["autoDelayMs"].as_f64().unwrap_or(5000.0) / 1000.0) as f32;
        let delay = delay.clamp(0.0, DELAY_MAX_S);
        let toggle_page = cx.entity().downgrade();
        let range_page = cx.entity().downgrade();
        let toggle = toggle_switch(leak_probe("countdown", key), countdown, 0, move |on, _, cx| {
            let on = *on;
            toggle_page
                .update(cx, |page, cx| {
                    page.patch_playback(&[key, "countdownVisible"], Value::Bool(on), cx)
                })
                .ok();
        });
        let range = Range::new(leak_probe("delay", key), delay, 0.0..=DELAY_MAX_S)
            .step(0.5)
            .on_change(move |seconds, _, cx| {
                let ms = f64::from(seconds) * 1000.0;
                range_page
                    .update(cx, |page, cx| {
                        page.patch_playback(&[key, "autoDelayMs"], Value::from(ms), cx)
                    })
                    .ok();
            });
        row.child(
            div()
                .mt(px(16.0))
                .flex()
                .flex_col()
                .gap(px(16.0))
                .rounded(theme::RADIUS_XL)
                .bg(theme::palette().surface_2)
                .p(px(16.0))
                .child(sub_setting(
                    t!("preferences:segmentCountdownTitle"),
                    Some(t!("preferences:segmentCountdownHint")),
                    Some(toggle.into_any_element()),
                ))
                .child(delay_slider(
                    leak_probe("delay-slider", key),
                    t!("preferences:segmentDelayLabel"),
                    seconds_label(delay),
                    t!("preferences:segmentDelayHint"),
                    range,
                    false,
                )),
        )
    }

    /// Pose une valeur dans les réglages de lecture (tout de suite à l'écran), puis les écrit au
    /// moteur un instant après le dernier geste (un curseur qu'on glisse n'écrit qu'une fois).
    pub(super) fn patch_playback(&mut self, path: &[&str], value: Value, cx: &mut Context<Self>) {
        let Some(mut view) = self.docs.playback.get().cloned() else {
            return;
        };
        let Ok(mut settings) = serde_json::to_value(&view.settings) else {
            return;
        };
        let mut slot = &mut settings;
        for key in path {
            slot = &mut slot[*key];
        }
        if *slot == value {
            return;
        }
        *slot = value;
        let Ok(read) = serde_json::from_value(settings.clone()) else {
            return;
        };
        view.settings = read;
        self.docs.playback.set(view);
        self.playback_writes += 1;
        let ticket = self.playback_writes;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(350))
                .await;
            let latest = page
                .update(cx, |page, _| page.playback_writes == ticket)
                .unwrap_or(false);
            if !latest {
                return;
            }
            let intent = AccountsIntent::Playback(PlaybackPrefsIntent::PlaybackWrite { settings });
            let kept = match client.ask(intent).await {
                Ok(AccountsAnswer::Playback(PlaybackPrefsAnswer::PlaybackWrite(view))) => Some(*view),
                _ => None,
            };
            let _ = page.update(cx, |page, cx| {
                if let Some(kept) = kept.filter(|_| page.playback_writes == ticket) {
                    page.docs.playback.set(kept);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
