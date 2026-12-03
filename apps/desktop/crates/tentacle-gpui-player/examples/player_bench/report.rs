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

    /// Le décodeur pris est-il celui qu'on attend ? macOS : VideoToolbox ; ailleurs, celui du GPU
    /// (Linux : vulkan, vaapi…) — jamais « no », sauf là où la règle du lecteur le VEUT
    /// (`TENTACLE_BENCH_SOFTWARE=1` : un codec que la carte ne lit pas, ou le H.264 avec le pilote
    /// NVIDIA sous Linux — `hardware_decoding.rs`).
    pub fn decoder(&mut self, current: &str) {
        if std::env::var_os("TENTACLE_BENCH_SOFTWARE").is_some() {
            self.check("décodage logiciel attendu pour ce flux", current == "no", current);
        } else {
            let hardware = if cfg!(target_os = "macos") {
                current.contains("videotoolbox")
            } else {
                !current.is_empty() && current != "no"
            };
            self.check("décodage matériel (jamais le logiciel en silence)", hardware, current);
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

/// La mémoire du processus, en Mio. Linux : `/proc/self/status` (résidente, et sa part anonyme, de
/// fichiers, partagée) et `smaps_rollup` (proportionnelle, privée) ; ailleurs, la résidente seule.
#[derive(Clone, Copy, Debug, Default)]
pub struct Memory {
    pub rss: f64,
    pub pss: f64,
    pub private: f64,
    pub anon: f64,
    pub file: f64,
    pub shmem: f64,
    /// Ce que le noyau a sorti vers l'échange : à lire avec le reste quand l'hôte est sous pression.
    pub swap: f64,
}

impl Memory {
    pub fn now() -> Self {
        let field = |text: &str, name: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(name))
                .and_then(|rest| {
                    rest.trim_start_matches(':')
                        .split_whitespace()
                        .next()?
                        .parse::<f64>()
                        .ok()
                })
                .map_or(0.0, |kib| kib / 1024.0)
        };
        let (Ok(status), Ok(rollup)) = (
            std::fs::read_to_string("/proc/self/status"),
            std::fs::read_to_string("/proc/self/smaps_rollup"),
        ) else {
            return Self {
                rss: rss_mib(),
                ..Default::default()
            };
        };
        Self {
            rss: field(&status, "VmRSS"),
            pss: field(&rollup, "Pss"),
            private: field(&rollup, "Private_Clean") + field(&rollup, "Private_Dirty"),
            anon: field(&status, "RssAnon"),
            file: field(&status, "RssFile"),
            shmem: field(&status, "RssShmem"),
            swap: field(&status, "VmSwap"),
        }
    }
}

impl std::fmt::Display for Memory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "rss {:.0} Mio (pss {:.0}, privé {:.0} ; anonyme {:.0}, fichiers {:.0}, partagé {:.0}",
            self.rss, self.pss, self.private, self.anon, self.file, self.shmem
        )?;
        if self.swap >= 1.0 {
            write!(f, " ; échange {:.0}", self.swap)?;
        }
        write!(f, ")")
    }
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
