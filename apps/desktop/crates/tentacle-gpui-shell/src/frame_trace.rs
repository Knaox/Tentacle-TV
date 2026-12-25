//! Ce que COÛTE chaque image de la fenêtre (canal de banc, `frames`) : l'intervalle depuis la précédente, le
//! temps de PROCESSEUR du fil de l'interface, les instructions du processus ; sous macOS, le temps de la carte
//! graphique et l'heure où l'image est arrivée à l'écran (`gpui_apple`, retouche n° 5 ; Linux : `gpui-pre-wgpu`,
//! retouche n° 1). Inerte hors d'une mesure.
use std::cell::RefCell;
use std::time::Instant;

use serde_json::{Value, json};

#[cfg(target_os = "macos")]
use gpui_apple::metal_renderer::gpu_probe;
#[cfg(target_os = "linux")]
use gpui_wgpu::gpu_probe;

use crate::skin_trace::thread_ms;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux::screen;

#[derive(Default)]
struct Trace {
    on: bool,
    last: Option<(Instant, f64, u64)>,
    wall: Vec<f64>,
    cpu: Vec<f64>,
    /// En millions, tout le processus.
    work: Vec<f64>,
}

thread_local! {
    static TRACE: RefCell<Trace> = RefCell::new(Trace::default());
}

/// Les instructions exécutées par le processus depuis son lancement (0 : le système ne le dit pas).
#[cfg(target_os = "macos")]
fn instructions() -> u64 {
    let mut usage = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
    // SÛRETÉ : la structure est à nous, à la taille que demande `RUSAGE_INFO_V4`.
    unsafe {
        libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, usage.as_mut_ptr().cast());
        usage.assume_init().ri_instructions
    }
}

#[cfg(not(target_os = "macos"))]
fn instructions() -> u64 {
    0
}

/// Une mesure commence, sans rien garder de la précédente.
pub(crate) fn start() {
    TRACE.set(Trace {
        on: true,
        ..Trace::default()
    });
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    gpu_probe::set(true);
    gpui::set_wake_trace(true);
}

pub(crate) fn stop() {
    TRACE.with_borrow_mut(|trace| trace.on = false);
    gpui::set_wake_trace(false);
    #[cfg(target_os = "linux")]
    gpu_probe::set(false);
}

/// Une image de la racine commence.
pub(crate) fn frame() {
    TRACE.with_borrow_mut(|trace| {
        if !trace.on {
            return;
        }
        let now = (Instant::now(), thread_ms(), instructions());
        if let Some((at, cpu, done)) = trace.last {
            trace.wall.push((now.0 - at).as_secs_f64() * 1000.0);
            trace.cpu.push(now.1 - cpu);
            trace.work.push(now.2.saturating_sub(done) as f64 / 1e6);
        }
        trace.last = Some(now);
    });
}

/// Médiane, 95 centième, pire, au centième.
pub(crate) fn spread(values: &[f64]) -> Value {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = |share: f64| {
        let index = ((sorted.len() as f64 - 1.0) * share).round() as usize;
        sorted.get(index).map(|ms| (ms * 100.0).round() / 100.0)
    };
    json!({ "median": at(0.5), "p95": at(0.95), "max": at(1.0) })
}

/// Les images manquées dans une suite d'arrivées à l'écran, à cette période (ms). Un trou de plus d'un quart
/// de seconde n'est pas une image manquée : rien n'était à montrer. PUR, testé.
fn missed(intervals: &[f64], period: f64) -> usize {
    intervals
        .iter()
        .filter(|ms| **ms < 250.0)
        .map(|ms| ((ms / period).round() as usize).saturating_sub(1))
        .sum()
}

#[cfg(target_os = "macos")]
fn screen(period: f64, raw: bool) -> Value {
    use gpu_probe::Event;
    use std::collections::{BTreeMap, HashMap};
    let seen = gpu_probe::seen();
    let (mut rendered, mut shown, mut waited) =
        (BTreeMap::<u64, f64>::new(), HashMap::<usize, Vec<f64>>::new(), vec![]);
    let mut never = 0;
    for event in &seen {
        match *event {
            Event::Rendered { frame, start, end } => *rendered.entry(frame).or_default() += (end - start) * 1000.0,
            Event::Shown { at: 0.0, .. } => never += 1,
            Event::Shown { layer, at, .. } => shown.entry(layer).or_default().push(at),
            Event::Waited { ms, .. } => waited.push(ms),
        }
    }
    // La page : la couche la plus souvent présentée.
    let mut page = shown.into_values().max_by_key(Vec::len).unwrap_or_default();
    page.sort_by(f64::total_cmp);
    let gaps: Vec<f64> = page.windows(2).map(|pair| (pair[1] - pair[0]) * 1000.0).collect();
    let gpu: Vec<f64> = rendered.into_values().collect();
    let mut out = json!({ "gpuMs": spread(&gpu), "gpuTotalMs": gpu.iter().sum::<f64>().round(), "shownMs": spread(&gaps),
        "shown": page.len(), "neverShown": never, "missed": missed(&gaps, period), "waitedMs": spread(&waited) });
    if raw {
        out["raw"] = json!({ "gpu": gpu, "gaps": gaps });
    }
    out
}

/// Ce que la mesure a relevé. `hz` : la cadence de l'écran, pour compter les images manquées.
pub(crate) fn report(hz: f64, raw: bool) -> Value {
    TRACE.with_borrow(|trace| {
        let mut out = json!({ "ok": true, "frames": trace.wall.len(), "wallMs": spread(&trace.wall),
            "cpuMs": spread(&trace.cpu), "cpuTotalMs": trace.cpu.iter().sum::<f64>().round(), "minstr": spread(&trace.work) });
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            out["screen"] = screen(1000.0 / hz, raw);
        }
        // Windows : la carte ne se lit pas, les images se comptent à leur départ.
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        {
            out["screen"] = json!({ "missed": missed(&trace.wall, 1000.0 / hz) });
        }
        let wakes: Vec<String> = gpui::wake_trace()
            .into_iter()
            .take(12)
            .map(|(cause, count)| format!("{count} × {cause}"))
            .collect();
        out["wakes"] = json!(wakes);
        if raw {
            out["raw"] = json!({ "cpu": trace.cpu, "wall": trace.wall });
        }
        out
    })
}

/// Demande le recensement de la prochaine page dessinée, ou le rend.
pub(crate) fn census(ask: bool) -> Value {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        if ask {
            gpu_probe::want_census();
            return json!({ "ok": true });
        }
        let round = |v: f64| (v * 100.0).round() / 100.0;
        if let Some(c) = gpu_probe::census() {
            return json!({ "ok": true, "quads": c.quads, "shadows": c.shadows, "glyphs": c.glyphs, "pictures": c.pictures,
                "paths": c.paths, "batches": c.batches, "invisible": c.invisible,
                "painted": { "quads": round(c.quads_painted), "shadows": round(c.shadows_painted),
                    "glyphs": round(c.glyphs_painted), "pictures": round(c.pictures_painted), "invisible": round(c.invisible_painted) } });
        }
    }
    let _ = ask;
    json!({ "ok": false, "error": "not_found" })
}

#[cfg(test)]
mod tests {
    use super::missed;

    #[test]
    fn a_missed_frame_is_a_hole_in_a_run_not_a_rest() {
        let period = 1000.0 / 120.0;
        assert_eq!(missed(&[8.3, 8.4, 8.2], period), 0);
        assert_eq!(missed(&[8.3, 16.7, 25.0], period), 3);
        assert_eq!(missed(&[8.3, 900.0, 8.3], period), 0);
    }
}
