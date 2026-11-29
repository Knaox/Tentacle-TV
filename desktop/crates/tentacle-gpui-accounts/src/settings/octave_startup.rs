//! Accueil et découverte › « Au démarrage, ouvrir » (`OctaveStartupSetting.tsx`) : trois choix
//! d'un coup — dernier mode utilisé, Octave, Tentacle —, réglage de CET appareil
//! (`tentacle_octave_startup` : `last` | `octave` | `tentacle`, clé qui ne se renomme jamais ; le
//! défaut `last` ne s'écrit pas, la clé absente le vaut). Effet au prochain lancement. La ligne
//! n'existe qu'avec la musique : le catalogue la garde par `octave`.
use gpui::{AnyElement, App, Context, IntoElement, ParentElement, Styled, div, px};
use tentacle_gpui_kit::{device, t, theme};

use super::page::SettingsPage;
use super::segmented::{Segment, segmented};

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

impl SettingsPage {
    pub(super) fn octave_startup(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = theme::palette();
        let segments = CHOICES
            .iter()
            .map(|(id, label)| Segment {
                id,
                label: t!(label).into(),
            })
            .collect();
        let page = cx.entity().downgrade();
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(segmented("octaveStartup", chosen(cx), segments, move |id| {
                    let page = page.clone();
                    Box::new(move |_, _, cx| {
                        choose(id, cx);
                        page.update(cx, |_, cx| cx.notify()).ok();
                    })
                }))
                .child(
                    div()
                        .text_size(px(12.0))
                        .line_height(px(19.5))
                        .text_color(p.text_tertiary)
                        .child(t!("music:mode.startupHint")),
                )
                .into_any_element(),
        )
    }
}
