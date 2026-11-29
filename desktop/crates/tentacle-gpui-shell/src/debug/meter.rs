//! Le COMPTEUR D'IMAGES de la référence (`dev/FrameMeter.tsx`) : i/s (d'après la médiane), p50 et
//! p95 de la durée d'une image, la part au-delà du budget d'un écran 120 Hz (8,3 ms) et la pire
//! image depuis le dernier affichage — rafraîchi deux fois par seconde, en bas à gauche.
//!
//! ⚠️ Effet observateur (comme la référence) : allumé, il demande une image à CHAQUE image — il
//! fausse toute mesure au repos. Coupé d'office ; une bascule du menu de débogage l'allume.
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use gpui::{Div, FontWeight, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme::{hex, hex_alpha};

/// La fenêtre glissante (environ deux secondes à 120 Hz).
const WINDOW: usize = 240;
const REFRESH: Duration = Duration::from_millis(500);
const BUDGET_120_MS: f32 = 1000.0 / 120.0;

#[derive(Default)]
struct Meter {
    deltas: VecDeque<f32>,
    last: Option<Instant>,
    painted: Option<Instant>,
    worst: f32,
    text: String,
}

thread_local! {
    static SHOWN: Cell<bool> = const { Cell::new(false) };
    static METER: RefCell<Meter> = RefCell::new(Meter::default());
}

pub fn shown() -> bool {
    SHOWN.get()
}

pub fn set_shown(on: bool) {
    SHOWN.set(on);
    METER.set(Meter::default());
}

fn percentile(sorted: &[f32], p: f32) -> f32 {
    sorted
        .get(((p / 100.0) * sorted.len() as f32) as usize)
        .or(sorted.last())
        .copied()
        .unwrap_or(0.0)
}

/// Une image de plus : l'intervalle depuis la précédente, et le texte toutes les 500 ms.
fn tick(now: Instant) -> String {
    METER.with_borrow_mut(|meter| {
        if let Some(last) = meter.last {
            let dt = (now - last).as_secs_f32() * 1000.0;
            if dt > 0.0 && dt < 1000.0 {
                meter.deltas.push_back(dt);
                if meter.deltas.len() > WINDOW {
                    meter.deltas.pop_front();
                }
                meter.worst = meter.worst.max(dt);
            }
        }
        meter.last = Some(now);
        if meter.painted.is_none_or(|at| now - at >= REFRESH) && meter.deltas.len() > 10 {
            meter.painted = Some(now);
            let mut sorted: Vec<f32> = meter.deltas.iter().copied().collect();
            sorted.sort_by(f32::total_cmp);
            let (p50, p95) = (percentile(&sorted, 50.0), percentile(&sorted, 95.0));
            let over = meter.deltas.iter().filter(|dt| **dt > BUDGET_120_MS).count();
            let pct = (over as f32 / meter.deltas.len() as f32 * 100.0).round();
            meter.text = format!(
                "{:.0} i/s · p50 {p50:.1} ms · p95 {p95:.1} ms · >8,3 ms {pct:.0}% · pire {:.0} ms",
                1000.0 / p50,
                meter.worst
            );
            meter.worst = 0.0;
        }
        if meter.text.is_empty() {
            "measure…".to_owned()
        } else {
            meter.text.clone()
        }
    })
}

/// Le compteur (s'il est allumé) : il mesure cette image et demande la suivante.
pub fn element(window: &mut Window) -> Option<Div> {
    if !shown() {
        return None;
    }
    window.request_animation_frame();
    Some(
        div()
            .absolute()
            .left(px(8.0))
            .bottom(px(8.0))
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(6.0))
            .bg(hex_alpha(0x000000, 0.78))
            .text_color(hex(0x7CFFB2))
            .font_family(super::views::MONO)
            .text_size(px(11.0))
            .line_height(px(15.4))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .child(tick(Instant::now())),
    )
}

#[cfg(test)]
mod tests {
    use super::percentile;

    #[test]
    fn les_centiles_d_une_serie_triee() {
        let sorted: Vec<f32> = (1..=100).map(|value| value as f32).collect();
        assert_eq!(percentile(&sorted, 50.0), 51.0);
        assert_eq!(percentile(&sorted, 95.0), 96.0);
        assert_eq!(percentile(&[], 50.0), 0.0);
    }
}
