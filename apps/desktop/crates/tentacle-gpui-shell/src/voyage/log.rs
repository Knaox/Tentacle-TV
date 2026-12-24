//! LE BILAN d'un mouvement, au journal une fois arrivé : ses images, les perdues, ce que chacune a coûté.
use std::time::Instant;

use crate::skin_trace::thread_ms;

pub(crate) struct Log {
    name: &'static str,
    last: Option<(Instant, f64)>,
    /// L'écart depuis l'image d'avant et le processeur dépensé entre les deux (ms).
    seen: Vec<(f64, f64)>,
}

impl Log {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            last: None,
            seen: Vec::with_capacity(96),
        }
    }

    pub fn note(&mut self, now: Instant) {
        let cpu = thread_ms();
        if let Some((at, spent)) = self.last {
            self.seen.push(((now - at).as_secs_f64() * 1000.0, cpu - spent));
        }
        self.last = Some((now, cpu));
    }

    pub fn write(&self) {
        log::info!("[mouvement] {}", line(self.name, &self.seen));
    }
}

fn share(mut values: Vec<f64>, part: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    let index = (values.len().saturating_sub(1) as f64 * part).round() as usize;
    values.get(index).copied().unwrap_or_default()
}

/// Le bilan en une ligne. PUR, testé.
fn line(name: &str, frames: &[(f64, f64)]) -> String {
    let walls: Vec<f64> = frames.iter().map(|(wall, _)| *wall).collect();
    let cpu: Vec<f64> = frames.iter().map(|(_, cpu)| *cpu).collect();
    let period = share(walls.clone(), 0.5).max(1.0);
    let lost: f64 = walls.iter().map(|wall| ((wall / period).round() - 1.0).max(0.0)).sum();
    let worst = walls.iter().copied().fold(0.0, f64::max);
    format!(
        "{name} : {} images en {:.0} ms, {lost} perdues, pire écart {worst:.0} ms, processeur {:.1} ms (p95 {:.1}, pire {:.1})",
        frames.len(),
        walls.iter().sum::<f64>(),
        share(cpu.clone(), 0.5),
        share(cpu.clone(), 0.95),
        share(cpu, 1.0),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_gap_of_three_frames_is_two_lost() {
        let frames = [(8.3, 1.0), (8.4, 1.0), (25.0, 9.0), (8.3, 2.0), (8.3, 1.0)];
        assert_eq!(
            super::line("ouverture", &frames),
            "ouverture : 5 images en 58 ms, 2 perdues, pire écart 25 ms, processeur 1.0 ms (p95 9.0, pire 9.0)"
        );
    }
}
