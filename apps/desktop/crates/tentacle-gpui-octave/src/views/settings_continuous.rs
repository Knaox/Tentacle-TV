//! « Lecture continue » des Réglages d'Octave (M-17, vague 4M) : quand la file se termine, répétition coupée,
//! Octave enchaîne sur des titres suggérés par le serveur. Réglage de l'APPAREIL (`tentacle_octave_continuous` :
//! absent ou « 1 » allumé, « 0 » coupé — la clé du web et du mobile), affiché seulement si le serveur sert la suite
//! d'une file (fonction `octave.continuous` ← capacité `music.suggestions`). Ce qui décide vit dans le moteur
//! (`core/…/octave/continuation/`) : cette vue ne dit que le réglage.

use gpui::{AnyElement, App, IntoElement};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::{device, session, t};

use super::settings_line::line;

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
    Some(super::settings_line::section(
        t!("music:suggestions.continuous.label"),
        String::new(),
        "device",
        fields,
    ))
}

/// La dalle, ou rien si le serveur ne sert pas la suite d'une file.
fn fields(cx: &mut App) -> Option<AnyElement> {
    if !offered(cx) {
        return None;
    }
    let switch = Switch::new("octave-continuous-switch", on(cx)).on_change(|on, window, cx| {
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
    });
    Some(
        line(
            t!("music:suggestions.continuous.label"),
            t!("music:suggestions.continuous.hint"),
            switch,
        )
        .into_any_element(),
    )
}
