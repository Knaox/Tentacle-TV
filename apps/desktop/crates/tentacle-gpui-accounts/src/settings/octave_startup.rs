//! Apparence › Octave › « Au démarrage, ouvrir » (`OctaveStartupSetting.tsx`) : trois choix
//! d'un coup — dernier mode utilisé, Octave, Tentacle —, réglage de CET appareil
//! (`tentacle_octave_startup` : `last` | `octave` | `tentacle`, clé qui ne se renomme jamais ; le
//! défaut `last` ne s'écrit pas, la clé absente le vaut). Effet au prochain lancement. La ligne
//! n'existe qu'avec la musique : le catalogue la garde par `octave`.
use gpui::{AnyElement, App, Context, IntoElement};
use tentacle_gpui_kit::{device, t};

use super::page::SettingsPage;
use super::segmented::{segmented, segments};

/// `OCTAVE_STARTUP_KEY` du moteur (`octave/mode`).
const KEY: &str = "tentacle_octave_startup";
const CHOICES: [(&str, &str); 3] = [
    ("last", "music:mode.startupLast"),
    ("octave", "music:mode.startupOctave"),
    ("tentacle", "music:mode.startupTentacle"),
];

/// Le choix gardé ; une valeur inconnue vaut le défaut (`parseOctaveStartup`).
fn chosen(cx: &App) -> &'static str {
    let raw = device::get(KEY, cx);
    CHOICES
        .iter()
        .map(|(choice, _)| *choice)
        .find(|choice| raw.as_deref() == Some(*choice))
        .unwrap_or("last")
}

fn choose(choice: &str, cx: &App) {
    if choice == "last" {
        device::remove(KEY, cx);
    } else {
        device::set(KEY, choice, cx);
    }
}

/// Le choix, à droite de sa ligne.
pub fn startup_choice(cx: &mut Context<SettingsPage>) -> AnyElement {
    let page = cx.entity().downgrade();
    let words = CHOICES.map(|(id, label)| (id, t!(label)));
    segmented("octaveStartup", chosen(cx), segments(words), move |id, _, cx| {
        choose(id, cx);
        page.update(cx, |_, cx| cx.notify()).ok();
    })
    .into_any_element()
}
