//! Où est la vidéo ? La mémoire VIDÉO que ce processus occupe sur chaque carte, et le travail de
//! son décodeur — des constats de banc, relevés hors du fil de l'interface.
//!
//! - NVIDIA (pilote propriétaire) : `nvidia-smi pmon` — mémoire vidéo du processus (`fb`) et taux
//!   d'occupation du décodeur matériel (`dec`) ;
//! - AMD, Intel (pilotes du noyau) : les compteurs `drm-memory-*` de `/proc/self/fdinfo`, par carte
//!   (`drm-pdev`) et par client DRM.
use std::collections::BTreeMap;

/// Une ligne lisible : une entrée par carte où le processus tient quelque chose.
pub fn usage() -> String {
    let mut cards = Vec::new();
    if let Some(nvidia) = nvidia() {
        cards.push(nvidia);
    }
    cards.extend(drm_clients());
    if cards.is_empty() {
        "rien de relevé".to_owned()
    } else {
        cards.join(" · ")
    }
}

/// `nvidia-smi pmon -c 1 -s um` : `gpu pid type sm mem enc dec jpg ofa fb ccpm command`.
fn nvidia() -> Option<String> {
    let out = std::process::Command::new("nvidia-smi")
        .args(["pmon", "-c", "1", "-s", "um"])
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let pid = std::process::id().to_string();
    let row: Vec<&str> = text
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .find(|words| words.get(1) == Some(&pid.as_str()))?;
    let (decoder, memory) = (row.get(6).copied().unwrap_or("-"), row.get(9).copied().unwrap_or("-"));
    Some(format!(
        "NVIDIA n° {} : mémoire vidéo {memory} Mo, décodeur {decoder} % (carte entière : {} %)",
        row.first().copied().unwrap_or("?"),
        nvidia_decoder().unwrap_or_else(|| "?".to_owned())
    ))
}

/// Le taux d'occupation du décodeur matériel de la carte, tous processus confondus : `pmon` ne
/// l'attribue pas toujours au processus quand le décodage passe par Vulkan Video.
fn nvidia_decoder() -> Option<String> {
    let out = std::process::Command::new("nvidia-smi")
        .args(["--query-gpu=utilization.decoder", "--format=csv,noheader,nounits"])
        .output()
        .ok()?;
    Some(String::from_utf8(out.stdout).ok()?.lines().next()?.trim().to_owned())
}

/// Les clients DRM du processus (`Documentation/gpu/drm-usage-stats.rst`) : un par descripteur
/// ouvert sur une carte ; plusieurs descripteurs du même client ne comptent qu'une fois.
fn drm_clients() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir("/proc/self/fdinfo") else {
        return Vec::new();
    };
    // (pilote, carte) → client → compteurs en Kio.
    let mut cards: BTreeMap<(String, String), BTreeMap<String, BTreeMap<String, f64>>> = BTreeMap::new();
    for entry in entries.flatten() {
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let field = |name: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(name))
                .map(|rest| rest.trim_start_matches(':').trim().to_owned())
        };
        let (Some(driver), Some(client)) = (field("drm-driver"), field("drm-client-id")) else {
            continue;
        };
        let card = field("drm-pdev").unwrap_or_default();
        let counters = cards.entry((driver, card)).or_default().entry(client).or_default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let Some(region) = key.strip_prefix("drm-memory-") else {
                continue;
            };
            let mut words = value.split_whitespace();
            let amount: f64 = words.next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
            let kib = match words.next() {
                Some("MiB") => amount * 1024.0,
                Some("KiB") => amount,
                _ => amount / 1024.0,
            };
            counters.insert(region.to_owned(), kib);
        }
    }
    cards
        .into_iter()
        .filter_map(|((driver, card), clients)| {
            let mut total: BTreeMap<String, f64> = BTreeMap::new();
            for counters in clients.values() {
                for (region, kib) in counters {
                    *total.entry(region.clone()).or_default() += kib;
                }
            }
            if total.values().all(|kib| *kib < 1.0) {
                return None;
            }
            let regions: Vec<String> = total
                .iter()
                .map(|(region, kib)| format!("{region} {:.0} Mio", kib / 1024.0))
                .collect();
            Some(format!("{driver} {card} : {}", regions.join(", ")))
        })
        .collect()
}
