//! L'ÉNERGIE de la houle — `motion/oceanEnergyStore.ts`, `useOceanEnergy.ts` : UN relevé du niveau pour toutes
//! les houles à l'écran. Tant qu'une houle ROULE (elle demande son allure à chaque image qu'elle dessine), le
//! niveau du son est lu cinq fois par seconde sur le moteur audio (`OctavePlayer::level` : le filtre de mesure
//! de mpv) et passe par la règle du MOTEUR (`octave.page` › `swellEnergy`) ; personne ne roule : plus une seule
//! lecture. Sans mesure (pause, moteur absent, mouvement réduit), la houle garde son allure de toujours.

use std::time::{Duration, Instant};

use gpui::{App, Global};
use serde_json::{Value, json};
use tentacle_gpui_kit::{device, engine};

use super::{energy_bench, runtime};
use crate::data::door;

/// `LEVEL_POLL_MS` : le pas du relevé.
const POLL: Duration = Duration::from_millis(200);
/// `ENERGY_GRACE_MS` : parti moins longtemps que cela (un titre qui change de rangée), l'énergie est gardée.
const GRACE: Duration = Duration::from_secs(3);
/// Une houle qui n'a rien dessiné depuis ce temps ne roule plus : le relevé s'arrête.
const WANTED: Duration = Duration::from_millis(600);

/// L'allure d'une houle : la vitesse de ses mouvements, la hauteur de ses crêtes (`SwellDrive`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drive {
    pub rate: f32,
    pub amplitude: f32,
}

/// `NEUTRAL_DRIVE` : l'allure de toujours.
pub const NEUTRAL: Drive = Drive {
    rate: 1.0,
    amplitude: 1.0,
};

struct Energy {
    /// L'état de la règle, tel que le moteur le rend (opaque ici).
    state: Value,
    drive: Drive,
    /// Le titre mesuré : un autre titre a sa propre moyenne.
    track: Option<String>,
    /// Le dernier niveau relevé (la trace du banc).
    level: Option<f64>,
    /// La dernière image d'une houle qui roule.
    wanted_at: Instant,
    /// L'instant où le relevé s'est arrêté.
    left_at: Option<Instant>,
    polling: bool,
}

impl Global for Energy {}

/// L'allure de la houle à cet instant. À appeler au rendu d'une houle QUI ROULE (la musique joue, elle est à
/// l'écran) : c'est ce qui tient le relevé en vie.
pub fn drive(cx: &mut App) -> Drive {
    if device::reduced_motion() || !engine::is_installed(cx) {
        return NEUTRAL;
    }
    let now = Instant::now();
    if !cx.has_global::<Energy>() {
        cx.set_global(Energy {
            state: Value::Null,
            drive: NEUTRAL,
            track: None,
            level: None,
            wanted_at: now,
            left_at: None,
            polling: false,
        });
    }
    let energy = cx.global_mut::<Energy>();
    energy.wanted_at = now;
    if !energy.polling {
        // Parti depuis trop longtemps : on repart de l'allure de toujours.
        if energy.left_at.is_some_and(|left| now.duration_since(left) > GRACE) {
            energy.state = Value::Null;
            energy.drive = NEUTRAL;
        }
        energy.polling = true;
        energy.left_at = None;
        poll(cx);
    }
    cx.global::<Energy>().drive
}

/// Le relevé : un pas toutes les `POLL`, tant qu'une houle roule.
fn poll(cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let mut last = Instant::now();
        loop {
            cx.background_executor().timer(POLL).await;
            let now = Instant::now();
            // Ce que l'écran sait à cet instant : une houle roule-t-elle encore, quel titre, quel niveau.
            let ask = cx.update(|cx| {
                let (wanted, state, shown, before) = {
                    let energy = cx.global::<Energy>();
                    let wanted = now.duration_since(energy.wanted_at) <= WANTED;
                    (wanted, energy.state.clone(), energy.drive, energy.track.clone())
                };
                let Some(player) = runtime::existing(cx).filter(|_| wanted) else {
                    // Plus de houle qui roule (ou plus de lecteur) : le relevé s'arrête.
                    let energy = cx.global_mut::<Energy>();
                    energy.polling = false;
                    energy.left_at = Some(now);
                    return None;
                };
                let (track, level) = {
                    let player = player.read(cx);
                    let track = player.snapshot.current.as_ref().map(|track| track.key.clone());
                    (track, energy_bench::level(player.level()))
                };
                let changed = track != before;
                {
                    let energy = cx.global_mut::<Energy>();
                    energy.track = track;
                    energy.level = level;
                }
                Some(
                    json!({ "type": "page", "op": "swellEnergy", "state": state, "levelDb": level,
                    "dtMs": now.duration_since(last).as_secs_f64() * 1000.0, "trackChanged": changed,
                    "shown": { "rate": shown.rate, "amplitude": shown.amplitude } }),
                )
            });
            last = now;
            let Some(ask) = ask else { break };
            let Ok(told) = door::ask(&client, ask).await else {
                continue;
            };
            let swell = &told["swell"];
            let number = |value: &Value| value.as_f64().map(|n| n as f32);
            cx.update(|cx| {
                let energy = cx.global_mut::<Energy>();
                energy.state = swell["state"].clone();
                if swell["changed"] == true
                    && let (Some(rate), Some(amplitude)) =
                        (number(&swell["drive"]["rate"]), number(&swell["drive"]["amplitude"]))
                {
                    energy.drive = Drive { rate, amplitude };
                }
                energy_bench::trace(energy.level, energy.drive);
            });
        }
    })
    .detach();
}
