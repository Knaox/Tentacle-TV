//! Le SON retenu d'une lecture à l'autre — `usePlayerVolume.ts` et `useMpvCommands.ts` du web : le
//! volume et la sourdine se gardent SUR L'APPAREIL, aux clés de la référence (celles qu'Electron a
//! laissées, que la reprise de son profil apporte) : `tentacle_player_volume`, un entier de 0 à
//! 100, et `tentacle_player_muted`, « 1 » ou « 0 ». Écrits À L'ACTION — jamais d'après un avis de
//! mpv, dont le premier dit 100 et écraserait la valeur gardée —, reposés sur chaque lecteur neuf
//! (chaque titre ouvert en fait naître un : sans eux, le volume repartait à 100 % à chaque film).
//!
//! ⚠️ Les clés traversent : mêmes noms, mêmes formats que la référence — jamais renommées.
use gpui::{App, Entity, Window};
use tentacle_gpui_kit::device;

use crate::video::Player;

const VOLUME_KEY: &str = "tentacle_player_volume";
const MUTED_KEY: &str = "tentacle_player_muted";

/// Le son gardé : le volume (0 à 1, `None` : jamais réglé — mpv garde son 100) et la sourdine.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SavedSound {
    volume: Option<f64>,
    muted: bool,
}

impl SavedSound {
    /// Lu comme la référence : un nombre de 0 à 100, sinon rien ; la sourdine, « 1 » seulement.
    fn parse(volume: Option<&str>, muted: Option<&str>) -> Self {
        let volume = volume
            .and_then(|text| text.trim().parse::<f64>().ok())
            .filter(|value| (0.0..=100.0).contains(value))
            .map(|value| value / 100.0);
        Self {
            volume,
            muted: muted == Some("1"),
        }
    }

    /// Posé sur un lecteur dont le cœur vient de naître.
    fn apply(self, player: &Player) {
        if let Some(volume) = self.volume {
            player.set_volume(volume);
        }
        if self.muted {
            player.set_muted(true);
        }
    }
}

fn saved(cx: &App) -> SavedSound {
    SavedSound::parse(
        device::get(VOLUME_KEY, cx).as_deref(),
        device::get(MUTED_KEY, cx).as_deref(),
    )
}

/// Le cœur du lecteur naît à l'image suivante (`Player::prepare`), le son gardé posé dessus.
pub(crate) fn prepare_next_frame(player: &Entity<Player>, window: &mut Window, cx: &App) {
    let (player, sound) = (player.clone(), saved(cx));
    // Par une référence FAIBLE : une lecture fermée avant l'image suivante (un autre titre ouvert
    // aussitôt) ne fait pas naître un cœur de mpv et une surface pour rien.
    let player = player.downgrade();
    window.on_next_frame(move |_, cx| {
        let _ = player.update(cx, |player, cx| {
            player.prepare(cx);
            sound.apply(player);
        });
    });
}

/// `String(Math.round(v))` de la référence, `v` de 0 à 100.
fn stored_volume(volume: f64) -> String {
    ((volume.clamp(0.0, 1.0) * 100.0).round() as i64).to_string()
}

/// Le volume choisi (le stockage n'écrit rien quand l'entier ne change pas : un glisser n'écrit
/// qu'à chaque pour cent franchi).
pub(crate) fn save_volume(volume: f64, cx: &App) {
    device::set(VOLUME_KEY, &stored_volume(volume), cx);
}

pub(crate) fn save_muted(muted: bool, cx: &App) {
    device::set(MUTED_KEY, if muted { "1" } else { "0" }, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stored_volume_reads_like_the_reference() {
        let sound = SavedSound::parse(Some("35"), Some("0"));
        assert_eq!(sound.volume, Some(0.35));
        assert!(!sound.muted);
        assert_eq!(SavedSound::parse(Some("100"), Some("1")).volume, Some(1.0));
        assert!(SavedSound::parse(None, Some("1")).muted);
        // Jamais réglé, illisible, hors bornes : rien (mpv garde son 100).
        assert_eq!(SavedSound::parse(None, None).volume, None);
        assert_eq!(SavedSound::parse(Some("fort"), None).volume, None);
        assert_eq!(SavedSound::parse(Some("140"), None).volume, None);
        assert_eq!(SavedSound::parse(Some("-3"), None).volume, None);
        assert_eq!(SavedSound::parse(Some("NaN"), None).volume, None);
        // Un réel de la référence (`Number("55.5")`) se lit aussi.
        assert_eq!(SavedSound::parse(Some("55.5"), None).volume, Some(0.555));
    }

    #[test]
    fn the_volume_is_written_as_a_whole_percent() {
        assert_eq!(stored_volume(0.354), "35");
        assert_eq!(stored_volume(0.356), "36");
        assert_eq!(stored_volume(0.0), "0");
        assert_eq!(stored_volume(1.0), "100");
        assert_eq!(stored_volume(1.7), "100");
        assert_eq!(stored_volume(-0.2), "0");
    }
}
