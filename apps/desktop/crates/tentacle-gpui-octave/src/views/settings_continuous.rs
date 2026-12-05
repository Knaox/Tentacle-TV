//! « Lecture continue » des Réglages d'Octave (M-17, vague 4M) : quand la file se termine, répétition coupée,
//! Octave enchaîne sur des titres suggérés par le serveur. Réglage de l'APPAREIL (`tentacle_octave_continuous` :
//! absent ou « 1 » allumé, « 0 » coupé — la clé du web et du mobile), affiché seulement si le serveur sert la suite
//! d'une file (fonction `octave.continuous` ← capacité `music.suggestions`). Ce qui décide vit dans le moteur
//! (`core/…/octave/continuation/`) : cette vue ne dit que le réglage.

use gpui::{AnyElement, App, div, prelude::*, px};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{device, session, t};

/// La clé de l'appareil — elle traverse (web, mobile, moteur) : jamais renommée.
const KEY: &str = "tentacle_octave_continuous";

/// Le serveur sert-il la suite d'une file ?
fn offered(cx: &App) -> bool {
    session::features(cx).is_some_and(|view| {
        view.settled
            && view
                .features
                .iter()
                .any(|feature| feature.key == "octave.continuous" && feature.available)
    })
}

/// Le réglage : allumé sauf « 0 ».
pub fn on(cx: &App) -> bool {
    device::get(KEY, cx).as_deref() != Some("0")
}

/// La section « Lecture continue » des Réglages (réglage de l'appareil), ou rien sans la fonction.
pub fn section(cx: &mut App) -> Option<gpui::Div> {
    let fields = fields(cx)?;
    let title = t!("music:suggestions.continuous.label");
    Some(super::settings::scoped_section(title, String::new(), "device", fields))
}

/// La dalle, ou rien si le serveur ne sert pas la suite d'une file.
fn fields(cx: &mut App) -> Option<AnyElement> {
    if !offered(cx) {
        return None;
    }
    let p = theme::palette();
    Some(
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap_4()
            .p_5()
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(WEIGHT_MEDIUM)
                            .text_color(p.text_primary)
                            .child(t!("music:suggestions.continuous.label")),
                    )
                    .child(
                        div()
                            .mt_1()
                            .text_xs()
                            .line_height(px(19.5))
                            .text_color(p.text_tertiary)
                            .child(t!("music:suggestions.continuous.hint")),
                    ),
            )
            .child(
                Switch::new("octave-continuous-switch", on(cx)).on_change(|on, window, cx| {
                    device::set(KEY, if on { "1" } else { "0" }, cx);
                    // Le moteur l'apprend tout de suite : coupée, les suggestions encore à lire quittent la file.
                    let client = tentacle_gpui_kit::engine::client(cx);
                    cx.spawn(async move |_| {
                        let set = serde_json::json!({ "setting": "continuous", "value": on });
                        let ask = serde_json::json!({ "type": "deviceSettings", "set": set });
                        let _ = crate::data::door::ask(&client, ask).await;
                    })
                    .detach();
                    window.refresh();
                }),
            )
            .into_any_element(),
    )
}
