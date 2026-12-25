//! Le réglage « Animations » (Réglages › Apparence) : `Auto` suit le système, `Always` les joue toujours,
//! `Reduced` les calme toujours. Gardé sur l'appareil ; absent ou illisible, `Auto`.
//!
//! Il n'y a qu'UNE réponse à « les animations se jouent-elles ? » : `device::reduced_motion()`. GPUI a la sienne
//! (`App::reduce_motion`, que lisent ses animations et plusieurs de nos briques) : `settle` la lui recopie, avec la
//! bride à 30 images par seconde de l'économie d'énergie. Tout changement passe par lui.
use std::sync::atomic::{AtomicU8, Ordering};

use gpui::{App, PowerMode};

use crate::device;

/// La clé du réglage : `auto`, `always`, `reduced`. Jamais renommée.
const KEY: &str = "tentacle_animations";

static CHOICE: AtomicU8 = AtomicU8::new(MotionChoice::Auto as u8);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MotionChoice {
    #[default]
    Auto,
    Always,
    Reduced,
}

impl MotionChoice {
    pub const ALL: [Self; 3] = [Self::Auto, Self::Always, Self::Reduced];

    pub fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Always => "always",
            Self::Reduced => "reduced",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|choice| choice.key() == key)
            .unwrap_or_default()
    }

    /// PUR : les animations se calment-elles, le système le demandant (`asked`) ou non ?
    pub(crate) fn calms(self, asked: bool) -> bool {
        match self {
            Self::Auto => asked,
            Self::Always => false,
            Self::Reduced => true,
        }
    }

    /// PUR : l'économie d'énergie du système (`saving`) vaut-elle pour l'app ? « Toujours » l'écarte.
    pub(crate) fn saves(self, saving: bool) -> bool {
        saving && self != Self::Always
    }
}

/// Au lancement (la coquille), avant la fenêtre.
pub fn install(cx: &mut App) {
    let kept = device::get(KEY, cx).unwrap_or_default();
    CHOICE.store(MotionChoice::from_key(&kept) as u8, Ordering::Relaxed);
    settle(cx);
}

pub fn choice() -> MotionChoice {
    let kept = CHOICE.load(Ordering::Relaxed);
    MotionChoice::ALL
        .into_iter()
        .find(|choice| *choice as u8 == kept)
        .unwrap_or_default()
}

pub fn set(choice: MotionChoice, cx: &mut App) {
    device::set(KEY, choice.key(), cx);
    CHOICE.store(choice as u8, Ordering::Relaxed);
    settle(cx);
    cx.refresh_windows();
}

/// GPUI dit la même chose que `device` : mouvement réduit, et la bride de ses fenêtres (30 images par seconde en
/// `LowPower`), pour toutes — la principale, le PiP, les surgissantes.
pub fn settle(cx: &mut App) {
    cx.set_reduce_motion(device::reduced_motion());
    cx.override_power_mode(Some(if device::power_saving() {
        PowerMode::LowPower
    } else {
        PowerMode::Unknown
    }));
}

#[cfg(test)]
mod tests {
    use super::MotionChoice::{self, Always, Auto, Reduced};

    #[test]
    fn a_choice_survives_its_key_and_anything_else_is_auto() {
        for choice in MotionChoice::ALL {
            assert_eq!(MotionChoice::from_key(choice.key()), choice);
        }
        assert_eq!(MotionChoice::from_key(""), Auto);
        assert_eq!(MotionChoice::from_key("abîmé"), Auto);
    }

    #[test]
    fn auto_follows_the_system_and_the_two_others_ignore_it() {
        assert_eq!([false, true].map(|asked| Auto.calms(asked)), [false, true]);
        assert_eq!([false, true].map(|asked| Always.calms(asked)), [false, false]);
        assert_eq!([false, true].map(|asked| Reduced.calms(asked)), [true, true]);
    }

    #[test]
    fn always_also_lifts_the_power_saving_and_reduced_never_invents_one() {
        assert_eq!(
            [Auto, Always, Reduced].map(|choice| choice.saves(true)),
            [true, false, true]
        );
        assert_eq!([Auto, Always, Reduced].map(|choice| choice.saves(false)), [false; 3]);
    }

    /// `device` et GPUI disent la même chose, dans les deux sens.
    #[gpui::test]
    fn gpui_says_what_device_says(cx: &mut gpui::TestAppContext) {
        use crate::device;
        cx.update(|cx| {
            for (reduce, saving) in [(false, false), (true, false), (false, true), (false, false)] {
                device::set_reduced_motion(reduce);
                device::set_power_saving(saving);
                super::settle(cx);
                assert_eq!(cx.reduce_motion(), device::reduced_motion());
                assert_eq!(cx.power_mode() == gpui::PowerMode::LowPower, device::power_saving());
            }
        });
    }
}
