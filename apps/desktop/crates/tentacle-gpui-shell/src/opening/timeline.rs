//! L'HORLOGE de l'ouverture. Une vague de gauche à droite : chaque bande se ferme, tient, puis s'ouvre,
//! un peu après sa voisine ; la mascotte et le nom paraissent avec les premières, et s'effacent quand
//! celles du milieu s'ouvrent. PUR.
use std::time::Duration;

/// Combien de bandes.
pub(super) const BANDS: usize = 40;
/// Toute l'ouverture.
pub(super) const LENGTH: Duration = Duration::from_millis(1290);
/// En mouvement réduit : un fondu.
pub(super) const FADE: Duration = Duration::from_millis(240);

/// L'encre et la mascotte seules, avant la première bande.
const LEAD: f32 = 60.0;
/// Le retard d'une bande sur sa voisine.
const STEP: f32 = 9.0;
/// Une bande : fermée à 38 %, ouverte à partir de 54 %.
const BAND: f32 = LENGTH.as_millis() as f32 - LEAD - STEP * (BANDS as f32 - 1.0);
const CLOSED: f32 = 0.38;
const OPENS: f32 = 0.54;

/// `cubic-bezier(.77, 0, .175, 1)`.
fn swing(t: f32) -> f32 {
    tentacle_gpui_kit::theme::cubic_bezier(0.77, 0.0, 0.175, 1.0)(t.clamp(0.0, 1.0))
}

/// Un instant de l'ouverture, en millisecondes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Moment(f32);

/// Où en est une bande.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Band {
    /// 0 : rentrée ; 1 : fermée.
    pub closed: f32,
    /// L'app paraît derrière elle : elle s'est fermée, elle s'ouvre.
    pub reveals: bool,
}

impl Moment {
    pub fn at(elapsed: Duration) -> Self {
        Self(elapsed.as_secs_f32() * 1000.0)
    }

    pub fn bands_started(self) -> bool {
        self.0 >= LEAD
    }

    pub fn band(self, index: usize) -> Band {
        let t = ((self.0 - LEAD - STEP * index as f32) / BAND).clamp(0.0, 1.0);
        if t < CLOSED {
            Band {
                closed: swing(t / CLOSED),
                reveals: false,
            }
        } else {
            Band {
                closed: 1.0 - swing((t - OPENS) / (1.0 - OPENS)),
                reveals: true,
            }
        }
    }

    /// L'opacité de la mascotte, du nom et de l'encre qui les entoure.
    pub fn emblem(self) -> f32 {
        let arrives = (self.0 / 160.0).clamp(0.0, 1.0);
        arrives * self.window()
    }

    /// L'encre autour d'eux : pleine, puis partie avec les bandes du milieu.
    pub fn window(self) -> f32 {
        let opens = LEAD + STEP * (BANDS as f32 / 2.0) + BAND * OPENS;
        1.0 - ((self.0 - opens) / 220.0).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: u64) -> Moment {
        Moment::at(Duration::from_millis(ms))
    }

    #[test]
    fn it_starts_on_ink_and_ends_on_the_app() {
        for index in 0..BANDS {
            assert_eq!(
                at(0).band(index),
                Band {
                    closed: 0.0,
                    reveals: false
                }
            );
            let last = Moment::at(LENGTH).band(index);
            assert!(last.reveals && last.closed < 0.001, "bande {index}");
        }
        assert_eq!(at(0).window(), 1.0);
        assert_eq!(Moment::at(LENGTH).emblem(), 0.0);
    }

    #[test]
    fn a_band_only_reveals_the_app_from_behind_itself() {
        // À l'instant où l'app paraît derrière une bande, la bande est fermée : rien ne saute.
        for index in [0, 17, BANDS - 1] {
            let mut before = at(0).band(index);
            for ms in 1..=1290 {
                let now = at(ms).band(index);
                if now.reveals && !before.reveals {
                    assert!(now.closed > 0.999 && before.closed > 0.98, "bande {index} à {ms} ms");
                }
                before = now;
            }
        }
    }

    #[test]
    fn it_stays_short() {
        assert!(LENGTH <= Duration::from_millis(1300));
        const { assert!(BAND > 600.0) };
    }
}
