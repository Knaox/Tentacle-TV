//! « Transition douce » des Réglages d'Octave — `settings/CrossfadeSetting.tsx` : l'interrupteur, puis la
//! durée du fondu (2 à 12 s, au pas d'une seconde) quand il est allumé. Un réglage de l'APPAREIL
//! (`tentacle_octave_crossfade`, la durée en ms, « 0 » coupée ; rien de choisi : allumée, 5 s), appliqué au
//! lecteur aussitôt, même pendant l'écoute (`setCrossfade`) ; aucune capacité serveur.

use gpui::{AnyElement, App, div, prelude::*, px};
use serde_json::json;
use tentacle_gpui_kit::components::{Range, Switch};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{device, engine, t};

use crate::data::door;

/// ⚠️ Traverse le stockage : jamais renommée (`CROSSFADE_STORAGE_KEY` du moteur).
const KEY: &str = "tentacle_octave_crossfade";
const MIN_S: f32 = 2.0;
const MAX_S: f32 = 12.0;
const DEFAULT_MS: f64 = 5_000.0;

/// La durée gardée (`stored_crossfade_ms`) : rien ou illisible → 5 s ; sinon bornée à 2-12 s, « 0 » coupée.
pub fn stored_ms(cx: &App) -> f64 {
    match device::get(KEY, cx)
        .as_deref()
        .map(str::trim)
        .filter(|raw| !raw.is_empty())
    {
        None => DEFAULT_MS,
        Some(raw) => match raw.parse::<f64>() {
            Ok(value) if value.is_finite() && value <= 0.0 => 0.0,
            Ok(value) if value.is_finite() => (value / 1000.0).round().clamp(MIN_S as f64, MAX_S as f64) * 1000.0,
            _ => DEFAULT_MS,
        },
    }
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

/// Le contenu de la dalle (la section et sa pastille sont posées par la page).
pub fn fields(cx: &App) -> AnyElement {
    let p = theme::palette();
    let ms = stored_ms(cx);
    let on = ms > 0.0;
    let seconds = (ms / 1000.0) as f32;
    let row = div()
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
                        .child(t!("octaveShell:crossfade.label")),
                )
                .child(
                    div()
                        .mt_1()
                        .text_xs()
                        .line_height(px(19.5))
                        .text_color(p.text_tertiary)
                        .child(t!("octaveShell:crossfade.hint")),
                ),
        )
        .child(
            Switch::new("octave-crossfade-switch", on)
                .on_change(|on, _, cx| set_ms(if on { DEFAULT_MS } else { 0.0 }, cx)),
        );
    div()
        .child(row)
        .when(on, |section| {
            section.child(
                div()
                    .px_5()
                    .pb_5()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(WEIGHT_MEDIUM)
                                    .text_color(p.text_primary)
                                    .child(t!("octaveShell:crossfade.duration")),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(WEIGHT_SEMIBOLD)
                                    .text_color(p.text_secondary)
                                    .child(t!("octaveShell:crossfade.seconds", count = seconds as i64)),
                            ),
                    )
                    .child(
                        div().mt_3().w_full().max_w(px(320.0)).child(
                            Range::new("octave-crossfade", seconds, MIN_S..=MAX_S)
                                .step(1.0)
                                .on_change(|value, _, cx| set_ms(f64::from(value.round()) * 1000.0, cx)),
                        ),
                    ),
            )
        })
        .into_any_element()
}
