//! Ce que la carte graphique et l'écran ont relevé sous Linux (`gpui_wgpu::gpu_probe`) : le même compte que sous macOS
//! (`gpuMs`, `shownMs`, `missed`, `waitedMs`), et l'écriture de l'image par le fil de l'interface (`encodedMs`).
use gpui_wgpu::gpu_probe::{self, Event};
use serde_json::{Value, json};
use std::collections::HashMap;

use super::{missed, spread};

/// `period` : la cadence visée, en ms. Sous Wayland les heures viennent du compositeur (`wp_presentation`).
pub(super) fn screen(period: f64, raw: bool) -> Value {
    let (mut gpu, mut waited, mut encoded, mut discarded) = (vec![], vec![], vec![], 0);
    let mut arrivals = HashMap::<u32, Vec<f64>>::new();
    let mut refresh = 0.0;
    for event in gpu_probe::seen() {
        match event {
            Event::Rendered { ms, .. } => gpu.push(ms),
            Event::Waited { ms, .. } => waited.push(ms),
            Event::Encoded { ms, .. } => encoded.push(ms),
            Event::Discarded { .. } => discarded += 1,
            Event::Shown {
                surface,
                at,
                refresh: now,
            } => {
                refresh = now;
                arrivals.entry(surface).or_default().push(at);
            }
        }
    }
    // La page : la surface la plus souvent montrée.
    let page = arrivals.into_values().max_by_key(Vec::len).unwrap_or_default();
    let gaps: Vec<f64> = page.windows(2).map(|pair| (pair[1] - pair[0]) * 1000.0).collect();
    let mut out = json!({ "gpuMs": spread(&gpu), "gpuTotalMs": gpu.iter().sum::<f64>().round(), "shownMs": spread(&gaps),
        "shown": page.len(), "neverShown": discarded, "missed": missed(&gaps, period), "refreshMs": refresh,
        "waitedMs": spread(&waited), "encodedMs": spread(&encoded) });
    if raw {
        out["raw"] = json!({ "gpu": gpu, "gaps": gaps, "waited": waited, "encoded": encoded });
    }
    out
}
