//! L'écran de la fenêtre est-il EN HDR ? Sous Linux (KDE), `kscreen-doctor -j` le dit par sortie ;
//! la fenêtre se rattache à la sienne par la place de son écran (`Window::display`). Le lecteur lit
//! la réponse par le kit (`debug::screen_hdr`) : sous Wayland, mpv transmet du PQ au compositeur
//! même vers un écran en SDR — sans ce troisième témoin, le verdict dirait « HDR » à tort.
//!
//! Relu hors du fil de l'interface (≈ 70 ms), au plus toutes les cinq secondes, seulement quand le
//! panneau est ouvert ou qu'un badge est posé. Sans l'outil (un autre bureau) : INCONNU.
use std::time::{Duration, Instant};

use serde_json::Value;
use tentacle_gpui_kit::debug::ScreenHdr;

const TOOL: &str = "kscreen-doctor";
/// L'âge au-delà duquel l'état se relit.
pub const MAX_AGE: Duration = Duration::from_secs(5);

/// Une sortie du bureau, telle que `kscreen-doctor -j` la décrit.
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenOutput {
    pub name: String,
    pub hdr: bool,
    /// Sa place dans l'espace du bureau, et son échelle.
    pub pos: (f64, f64),
    pub scale: f64,
}

/// PUR : les sorties ALLUMÉES de `kscreen-doctor -j` (une sortie sans champ `hdr` n'en est pas capable).
pub fn parse_outputs(json: &str) -> Vec<ScreenOutput> {
    let Ok(root) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    root["outputs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|output| output["enabled"].as_bool() == Some(true))
        .map(|output| ScreenOutput {
            name: output["name"].as_str().unwrap_or("?").to_owned(),
            hdr: output["hdr"].as_bool() == Some(true),
            pos: (
                output["pos"]["x"].as_f64().unwrap_or(0.0),
                output["pos"]["y"].as_f64().unwrap_or(0.0),
            ),
            scale: output["scale"].as_f64().unwrap_or(1.0),
        })
        .collect()
}

/// PUR : la sortie de la fenêtre. GPUI donne l'origine de son écran DIVISÉE par l'échelle entière
/// du protocole (`wl_output.scale` : l'échelle du bureau arrondie au-dessus) — on refait ce calcul
/// pour chaque sortie. Une seule sortie : c'est elle.
pub fn window_output(outputs: &[ScreenOutput], display_origin: Option<(f32, f32)>) -> Option<&ScreenOutput> {
    if let [only] = outputs {
        return Some(only);
    }
    let (x, y) = display_origin?;
    outputs.iter().find(|output| {
        let integer_scale = output.scale.ceil().max(1.0);
        (output.pos.0 / integer_scale - f64::from(x)).abs() < 1.0
            && (output.pos.1 / integer_scale - f64::from(y)).abs() < 1.0
    })
}

/// PUR : l'état HDR de l'écran de la fenêtre. Fenêtre non rattachée : la réponse commune à toutes
/// les sorties si elles sont d'accord, sinon INCONNU (jamais un pari).
pub fn screen_hdr(outputs: &[ScreenOutput], display_origin: Option<(f32, f32)>) -> (ScreenHdr, String) {
    let of = |hdr: bool| if hdr { ScreenHdr::On } else { ScreenHdr::Off };
    if let Some(output) = window_output(outputs, display_origin) {
        let state = if output.hdr { "en HDR" } else { "en SDR" };
        return (of(output.hdr), format!("{} — {state}", output.name));
    }
    match outputs.first() {
        None => (ScreenHdr::Unknown, "aucune sortie lue".to_owned()),
        Some(first) if outputs.iter().all(|output| output.hdr == first.hdr) => (
            of(first.hdr),
            format!("tous les écrans {}", if first.hdr { "en HDR" } else { "en SDR" }),
        ),
        Some(_) => (
            ScreenHdr::Unknown,
            "écrans mixtes, celui de la fenêtre non reconnu".to_owned(),
        ),
    }
}

/// Ce que le panneau garde de la dernière lecture.
#[derive(Clone, Debug, Default)]
pub struct ScreenProbe {
    pub outputs: Vec<ScreenOutput>,
    pub read_at: Option<Instant>,
    /// Une lecture est partie (une seule à la fois).
    pub pending: bool,
}

impl ScreenProbe {
    /// PUR : faut-il relire ? (Jamais lu, ou trop vieux ; jamais deux lectures à la fois.)
    pub fn is_stale(&self, now: Instant) -> bool {
        !self.pending && self.read_at.is_none_or(|at| now.duration_since(at) >= MAX_AGE)
    }
}

/// L'outil est-il là ? (KDE : toujours ; ailleurs : l'écran reste INCONNU.) Cherché UNE fois.
pub fn available() -> bool {
    static FOUND: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| {
        let path = std::env::var_os("PATH").unwrap_or_default();
        cfg!(target_os = "linux") && std::env::split_paths(&path).any(|dir| dir.join(TOOL).is_file())
    })
}

/// Lit les sorties (bloquant, ≈ 70 ms : hors du fil de l'interface).
pub fn read_outputs() -> Vec<ScreenOutput> {
    std::process::Command::new(TOOL)
        .arg("-j")
        .output()
        .map(|output| parse_outputs(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le poste de Damien (3 déc. 2026) : DP-4 en HDR (échelle 2), DP-3 pivoté (1,25), DP-2.
    const DESK: &str = r#"{"outputs":[
        {"name":"DP-4","enabled":true,"connected":true,"hdr":true,"wcg":true,"pos":{"x":1152,"y":544},"scale":2,"size":{"width":3840,"height":2160}},
        {"name":"DP-3","enabled":true,"connected":true,"hdr":false,"pos":{"x":0,"y":0},"scale":1.25,"size":{"width":1440,"height":2560}},
        {"name":"DP-2","enabled":true,"connected":true,"hdr":false,"pos":{"x":3072,"y":544},"scale":1,"size":{"width":1920,"height":1080}},
        {"name":"HDMI-A-1","enabled":false,"connected":false,"pos":{"x":0,"y":0},"scale":1}
    ]}"#;
    /// Le KWin virtuel d'un banc : une sortie, sans champ `hdr`.
    const VIRTUAL: &str = r#"{"outputs":[{"name":"Virtual-0","enabled":true,"connected":true,"pos":{"x":0,"y":0},"size":{"width":1920,"height":1080}}]}"#;

    #[test]
    fn the_window_is_matched_to_its_output_by_the_origin_gpui_gives() {
        let outputs = parse_outputs(DESK);
        assert_eq!(outputs.len(), 3, "la sortie éteinte ne compte pas");
        // DP-4 : (1152, 544) à l'échelle 2 → GPUI dit (576, 272).
        assert_eq!(
            screen_hdr(&outputs, Some((576.0, 272.0))),
            (ScreenHdr::On, "DP-4 — en HDR".to_owned())
        );
        assert_eq!(
            screen_hdr(&outputs, Some((3072.0, 544.0))),
            (ScreenHdr::Off, "DP-2 — en SDR".to_owned())
        );
        // DP-3 à 1,25 : le protocole dit 2, l'origine (0, 0) reste (0, 0).
        assert_eq!(screen_hdr(&outputs, Some((0.0, 0.0))).0, ScreenHdr::Off);
    }

    #[test]
    fn mixed_screens_and_an_unmatched_window_are_unknown_never_a_guess() {
        let outputs = parse_outputs(DESK);
        assert_eq!(screen_hdr(&outputs, None).0, ScreenHdr::Unknown);
        assert_eq!(screen_hdr(&outputs, Some((9999.0, 0.0))).0, ScreenHdr::Unknown);
        // Tous d'accord : la réponse commune suffit.
        let sdr: Vec<ScreenOutput> = outputs.iter().filter(|output| !output.hdr).cloned().collect();
        assert_eq!(screen_hdr(&sdr, None).0, ScreenHdr::Off);
        assert_eq!(screen_hdr(&[], None).0, ScreenHdr::Unknown);
    }

    #[test]
    fn a_single_output_without_the_field_is_a_sdr_screen() {
        let outputs = parse_outputs(VIRTUAL);
        assert_eq!(
            screen_hdr(&outputs, None),
            (ScreenHdr::Off, "Virtual-0 — en SDR".to_owned())
        );
        assert!(parse_outputs("pas du JSON").is_empty());
    }

    #[test]
    fn the_state_is_reread_when_old_and_never_twice_at_once() {
        let now = Instant::now();
        let mut probe = ScreenProbe::default();
        assert!(probe.is_stale(now));
        probe.pending = true;
        assert!(!probe.is_stale(now));
        probe = ScreenProbe {
            read_at: Some(now),
            ..ScreenProbe::default()
        };
        assert!(!probe.is_stale(now + Duration::from_secs(1)));
        assert!(probe.is_stale(now + MAX_AGE));
    }
}
