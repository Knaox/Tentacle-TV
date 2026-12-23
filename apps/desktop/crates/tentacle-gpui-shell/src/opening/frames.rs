//! LE BILAN DES IMAGES, au journal une fois arrivé (comme `introFrames` du mobile) : par phase, combien d'images,
//! combien de perdues, le pire écart, et le temps de processeur du fil de l'interface. Deux nombres par image.
use std::time::Instant;

use super::score::{BODY_AT, CUE_AT, LIT_AT};
use crate::skin_trace::thread_ms;

/// Les phases, dans l'ordre : l'encre (l'app se monte dessous, rien ne bouge encore), le poulpe s'assemble et attend, il
/// appuie, l'écran s'allume et la caméra plonge.
const PHASES: [&str; 4] = ["encre", "assemblage", "appui", "plongée"];

pub(super) struct Frames {
    last: Option<(Instant, f64)>,
    /// L'instant de la chorégraphie, l'écart depuis l'image d'avant, le processeur dépensé entre les deux (ms).
    seen: Vec<(f32, f64, f64)>,
}

fn phase(scene: f32) -> usize {
    [BODY_AT, CUE_AT, LIT_AT]
        .iter()
        .filter(|start| scene >= **start)
        .count()
}

/// Une phase en une ligne : ses images (instant, écart, processeur). `period` : le pas d'une image de cet écran.
/// PUR, testé.
fn line(name: &str, frames: &[(f32, f64, f64)], period: f64) -> String {
    let mut cpu: Vec<f64> = frames.iter().map(|(_, _, cpu)| *cpu).collect();
    cpu.sort_by(f64::total_cmp);
    let at = |share: f64| {
        cpu.get(((cpu.len() as f64 - 1.0) * share).round() as usize)
            .copied()
            .unwrap_or_default()
    };
    let lost: f64 = frames
        .iter()
        .map(|(_, wall, _)| ((wall / period).round() - 1.0).max(0.0))
        .sum();
    let (when, worst) = frames.iter().fold(
        (0.0, 0.0_f64),
        |worst, (when, wall, _)| {
            if *wall > worst.1 { (*when, *wall) } else { worst }
        },
    );
    format!(
        "{name} : {} images, {lost} perdues, pire écart {worst:.0} ms (à {when:.0}), processeur {:.1} ms (p95 {:.1})",
        frames.len(),
        at(0.5),
        at(0.95),
    )
}

impl Frames {
    pub(super) fn new() -> Self {
        Self {
            last: None,
            seen: Vec::with_capacity(400),
        }
    }

    pub(super) fn note(&mut self, now: Instant, scene: f32) {
        let cpu = thread_ms();
        if let Some((at, spent)) = self.last {
            self.seen.push((scene, (now - at).as_secs_f64() * 1000.0, cpu - spent));
        }
        self.last = Some((now, cpu));
    }

    pub(super) fn log(&self) {
        let mut walls: Vec<f64> = self.seen.iter().map(|(_, wall, _)| *wall).collect();
        walls.sort_by(f64::total_cmp);
        let Some(period) = walls.get(walls.len() / 2) else {
            return;
        };
        for (index, name) in PHASES.iter().enumerate() {
            let frames: Vec<_> = self
                .seen
                .iter()
                .filter(|(scene, ..)| phase(*scene) == index)
                .copied()
                .collect();
            if !frames.is_empty() {
                log::info!("[ouverture] {}", line(name, &frames, *period));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_of_three_frames_is_two_lost() {
        let frames = [
            (1520.0, 16.7, 2.0),
            (1537.0, 16.6, 3.0),
            (1587.0, 50.0, 9.0),
            (1604.0, 17.0, 2.0),
        ];
        assert_eq!(
            line("plongée", &frames, 16.7),
            "plongée : 4 images, 2 perdues, pire écart 50 ms (à 1587), processeur 3.0 ms (p95 9.0)"
        );
    }

    #[test]
    fn the_phases_follow_the_choreography() {
        assert_eq!([0.0, 500.0, 1000.0, 1600.0].map(phase), [0, 1, 2, 3]);
    }
}
