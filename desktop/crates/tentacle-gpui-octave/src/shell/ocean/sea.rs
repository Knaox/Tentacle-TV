//! La MER du lecteur « En cours », PURE — ses bandes d'eau (leur vague : `components/wave.rs`) et le temps de
//! leurs mouvements (`motion/oceanMotion.css` : dérive, soulèvement, reflets). Rien ici ne dessine : des nombres.
//!
//! Le temps de la mer avance PAR PAS, quinze images par seconde (les `steps()` de la feuille de CEF : le
//! compositeur n'a que quinze images à faire), multiplié par l'allure que donne la musique (`player/energy.rs`).

use std::time::{Duration, Instant};

use crate::components::wave::Wave;
use crate::player::energy::Drive;

/// Quinze images par seconde.
pub const FRAME: Duration = Duration::from_micros(66_667);
/// Le dessin d'une bande : 1 800 unités sur 150 % de la largeur de la scène, 200 de haut.
pub const VIEW_WIDTH: f32 = 1800.0;
pub const VIEW_HEIGHT: f32 = 200.0;
/// La part de la scène que couvre le dessin en largeur (`width: 150%`).
pub const SPAN: f32 = 1.5;
/// Les bandes descendent sous le bord de la scène (`bottom: -1.5rem`).
pub const SINK: f32 = 24.0;
/// La course du soulèvement (`translate3d(0, -0.6rem, 0)`).
const BOB: f32 = 9.6;

/// Une bande d'eau au pied de la scène.
#[derive(Clone, Copy, Debug)]
pub struct Band {
    /// Longueur d'une crête à la suivante, hauteur de la crête, ligne de flottaison, décalage de phase.
    pub period: f32,
    pub amplitude: f32,
    pub baseline: f32,
    pub phase: f32,
    /// Sa hauteur, en part de celle de la scène.
    pub height: f32,
    /// Le temps de glisser d'un tiers de son dessin, et son sens.
    pub drift_s: f64,
    pub rightward: bool,
    /// Le temps d'un soulèvement, et son avance au départ.
    pub bob_s: f64,
    pub bob_lead_s: f64,
    /// Celle de devant porte une crête de lumière.
    pub crest: bool,
}

/// De la plus lointaine à la plus proche (`BACK`, `MID`, `FRONT` d'`OceanAmbience.tsx`).
pub const BANDS: [Band; 3] = [
    Band {
        period: 300.0,
        amplitude: 16.0,
        baseline: 40.0,
        phase: 0.0,
        height: 0.24,
        drift_s: 64.0,
        rightward: false,
        bob_s: 13.0,
        bob_lead_s: 4.0,
        crest: false,
    },
    Band {
        period: 200.0,
        amplitude: 10.0,
        baseline: 34.0,
        phase: 50.0,
        height: 0.19,
        drift_s: 46.0,
        rightward: true,
        bob_s: 9.0,
        bob_lead_s: 7.0,
        crest: false,
    },
    Band {
        period: 300.0,
        amplitude: 12.0,
        baseline: 30.0,
        phase: 110.0,
        height: 0.15,
        drift_s: 38.0,
        rightward: false,
        bob_s: 11.0,
        bob_lead_s: 0.0,
        crest: true,
    },
];

/// Un aller-retour linéaire (`alternate`) : 0 → 1 → 0 sur deux durées.
fn there_and_back(t: f64, duration_s: f64) -> f32 {
    let turn = (t / duration_s).rem_euclid(2.0);
    (if turn <= 1.0 { turn } else { 2.0 - turn }) as f32
}

impl Band {
    /// La dérive à l'instant `t` (secondes de mer), en unités du dessin : de 0 à −600 (un tiers), en boucle.
    pub fn drift(&self, t: f64) -> f32 {
        let third = VIEW_WIDTH / 3.0;
        let along = (t / self.drift_s).rem_euclid(1.0) as f32;
        if self.rightward {
            -(1.0 - along) * third
        } else {
            -along * third
        }
    }

    /// Le soulèvement à l'instant `t`, en points (0 : au repos ; négatif : la bande monte).
    pub fn bob(&self, t: f64) -> f32 {
        -BOB * there_and_back(t + self.bob_lead_s, self.bob_s)
    }

    /// La forme de sa vague (`components/wave.rs`).
    pub fn shape(&self) -> Wave {
        Wave {
            period: self.period,
            amplitude: self.amplitude,
            baseline: self.baseline,
            phase: self.phase,
        }
    }
}

/// Un reflet : une flaque de lumière en haut de la scène, qui joue lentement.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    /// Son bord gauche, en part de la largeur de la scène.
    pub left: f32,
    pub period_s: f64,
    pub lead_s: f64,
}

pub const LIGHTS: [Light; 3] = [
    Light {
        left: 0.08,
        period_s: 18.0,
        lead_s: 0.0,
    },
    Light {
        left: 0.40,
        period_s: 24.0,
        lead_s: 9.0,
    },
    Light {
        left: 0.66,
        period_s: 30.0,
        lead_s: 17.0,
    },
];

/// La boîte d'un reflet au repos : `top: -18%`, `width: 46%`, `height: 52%` de la scène.
pub const LIGHT_TOP: f32 = -0.18;
pub const LIGHT_WIDTH: f32 = 0.46;
pub const LIGHT_HEIGHT: f32 = 0.52;

/// Où en est un reflet (`ocOceanShimmer`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shimmer {
    /// Sa boîte, en parts de la scène : gauche, haut, largeur, hauteur.
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub opacity: f32,
}

impl Light {
    /// De `translate(-6%, 0) scale(0.94)` à 50 % d'opacité, à `translate(8%, 5%) scale(1.12)` à 100 %.
    pub fn shimmer(&self, t: f64) -> Shimmer {
        let along = there_and_back(t + self.lead_s, self.period_s);
        let scale = 0.94 + 0.18 * along;
        let (shift_x, shift_y) = (-0.06 + 0.14 * along, 0.05 * along);
        let (width, height) = (LIGHT_WIDTH * scale, LIGHT_HEIGHT * scale);
        Shimmer {
            // Le déplacement se compte en parts de SA boîte ; l'échelle se prend autour de son centre.
            left: self.left + shift_x * LIGHT_WIDTH - (width - LIGHT_WIDTH) / 2.0,
            top: LIGHT_TOP + shift_y * LIGHT_HEIGHT - (height - LIGHT_HEIGHT) / 2.0,
            width,
            height,
            opacity: 0.5 + 0.5 * along,
        }
    }
}

/// Le temps de la mer : il n'avance que si elle ROULE, par pas d'une image, à l'allure de la musique.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    /// Les secondes de mer écoulées.
    pub t: f64,
    /// L'amplitude montrée (elle rejoint celle de l'allure en trois pas : `transition: 200ms steps(3)`).
    pub amplitude: f32,
    last: Option<Instant>,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            t: 0.0,
            amplitude: 1.0,
            last: None,
        }
    }
}

impl Clock {
    /// Une image de plus à `now`. `running` : la musique joue et la mer se voit ; sinon elle se fige (et repart
    /// d'où elle en était). Rend vrai si la mer a bougé.
    pub fn advance(&mut self, now: Instant, running: bool, drive: Drive) -> bool {
        let Some(last) = self.last.filter(|_| running) else {
            self.last = running.then_some(now);
            return false;
        };
        let frames = (now.duration_since(last).as_secs_f64() / FRAME.as_secs_f64()).floor();
        if frames < 1.0 {
            return false;
        }
        // Une fenêtre restée cachée ne rattrape pas : quatre pas au plus d'un coup.
        let steps = frames.min(4.0);
        self.t += steps * FRAME.as_secs_f64() * f64::from(drive.rate);
        for _ in 0..steps as usize {
            self.amplitude += (drive.amplitude - self.amplitude) / 3.0;
        }
        if (drive.amplitude - self.amplitude).abs() < 0.005 {
            self.amplitude = drive.amplitude;
        }
        self.last = Some(last + FRAME.mul_f64(frames));
        true
    }
}

#[cfg(test)]
#[path = "sea_tests.rs"]
mod tests;
