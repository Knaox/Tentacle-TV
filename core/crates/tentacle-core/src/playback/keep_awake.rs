//! L'ORDINATEUR NE S'ENDORT PAS PENDANT UNE LECTURE (M-4, vague 4M) — ce que l'app TIENT du
//! système, décidé ici ; chaque système l'applique (macOS : une assertion d'alimentation ; Linux :
//! le portail d'inhibition ; Windows : l'état d'exécution du fil).
//!
//! Le constat : libmpv embarquée n'a pas de fenêtre à elle, son `stop-screensaver` ne tient rien —
//! un film regardé sans toucher la souris voyait l'écran s'éteindre au délai du système.
//!
//! La règle :
//! - une source qui a une IMAGE (le lecteur, son PiP, une bande-annonce ouverte) et qui joue tient
//!   l'ÉCRAN — et donc le système ;
//! - en pause (ou finie, son dernier écran encore là), elle le tient encore le temps d'une GRÂCE :
//!   une pause posée par un autre (la salle Watch Together) ou par la fin d'un épisode n'est pas un
//!   geste sur CET ordinateur, dont le délai d'inactivité a pu s'écouler depuis longtemps — sans
//!   grâce l'écran s'éteindrait dans la seconde. Passée la grâce, tout est rendu : un film laissé en
//!   pause ne tient pas un portable éveillé toute la nuit ;
//! - une source SANS image (la musique) qui joue tient le SYSTÈME seulement : l'écran peut
//!   s'éteindre, la musique continue. En pause, elle ne tient rien ;
//! - arrêtée, en échec, fermée : rien.
//!
//! Plusieurs sources à la fois (un PiP et de la musique) : le plus fort des deux l'emporte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Ce que l'app tient du système. L'ordre est celui de la force : `Display` contient `System`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "KeepAwakeHold")]
pub enum Hold {
    /// Rien : l'écran s'éteint et le système s'endort à leurs délais.
    Nothing,
    /// Le système reste éveillé ; l'écran peut s'éteindre.
    System,
    /// L'écran reste allumé, et le système éveillé.
    Display,
}

/// Ce que fait une source de lecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "KeepAwakeActivity")]
pub enum Activity {
    /// Rien d'ouvert, lecture arrêtée ou en échec.
    Stopped,
    /// Elle joue — chargement et remplissage compris : l'image ou le son vont venir.
    Playing,
    /// En pause, ou finie avec son dernier écran encore là, depuis tant de millisecondes.
    Paused { for_ms: u64 },
}

/// Une source de lecture : a-t-elle une image, que fait-elle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "KeepAwakeSource")]
pub struct Source {
    pub picture: bool,
    pub activity: Activity,
}

/// La grâce d'une pause (millisecondes) : cinq minutes — plus long que la pause d'une salle ou
/// qu'un aller-retour à la cuisine, bien plus court qu'une nuit.
pub const PAUSE_GRACE_MS: u64 = 5 * 60 * 1000;

/// Ce qu'UNE source tient.
pub fn hold_of(source: Source) -> Hold {
    match (source.picture, source.activity) {
        (_, Activity::Stopped) => Hold::Nothing,
        (true, Activity::Playing) => Hold::Display,
        (true, Activity::Paused { for_ms }) if for_ms < PAUSE_GRACE_MS => Hold::Display,
        (true, Activity::Paused { .. }) => Hold::Nothing,
        (false, Activity::Playing) => Hold::System,
        (false, Activity::Paused { .. }) => Hold::Nothing,
    }
}

/// Ce que l'app tient : le plus fort de ce que tiennent ses sources.
pub fn decide(sources: &[Source]) -> Hold {
    sources.iter().copied().map(hold_of).max().unwrap_or(Hold::Nothing)
}

/// Dans combien de millisecondes la règle changera d'avis SANS nouvel évènement (la fin d'une
/// grâce) : l'hôte arme un minuteur de cette durée et redemande. `None` : rien à attendre.
pub fn recheck_in_ms(sources: &[Source]) -> Option<u64> {
    sources
        .iter()
        .filter_map(|source| match (source.picture, source.activity) {
            (true, Activity::Paused { for_ms }) if for_ms < PAUSE_GRACE_MS => Some(PAUSE_GRACE_MS - for_ms),
            _ => None,
        })
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn video(activity: Activity) -> Source {
        Source {
            picture: true,
            activity,
        }
    }

    const fn music(activity: Activity) -> Source {
        Source {
            picture: false,
            activity,
        }
    }

    #[test]
    fn a_playing_video_holds_the_display_and_playing_music_only_the_system() {
        assert_eq!(decide(&[video(Activity::Playing)]), Hold::Display);
        assert_eq!(decide(&[music(Activity::Playing)]), Hold::System);
        assert_eq!(decide(&[]), Hold::Nothing);
        assert_eq!(
            decide(&[video(Activity::Stopped), music(Activity::Stopped)]),
            Hold::Nothing
        );
    }

    #[test]
    fn a_paused_video_holds_through_its_grace_then_gives_everything_back() {
        let paused = |for_ms| video(Activity::Paused { for_ms });
        assert_eq!(decide(&[paused(0)]), Hold::Display);
        assert_eq!(decide(&[paused(PAUSE_GRACE_MS - 1)]), Hold::Display);
        assert_eq!(decide(&[paused(PAUSE_GRACE_MS)]), Hold::Nothing);
        assert_eq!(decide(&[paused(8 * 60 * 60 * 1000)]), Hold::Nothing);
        // La musique en pause ne tient rien, tout de suite.
        assert_eq!(decide(&[music(Activity::Paused { for_ms: 0 })]), Hold::Nothing);
    }

    #[test]
    fn the_strongest_source_wins() {
        // Un PiP qui joue pendant que la musique est en pause, et l'inverse.
        assert_eq!(
            decide(&[music(Activity::Paused { for_ms: 0 }), video(Activity::Playing)]),
            Hold::Display
        );
        assert_eq!(
            decide(&[
                video(Activity::Paused { for_ms: PAUSE_GRACE_MS }),
                music(Activity::Playing)
            ]),
            Hold::System
        );
        assert!(Hold::Display > Hold::System && Hold::System > Hold::Nothing);
    }

    #[test]
    fn the_rule_asks_to_be_asked_again_at_the_end_of_a_grace() {
        assert_eq!(recheck_in_ms(&[video(Activity::Playing)]), None);
        assert_eq!(recheck_in_ms(&[music(Activity::Paused { for_ms: 10 })]), None);
        assert_eq!(
            recheck_in_ms(&[video(Activity::Paused { for_ms: 1_000 })]),
            Some(PAUSE_GRACE_MS - 1_000)
        );
        // Deux pauses : la première grâce à finir.
        assert_eq!(
            recheck_in_ms(&[
                video(Activity::Paused { for_ms: 1_000 }),
                video(Activity::Paused { for_ms: 200_000 })
            ]),
            Some(PAUSE_GRACE_MS - 200_000)
        );
        // Grâce finie : plus rien à attendre, et à l'échéance exacte la règle a déjà rendu.
        let done = [video(Activity::Paused { for_ms: PAUSE_GRACE_MS })];
        assert_eq!(recheck_in_ms(&done), None);
        assert_eq!(decide(&done), Hold::Nothing);
    }
}
