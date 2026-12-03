//! La MÉMOIRE du processus, en direct dans le diagnostic : ce que le système compte pour l'app
//! (résident, proportionnel, privé…) et la mémoire VIDÉO quand elle se lit. Relevée hors du fil de
//! l'interface, une fois par seconde, panneau ouvert sur le diagnostic seulement.
//!
//! Linux : `/proc` (`linux.rs`). macOS et Windows : l'équivalent du système (`native.rs`), écrit
//! mais JAMAIS éprouvé sur une vraie machine. Ce qu'un système ne dit pas n'a pas de ligne.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(target_os = "linux"))]
mod native;

use tentacle_gpui_kit::debug::DebugSection;

/// La mémoire du processus, en octets ; `None` : ce système ne le dit pas.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProcessMemory {
    /// Les pages en mémoire vive (RSS ; Windows : l'ensemble de travail).
    pub resident: Option<u64>,
    /// Résident, les pages partagées comptées au prorata (PSS) : ce que l'app COÛTE vraiment.
    pub proportional: Option<u64>,
    /// Les pages à elle seule (macOS : l'empreinte, celle du Moniteur d'activité).
    pub private: Option<u64>,
    pub shared: Option<u64>,
    /// La part anonyme (tas, piles) et la part de fichiers (bibliothèques, polices) du PSS.
    pub anonymous: Option<u64>,
    pub file_backed: Option<u64>,
    pub swap: Option<u64>,
    /// Le plus haut résident depuis le lancement.
    pub peak: Option<u64>,
    pub threads: Option<u64>,
}

/// La mémoire vidéo du processus et les cartes qu'il tient ouvertes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuMemory {
    pub vram: Option<u64>,
    /// D'où vient le chiffre (« nvidia-smi », « fdinfo (amdgpu) »).
    pub source: String,
    pub devices: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemorySample {
    pub process: ProcessMemory,
    pub gpu: GpuMemory,
}

/// Un relevé, maintenant (lecture de fichiers du noyau, un `nvidia-smi` : hors du fil de l'interface).
pub fn sample() -> MemorySample {
    #[cfg(target_os = "linux")]
    let sample = linux::sample();
    #[cfg(not(target_os = "linux"))]
    let sample = MemorySample {
        process: native::process(),
        gpu: GpuMemory::default(),
    };
    sample
}

fn mib(bytes: u64) -> String {
    format!("{:.0} Mio", bytes as f64 / (1024.0 * 1024.0))
}

/// PUR : la section « Mémoire » — une ligne par chiffre que le système a dit, aucune autrement.
pub fn section(sample: Option<&MemorySample>) -> DebugSection {
    let section = DebugSection::new("Mémoire");
    let Some(sample) = sample else {
        return section.line("relevé", "en cours…", None);
    };
    let process = &sample.process;
    let lines = [
        ("résident (RSS)", process.resident),
        ("proportionnel (PSS)", process.proportional),
        ("privé", process.private),
        ("partagé", process.shared),
        ("anonyme (tas, piles)", process.anonymous),
        ("fichiers (bibliothèques)", process.file_backed),
        ("swap", process.swap),
        ("pic résident", process.peak),
    ];
    let mut section = lines
        .into_iter()
        .filter_map(|(key, bytes)| Some((key, bytes?)))
        .fold(section, |section, (key, bytes)| section.line(key, mib(bytes), None));
    if let Some(threads) = process.threads {
        section = section.line("fils", threads.to_string(), None);
    }
    if let Some(vram) = sample.gpu.vram {
        section = section.line(
            "mémoire vidéo (VRAM)",
            format!("{} — {}", mib(vram), sample.gpu.source),
            None,
        );
    }
    if !sample.gpu.devices.is_empty() {
        section = section.line("cartes ouvertes", sample.gpu.devices.join(", "), None);
    }
    if section.lines.is_empty() {
        section = section.line("relevé", "ce système ne dit rien de la mémoire du processus", None);
    }
    section
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_per_figure_the_system_gave_and_none_otherwise() {
        let sample = MemorySample {
            process: ProcessMemory {
                resident: Some(512 * 1024 * 1024),
                proportional: Some(400 * 1024 * 1024),
                threads: Some(48),
                ..ProcessMemory::default()
            },
            gpu: GpuMemory {
                vram: Some(412 * 1024 * 1024),
                source: "nvidia-smi".to_owned(),
                devices: vec!["nvidia0".to_owned(), "renderD128 (amdgpu)".to_owned()],
            },
        };
        let section = section(Some(&sample));
        let lines: Vec<(&str, &str)> = section
            .lines
            .iter()
            .map(|line| (line.0.as_str(), line.1.as_str()))
            .collect();
        assert_eq!(
            lines,
            [
                ("résident (RSS)", "512 Mio"),
                ("proportionnel (PSS)", "400 Mio"),
                ("fils", "48"),
                ("mémoire vidéo (VRAM)", "412 Mio — nvidia-smi"),
                ("cartes ouvertes", "nvidia0, renderD128 (amdgpu)"),
            ]
        );
    }

    #[test]
    fn before_the_first_sample_and_on_a_silent_system_the_section_says_so() {
        assert_eq!(section(None).lines[0].1, "en cours…");
        let silent = section(Some(&MemorySample::default()));
        assert_eq!(silent.lines.len(), 1);
        assert!(silent.lines[0].1.contains("ne dit rien"));
    }
}
