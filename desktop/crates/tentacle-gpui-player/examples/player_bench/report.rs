//! Le rapport de l'épreuve : une ligne par fait (`fait  clé = valeur`), une ligne par verdict
//! (`OK` / `ÉCHEC`), et le bilan. Code de sortie 1 au moindre échec.
use std::time::Duration;

use gpui::AsyncApp;

#[derive(Default)]
pub struct Report {
    failed: usize,
    cases: usize,
}

impl Report {
    pub fn fact(&self, key: &str, value: impl std::fmt::Display) {
        println!("fait   {key} = {value}");
    }

    pub fn check(&mut self, name: &str, ok: bool, detail: impl std::fmt::Display) {
        self.cases += 1;
        if ok {
            println!("OK     {name} ({detail})");
        } else {
            self.failed += 1;
            println!("ÉCHEC  {name} : {detail}");
        }
    }

    pub fn finish(&self) -> ! {
        println!("BILAN  {} cas, {} échec(s)", self.cases, self.failed);
        std::process::exit(i32::from(self.failed > 0));
    }
}

pub async fn pause(cx: &AsyncApp, ms: u64) {
    cx.background_executor().timer(Duration::from_millis(ms)).await;
}

/// La mémoire résidente du processus, en Mio (`ps`).
pub fn rss_mib() -> f64 {
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok();
    out.and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse::<f64>().ok())
        .map(|kib| kib / 1024.0)
        .unwrap_or(0.0)
}

/// L'empreinte mémoire du processus (ce que montre le Moniteur d'activité), en Mio (`footprint`).
pub fn footprint_mib() -> Option<f64> {
    let out = std::process::Command::new("/usr/bin/footprint")
        .arg(std::process::id().to_string())
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let line = text.lines().find(|l| l.contains("Footprint:"))?;
    let mut words = line.split_whitespace().skip_while(|w| *w != "Footprint:").skip(1);
    let value: f64 = words.next()?.parse().ok()?;
    match words.next()? {
        "KB" => Some(value / 1024.0),
        "MB" => Some(value),
        "GB" => Some(value * 1024.0),
        _ => None,
    }
}

/// Capture de NOTRE fenêtre seulement (par son numéro), pour relire l'image composée : la vidéo
/// dessous, la page dessus. Rien si la variable `TENTACLE_BENCH_SHOT` n'est pas posée.
pub fn shot(window_state: &str, tag: &str) -> Option<String> {
    let dir = std::env::var("TENTACLE_BENCH_SHOT").ok()?;
    let number = window_state
        .split_whitespace()
        .find_map(|w| w.strip_prefix("numero="))?;
    let path = format!("{dir}/{tag}.png");
    let done = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-x", "-o", "-l", number, &path])
        .status()
        .ok()?;
    done.success().then_some(path)
}

/// Le temps processeur consommé par le processus depuis sa naissance, en secondes (`ps`).
pub fn cpu_seconds() -> f64 {
    let out = std::process::Command::new("ps")
        .args(["-o", "time=", "-p", &std::process::id().to_string()])
        .output()
        .ok();
    let text = out.and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
    // « M:SS.cc » (ou « H:MM:SS.cc »).
    text.trim()
        .split(':')
        .fold(0.0, |total, part| total * 60.0 + part.parse::<f64>().unwrap_or(0.0))
}
