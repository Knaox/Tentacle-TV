//! « Transition douce » des Réglages d'Octave — `settings/CrossfadeSetting.tsx` : l'interrupteur, puis la
//! durée du fondu (2 à 12 s, au pas d'une seconde) quand il est allumé. Un réglage de l'APPAREIL
//! (`tentacle_octave_crossfade`, la durée en ms, « 0 » coupée ; rien de choisi : allumée, 5 s), appliqué au
//! lecteur aussitôt, même pendant l'écoute (`setCrossfade`) ; aucune capacité serveur.

use gpui::{AnyElement, App, div, prelude::*, px};
use serde_json::json;
use tentacle_gpui_kit::components::{Range, Switch};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{device, engine, t};

use super::settings_line::{line, lines};
use crate::data::door;

/// ⚠️ Traverse le stockage : jamais renommée (`CROSSFADE_STORAGE_KEY` du moteur, qui la porte).
const KEY: &str = tentacle_client::CROSSFADE_STORAGE_KEY;
const MIN_S: f32 = tentacle_client::CROSSFADE_MIN_S as f32;
const MAX_S: f32 = tentacle_client::CROSSFADE_MAX_S as f32;
const DEFAULT_MS: f64 = tentacle_client::CROSSFADE_DEFAULT_MS;

/// La durée gardée : la règle du MOTEUR (`stored_crossfade_ms` : rien ou illisible → 5 s ; sinon bornée à
/// 2-12 s, « 0 » coupée), plus une copie ici (audit H-10, A-6).
pub fn stored_ms(cx: &App) -> f64 {
    tentacle_client::stored_crossfade_ms(device::get(KEY, cx).as_deref())
}

/// Garde la durée et la dit au lecteur.
pub fn set_ms(ms: f64, cx: &mut App) {
    // Le glisser redit la même valeur à chaque mouvement : rien ne repart tant qu'elle ne change pas.
    if device::get(KEY, cx).is_some() && (stored_ms(cx) - ms).abs() < 1.0 {
        return;
    }
    device::set(KEY, &format!("{}", ms.round() as i64), cx);
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = door::player(&client, json!({ "do": "setCrossfade", "ms": ms })).await;
    })
    .detach();
    crate::components::fade::poke(cx);
}

/// Les lignes du panneau : l'interrupteur, puis la durée quand il est allumé.
pub fn fields(cx: &App) -> AnyElement {
    let ms = stored_ms(cx);
    let on = ms > 0.0;
    let seconds = (ms / 1000.0) as f32;
    let switch =
        Switch::new("octave-crossfade-switch", on).on_change(|on, _, cx| set_ms(if on { DEFAULT_MS } else { 0.0 }, cx));
    let toggle = line(
        t!("octaveShell:crossfade.label"),
        t!("octaveShell:crossfade.hint"),
        switch,
    );
    let duration = on.then(|| {
        let slider = div()
            .flex()
            .items_center()
            .gap(px(16.0))
            .child(
                div().w(px(260.0)).child(
                    Range::new("octave-crossfade", seconds, MIN_S..=MAX_S)
                        .step(1.0)
                        .on_change(|value, _, cx| set_ms(f64::from(value.round()) * 1000.0, cx)),
                ),
            )
            .child(
                div()
                    .min_w(px(84.0))
                    .text_size(px(15.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(theme::palette().text_primary)
                    .child(t!("octaveShell:crossfade.seconds", count = seconds as i64)),
            );
        line(t!("octaveShell:crossfade.duration"), "", slider).into_any_element()
    });
    lines([toggle.into_any_element()].into_iter().chain(duration)).into_any_element()
}
