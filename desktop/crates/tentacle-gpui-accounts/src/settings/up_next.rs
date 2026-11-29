//! Lecture › « D'un épisode à l'autre » › « Épisode suivant » (`UpNextPanel`) : la fiche « à
//! suivre », puis dans un encart `--surface-2` son décompte, l'enchaînement et la durée (1 à 60 s,
//! au pas de 0,5) — trois réglages INDÉPENDANTS en écriture, chacun disant pourquoi il est sans
//! effet ; puis « Avancé » (en ligne) : l'affiche de fin et le moment où la fiche paraît. Ouvert
//! d'emblée quand les réglages ne sont plus ceux d'un mode.
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::PlaybackPreset;
use tentacle_gpui_kit::components::Range;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::controls::toggle_switch;
use super::page::SettingsPage;
use super::segmented::{Segment, segmented};
use super::setting_parts::{delay_slider, sub_setting};

const FOLD: &str = "upNext.advanced";
const COUNTDOWN_S: std::ops::RangeInclusive<f32> = 1.0..=60.0;

/// Le mode « Personnalisé » vu par la page : le dernier constaté, et celui de l'ARRIVÉE.
#[derive(Default)]
pub(super) struct CustomMode {
    seen: Option<bool>,
    pub(super) on_arrival: bool,
}

impl CustomMode {
    /// Constate le mode ; `true` : le repli des épisodes s'ouvre (le mode vient de le devenir).
    fn observe(&mut self, custom: bool) -> bool {
        let was = self.seen.replace(custom);
        if was.is_none() {
            self.on_arrival = custom;
        }
        custom && was != Some(true)
    }
}

impl SettingsPage {
    /// Le mode « Personnalisé » ouvre les replis « Avancé » comme CEF : celui des épisodes chaque fois
    /// que les réglages le DEVIENNENT (`openSignal` d'`AdvancedFold`, jamais refermé seul), celui des
    /// passages d'après le mode lu à l'ARRIVÉE seulement (`defaultOpen`) — ajouter une règle « avant la
    /// fin » rend les réglages personnalisés, et ne doit pas ouvrir un repli au-dessus du pointeur.
    pub(super) fn follow_custom_mode(&mut self) {
        let Some(custom) = self
            .docs
            .playback
            .get()
            .map(|view| view.preset == PlaybackPreset::Custom)
        else {
            return;
        };
        if self.custom_mode.observe(custom) {
            self.open_folds.insert(FOLD.to_owned());
        }
    }

    /// Une bascule de `next.<field>` (`SettingToggleRow`).
    fn next_toggle(
        &self,
        field: &'static str,
        title: &str,
        hint: String,
        on: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let page = cx.entity().downgrade();
        let toggle = toggle_switch(
            super::setting_parts::leak_probe("upNext", field),
            on,
            0,
            move |on, _, cx| {
                let on = *on;
                page.update(cx, |page, cx| {
                    page.patch_playback(&["next", field], Value::Bool(on), cx)
                })
                .ok();
            },
        );
        sub_setting(
            t!(&format!("preferences:{title}")),
            Some(hint),
            Some(toggle.into_any_element()),
        )
    }

    /// Le panneau ; `None` tant que les réglages ne sont pas lus.
    pub(super) fn up_next(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let view = self.docs.playback.get()?;
        let settings = serde_json::to_value(&view.settings).ok()?;
        let next = &settings["next"];
        let flag = |key: &str| next[key].as_bool().unwrap_or(true);
        let (card, countdown, auto_play, final_card) = (
            flag("nextCard"),
            flag("nextCountdown"),
            flag("nextAutoPlay"),
            flag("nextFinalCard"),
        );
        let seconds = ((next["nextCountdownMs"].as_f64().unwrap_or(10_000.0) / 1000.0) as f32)
            .clamp(*COUNTDOWN_S.start(), *COUNTDOWN_S.end());
        let p = theme::palette();
        let range_page = cx.entity().downgrade();
        let range = Range::new("settings.upNext.countdown", seconds, COUNTDOWN_S)
            .step(0.5)
            .on_change(move |seconds, _, cx| {
                let ms = f64::from(seconds) * 1000.0;
                range_page
                    .update(cx, |page, cx| {
                        page.patch_playback(&["next", "nextCountdownMs"], Value::from(ms), cx)
                    })
                    .ok();
            });
        let boxed = div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .p(px(16.0))
            .child(self.next_toggle(
                "nextCountdown",
                "upNextCountdownTitle",
                t!(if card {
                    "preferences:upNextCountdownHint"
                } else {
                    "preferences:upNextNeedsCard"
                }),
                countdown,
                cx,
            ))
            .child(self.next_toggle(
                "nextAutoPlay",
                "upNextAutoPlayTitle",
                t!(if countdown {
                    "preferences:upNextAutoPlayHint"
                } else {
                    "preferences:upNextNeedsCountdown"
                }),
                auto_play,
                cx,
            ))
            .child(delay_slider(
                "settings.upNext.countdownSlider",
                t!("preferences:nextCountdownLabel"),
                t!("preferences:segmentDelayValue", seconds = seconds),
                t!(if countdown {
                    "preferences:nextCountdownHint"
                } else {
                    "preferences:upNextNeedsCountdown"
                }),
                range,
                !countdown,
            ));
        let open = self.open_folds.contains(FOLD);
        let fold_head = div()
            .id("settings.upNext.advanced")
            .relative()
            .children(tentacle_gpui_kit::bench::probe("settings.upNext.advanced"))
            .min_h(px(40.0))
            .mx(px(-8.0))
            .px(px(8.0))
            .py(px(6.0))
            .rounded(theme::RADIUS_MD)
            .flex()
            .items_center()
            .gap(px(12.0))
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_faint))
            .child(icon(
                if open { Icon::CaretDown } else { Icon::CaretRight },
                px(14.0),
                p.text_tertiary,
            ))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(t!("settingsWeb:advanced.title")),
                    )
                    .children((!open).then(|| {
                        div()
                            .truncate()
                            .text_size(px(13.0))
                            .line_height(px(21.125))
                            .text_color(p.text_tertiary)
                            .child(SharedString::from(t!("settingsWeb:advanced.upNext")))
                    })),
            )
            .on_click(cx.listener(move |page, _, _, cx| {
                if open {
                    page.open_folds.remove(FOLD);
                } else {
                    page.open_folds.insert(FOLD.to_owned());
                }
                cx.notify();
            }));
        let trigger = next["nextTrigger"].as_str().unwrap_or("outroStart").to_owned();
        let trigger_page = cx.entity().downgrade();
        let trigger_choice = segmented(
            "upNextTrigger",
            &trigger,
            vec![
                Segment {
                    id: "outroStart",
                    label: t!("preferences:upNextTriggerOutroStart").into(),
                },
                Segment {
                    id: "beforeEnd",
                    label: t!("preferences:upNextTriggerBeforeEnd").into(),
                },
            ],
            move |id: &'static str| -> super::group::Click {
                let page = trigger_page.clone();
                Box::new(move |_, _, cx| {
                    page.update(cx, |page, cx| {
                        page.patch_playback(&["next", "nextTrigger"], Value::from(id), cx)
                    })
                    .ok();
                })
            },
        );
        let before_end = self.before_end(next, cx);
        let advanced = open.then(|| {
            div()
                .pt(px(12.0))
                .flex()
                .flex_col()
                .gap(px(20.0))
                .child(self.next_toggle(
                    "nextFinalCard",
                    "upNextFinalCardTitle",
                    t!("preferences:upNextFinalCardHint"),
                    final_card,
                    cx,
                ))
                .child(sub_setting(
                    t!("preferences:upNextTriggerLabel"),
                    Some(t!("preferences:upNextTriggerHint")),
                    Some(trigger_choice.into_any_element()),
                ))
                // Sans générique détecté : le repère, par bibliothèque (`BeforeEndRules`).
                .child(before_end)
        });
        // L'aperçu de la combinaison (`NextEpisodePreview`), sous l'encart.
        let preview = self.docs.next_preview.clone();
        let shown = super::up_next_preview::NextShown {
            card,
            countdown,
            auto_play,
            countdown_ms: f64::from(seconds) * 1000.0,
        };
        preview.update(cx, |preview, cx| preview.show(shown, cx));
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(20.0))
                .child(self.next_toggle(
                    "nextCard",
                    "upNextCardTitle",
                    t!("preferences:upNextCardHint"),
                    card,
                    cx,
                ))
                .child(boxed)
                .child(preview.into_any_element())
                .child(div().child(fold_head).children(advanced))
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::CustomMode;

    #[test]
    fn the_custom_mode_opens_the_folds_like_cef() {
        // Arrivée en mode « Par défaut » : rien d'ouvert, et le repli des passages ne s'ouvrira pas.
        let mut mode = CustomMode::default();
        assert!(!mode.observe(false));
        assert!(!mode.on_arrival);
        // Une règle ajoutée rend les réglages personnalisés : le repli des épisodes s'ouvre, UNE fois.
        assert!(mode.observe(true));
        assert!(!mode.observe(true));
        assert!(!mode.on_arrival);
        // Arrivée en « Personnalisé » : les deux replis ouverts d'emblée.
        let mut arrived = CustomMode::default();
        assert!(arrived.observe(true));
        assert!(arrived.on_arrival);
    }
}
