//! Lecture › « D'un épisode à l'autre » › « Épisode suivant » : la fiche « À suivre », son décompte et
//! l'enchaînement, trois réglages INDÉPENDANTS en écriture, chacun disant pourquoi il est sans effet ;
//! puis « Avancé » : l'aperçu animé, la durée (1 à 60 s, au pas de 0,5), l'affiche de fin, le moment où
//! la fiche paraît et les règles par bibliothèque.
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_gpui_kit::components::Range;
use tentacle_gpui_kit::t;

use super::controls::toggle_switch;
use super::group::fold_head;
use super::line::{inset, lines};
use super::page::SettingsPage;
use super::segmented::{segmented, segments};
use super::setting_parts::{delay_slider, leak_probe, sub_setting};

const FOLD: &str = "upNext.advanced";
const COUNTDOWN_S: std::ops::RangeInclusive<f32> = 1.0..=60.0;

/// Le document `next` du compte, lu.
struct Next {
    raw: Value,
    card: bool,
    countdown: bool,
    auto_play: bool,
    final_card: bool,
    seconds: f32,
}

impl Next {
    fn of(raw: Value) -> Self {
        let flag = |key: &str| raw[key].as_bool().unwrap_or(true);
        let seconds = (raw["nextCountdownMs"].as_f64().unwrap_or(10_000.0) / 1000.0) as f32;
        Self {
            card: flag("nextCard"),
            countdown: flag("nextCountdown"),
            auto_play: flag("nextAutoPlay"),
            final_card: flag("nextFinalCard"),
            seconds: seconds.clamp(*COUNTDOWN_S.start(), *COUNTDOWN_S.end()),
            raw,
        }
    }
}

impl SettingsPage {
    fn next(&self) -> Option<Next> {
        let settings = serde_json::to_value(&self.docs.playback.get()?.settings).ok()?;
        Some(Next::of(settings["next"].clone()))
    }

    fn next_switch(&self, field: &'static str, on: bool, cx: &mut Context<Self>) -> AnyElement {
        let page = cx.entity().downgrade();
        toggle_switch(leak_probe("upNext", field), on, 0, move |on, _, cx| {
            let on = *on;
            page.update(cx, |page, cx| {
                page.patch_playback(&["next", field], Value::Bool(on), cx)
            })
            .ok();
        })
        .into_any_element()
    }

    /// L'interrupteur de la ligne : la fiche « À suivre » ; `None` tant que les réglages ne sont pas lus.
    pub(super) fn up_next_toggle(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let next = self.next()?;
        Some(self.next_switch("nextCard", next.card, cx))
    }

    /// Sous la ligne : le décompte, l'enchaînement, puis « Avancé ».
    pub(super) fn up_next(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let next = self.next()?;
        let countdown_hint = if next.card {
            t!("preferences:upNextCountdownHint")
        } else {
            t!("preferences:upNextNeedsCard")
        };
        let auto_hint = if next.countdown {
            t!("preferences:upNextAutoPlayHint")
        } else {
            t!("preferences:upNextNeedsCountdown")
        };
        let open = self.open_folds.contains(FOLD);
        let head = fold_head(
            "settings.upNext.advanced",
            open,
            t!("mueSettings:playback.nextFold").into(),
            Box::new(cx.listener(|page, _, _, cx| {
                if !page.open_folds.remove(FOLD) {
                    page.open_folds.insert(FOLD.to_owned());
                }
                cx.notify();
            })),
        );
        if !open {
            self.docs.next_preview.update(cx, |preview, _| preview.rest());
        }
        let advanced = open.then(|| self.up_next_advanced(&next, cx));
        let edge = tentacle_gpui_kit::theme::palette().border_subtle;
        let rows = lines([
            sub_setting(
                t!("preferences:upNextCountdownTitle"),
                Some(countdown_hint),
                Some(self.next_switch("nextCountdown", next.countdown, cx)),
            )
            .into_any_element(),
            sub_setting(
                t!("preferences:upNextAutoPlayTitle"),
                Some(auto_hint),
                Some(self.next_switch("nextAutoPlay", next.auto_play, cx)),
            )
            .into_any_element(),
            div().child(head).children(advanced).into_any_element(),
        ]);
        Some(rows.border_t_1().border_color(edge).into_any_element())
    }

    fn up_next_advanced(&self, next: &Next, cx: &mut Context<Self>) -> gpui::Div {
        let range_page = cx.entity().downgrade();
        let range = Range::new("settings.upNext.countdown", next.seconds, COUNTDOWN_S)
            .step(0.5)
            .on_change(move |seconds, _, cx| {
                let ms = f64::from(seconds) * 1000.0;
                range_page
                    .update(cx, |page, cx| {
                        page.patch_playback(&["next", "nextCountdownMs"], Value::from(ms), cx)
                    })
                    .ok();
            });
        let countdown_hint = if next.countdown {
            t!("preferences:nextCountdownHint")
        } else {
            t!("preferences:upNextNeedsCountdown")
        };
        let slider = delay_slider(
            "settings.upNext.countdownSlider",
            t!("preferences:nextCountdownLabel"),
            t!("preferences:segmentDelayValue", seconds = next.seconds),
            countdown_hint,
            range,
            !next.countdown,
        );
        let trigger_page = cx.entity().downgrade();
        let trigger = segmented(
            "upNextTrigger",
            next.raw["nextTrigger"].as_str().unwrap_or("outroStart"),
            segments([
                ("outroStart", t!("preferences:upNextTriggerOutroStart")),
                ("beforeEnd", t!("preferences:upNextTriggerBeforeEnd")),
            ]),
            move |id, _, cx| {
                trigger_page
                    .update(cx, |page, cx| {
                        page.patch_playback(&["next", "nextTrigger"], Value::from(id), cx)
                    })
                    .ok();
            },
        );
        // L'aperçu de la combinaison : il ne bat que déplié.
        let preview = self.docs.next_preview.clone();
        let shown = super::up_next_preview::NextShown {
            card: next.card,
            countdown: next.countdown,
            auto_play: next.auto_play,
            countdown_ms: f64::from(next.seconds) * 1000.0,
        };
        preview.update(cx, |preview, cx| preview.show(shown, cx));
        let rows = [
            div().py(px(14.0)).child(preview).into_any_element(),
            slider.into_any_element(),
            sub_setting(
                t!("preferences:upNextFinalCardTitle"),
                Some(t!("preferences:upNextFinalCardHint")),
                Some(self.next_switch("nextFinalCard", next.final_card, cx)),
            )
            .into_any_element(),
            sub_setting(
                t!("preferences:upNextTriggerLabel"),
                Some(t!("preferences:upNextTriggerHint")),
                Some(trigger.into_any_element()),
            )
            .into_any_element(),
            // Sans générique détecté : le repère, par bibliothèque.
            self.before_end(&next.raw, cx),
        ];
        inset().child(lines(rows))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Next;

    #[test]
    fn an_unwritten_document_reads_as_everything_on_and_ten_seconds() {
        let next = Next::of(json!({}));
        assert!(next.card && next.countdown && next.auto_play && next.final_card);
        assert_eq!(next.seconds, 10.0);
        let next = Next::of(json!({ "nextCard": false, "nextCountdownMs": 900_000 }));
        assert!(!next.card && next.countdown);
        assert_eq!(next.seconds, 60.0);
    }
}
