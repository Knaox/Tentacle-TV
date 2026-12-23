//! Lecture › les passages, UN PAR UN : intro, résumé, générique d'un épisode, générique d'un film,
//! aperçu — chacun « Rien », « Proposer » ou « Passer ». « Passer » dit après combien de temps, et
//! « Régler le délai » ouvre son encart : le décompte et le délai (0 à 15 s, au pas de 0,5). Puis « En
//! savoir plus », replié. Réglages du COMPTE (`accounts/playbackPrefs`), écrits ENTIERS.
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{AccountsAnswer, AccountsIntent, PlaybackPrefsAnswer, PlaybackPrefsIntent};
use tentacle_gpui_kit::components::Range;
use tentacle_gpui_kit::{bench, engine, t, theme};

use super::controls::toggle_switch;
use super::line::{inset, line_hint, line_title, line_with, lines};
use super::page::SettingsPage;
use super::playback_preview::playback_preview;
use super::segmented::{segmented, segments};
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

/// « 5 s », « 2,5 s » ; 0 : « Immédiat ».
fn seconds_label(seconds: f32) -> String {
    if seconds <= 0.0 {
        return t!("preferences:segmentDelayImmediate");
    }
    t!("preferences:segmentDelayValue", seconds = spoken(seconds))
}

/// Le nombre tel qu'il se lit dans la langue de l'app.
fn spoken(seconds: f32) -> String {
    let text = seconds.to_string();
    if tentacle_gpui_kit::i18n::current_lang().code() == "fr" {
        text.replace('.', ",")
    } else {
        text
    }
}

fn action_of(passage: &Value) -> &str {
    passage["action"].as_str().unwrap_or("button")
}

fn delay_of(passage: &Value) -> f32 {
    ((passage["autoDelayMs"].as_f64().unwrap_or(5000.0) / 1000.0) as f32).clamp(0.0, DELAY_MAX_S)
}

/// Un lien discret (« Régler le délai », « En savoir plus »).
fn text_link(id: impl Into<SharedString>, label: String, on_click: super::group::Click) -> AnyElement {
    let p = theme::palette();
    let id = id.into();
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id.to_string()))
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.accent)
        .hover(|style| style.underline())
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

impl SettingsPage {
    /// Ouvre ou referme un repli.
    pub(super) fn fold_click(&self, key: String, cx: &mut Context<Self>) -> super::group::Click {
        Box::new(cx.listener(move |page, _, _, cx| {
            if !page.open_folds.remove(&key) {
                page.open_folds.insert(key.clone());
            }
            cx.notify();
        }))
    }

    /// L'aperçu en ruban, à l'image des choix ; `None` tant que les réglages ne sont pas lus.
    pub(super) fn passages_preview(&self) -> Option<AnyElement> {
        let settings = serde_json::to_value(&self.docs.playback.get()?.settings).ok()?;
        let posters = self.docs.showcase.get().map(Vec::as_slice).unwrap_or_default();
        Some(playback_preview(
            super::showcase::ribbon_title(posters),
            action_of(&settings["intro"]),
            action_of(&settings["outro"]),
        ))
    }

    /// Les cinq passages ; `None` tant que les réglages ne sont pas lus.
    pub(super) fn skip_passages(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let settings = serde_json::to_value(&self.docs.playback.get()?.settings).ok()?;
        let mut rows: Vec<AnyElement> = PASSAGES
            .into_iter()
            .map(|(key, title, hint)| {
                self.passage_row(key, title, hint, &settings[key], cx)
                    .into_any_element()
            })
            .collect();
        let open = self.open_folds.contains(MORE_FOLD);
        let more = text_link(
            "settings.skipPassages.more",
            t!("preferences:segmentsMoreTitle"),
            self.fold_click(MORE_FOLD.to_owned(), cx),
        );
        rows.push(
            div()
                .py(px(12.0))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.0))
                .child(more)
                .when(open, |more| {
                    let words = ["segmentsMoreNothing", "segmentsMoreDismiss", "segmentsMoreOutro"];
                    more.children(words.map(|key| line_hint(t!(&format!("preferences:{key}")))))
                })
                .into_any_element(),
        );
        Some(lines(rows).into_any_element())
    }

    fn passage_row(
        &self,
        key: &'static str,
        title: &str,
        hint: &str,
        passage: &Value,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let action = action_of(passage).to_owned();
        let page = cx.entity().downgrade();
        let choice = segmented(
            leak_group(key),
            &action,
            segments([
                ("off", t!("mueSettings:playback.off")),
                ("button", t!("mueSettings:playback.ask")),
                ("auto", t!("mueSettings:playback.skip")),
            ]),
            move |id, _, cx| {
                page.update(cx, |page, cx| {
                    page.patch_playback(&[key, "action"], Value::from(id), cx)
                })
                .ok();
            },
        );
        let (auto, delay) = (action == "auto", delay_of(passage));
        let fold = format!("skipPassages.{key}");
        let open = auto && self.open_folds.contains(&fold);
        // « Passe seule après 3 s · Régler le délai », sinon ce qu'est ce passage.
        let said = if auto {
            let after = if delay <= 0.0 {
                t!("mueSettings:playback.skipsNow")
            } else {
                t!("mueSettings:playback.skipsAfter", seconds = spoken(delay))
            };
            let label = if open {
                t!("mueSettings:playback.delayHide")
            } else {
                t!("mueSettings:playback.delay")
            };
            div()
                .flex()
                .flex_wrap()
                .gap_x(px(12.0))
                .child(line_hint(after))
                .child(text_link(
                    format!("settings.passage.delay.{key}"),
                    label,
                    self.fold_click(fold, cx),
                ))
        } else {
            line_hint(t!(&format!("preferences:{hint}")))
        };
        let head = div().child(line_title(t!(&format!("preferences:{title}")))).child(said);
        let row = line_with(head, Some(choice.into_any_element()));
        if !open {
            return div().child(row);
        }
        div().child(row).child(self.passage_delay(key, passage, cx))
    }

    /// L'encart d'un passage qui se passe seul : le décompte, le délai.
    fn passage_delay(&self, key: &'static str, passage: &Value, cx: &mut Context<Self>) -> gpui::Div {
        let countdown = passage["countdownVisible"].as_bool().unwrap_or(true);
        let delay = delay_of(passage);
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
        let rows = [
            sub_setting(
                t!("preferences:segmentCountdownTitle"),
                Some(t!("preferences:segmentCountdownHint")),
                Some(toggle.into_any_element()),
            )
            .into_any_element(),
            delay_slider(
                leak_probe("delay-slider", key),
                t!("preferences:segmentDelayLabel"),
                seconds_label(delay),
                t!("preferences:segmentDelayHint"),
                range,
                false,
            )
            .into_any_element(),
        ];
        inset().child(lines(rows))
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
