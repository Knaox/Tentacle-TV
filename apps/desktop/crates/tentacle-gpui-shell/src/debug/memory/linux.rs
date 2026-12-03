//! La mémoire du processus sous LINUX : `/proc/self/smaps_rollup` (résident, proportionnel, privé,
//! partagé, swap), `/proc/self/status` (pic, fils), et la VRAM — par `fdinfo` du noyau (pilotes DRM :
//! amdgpu, i915, xe) ou, chez NVIDIA (dont le pilote ne remplit pas `fdinfo`), par `nvidia-smi`.
//! Les lecteurs de texte sont PURS (testés sur des relevés réels) ; `sample` les nourrit.
use std::collections::BTreeMap;

use super::{GpuMemory, MemorySample, ProcessMemory};

/// `Rss:    2112 kB` → octets (les relevés du noyau sont en kibioctets).
fn kib_field(text: &str, name: &str) -> Option<u64> {
    text.lines().find_map(|line| {
        let rest = line.strip_prefix(name)?.strip_prefix(':')?;
        rest.split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()
            .map(|kib| kib * 1024)
    })
}

/// `/proc/self/smaps_rollup` : la somme de toutes les zones du processus.
pub fn parse_smaps_rollup(text: &str) -> ProcessMemory {
    let sum = |a: Option<u64>, b: Option<u64>| Some(a? + b?);
    ProcessMemory {
        resident: kib_field(text, "Rss"),
        proportional: kib_field(text, "Pss"),
        private: sum(kib_field(text, "Private_Clean"), kib_field(text, "Private_Dirty")),
        shared: sum(kib_field(text, "Shared_Clean"), kib_field(text, "Shared_Dirty")),
        anonymous: kib_field(text, "Pss_Anon"),
        file_backed: kib_field(text, "Pss_File"),
        swap: kib_field(text, "Swap"),
        ..ProcessMemory::default()
    }
}

/// `/proc/self/status` : le pic résident (`VmHWM`) et le nombre de fils.
pub fn parse_status(text: &str) -> (Option<u64>, Option<u64>) {
    let threads = text
        .lines()
        .find_map(|line| line.strip_prefix("Threads:")?.trim().parse::<u64>().ok());
    (kib_field(text, "VmHWM"), threads)
}

/// Un descripteur DRM (`/proc/self/fdinfo/N`) : son client, son pilote et la mémoire VIDÉO qu'il
/// tient (`drm-memory-vram` d'amdgpu, ou `drm-resident-*` / `drm-total-*` des pilotes récents, hors
/// mémoire système). `None` : ce descripteur n'est pas un client DRM.
pub fn parse_fdinfo(text: &str) -> Option<(u64, String, u64)> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| Some(line.strip_prefix(name)?.strip_prefix(':')?.trim()))
    };
    let driver = field("drm-driver")?.to_owned();
    let client = field("drm-client-id")?.parse::<u64>().ok()?;
    let bytes = |value: &str| {
        let mut parts = value.split_whitespace();
        let amount = parts.next()?.parse::<u64>().ok()?;
        Some(match parts.next() {
            Some("KiB") => amount * 1024,
            Some("MiB") => amount * 1024 * 1024,
            Some("GiB") => amount * 1024 * 1024 * 1024,
            _ => amount,
        })
    };
    let vram = field("drm-memory-vram")
        .or_else(|| field("drm-resident-vram"))
        .or_else(|| field("drm-total-vram"))
        .and_then(bytes)
        .unwrap_or(0);
    Some((client, driver, vram))
}

/// La sortie de `nvidia-smi pmon -c 1 -s m` : la mémoire d'image (`fb`, en Mio) de CE processus.
pub fn parse_nvidia_pmon(text: &str, pid: u32) -> Option<u64> {
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .find_map(|line| {
            let mut columns = line.split_whitespace();
            let (_gpu, row_pid, _kind, fb) = (columns.next()?, columns.next()?, columns.next()?, columns.next()?);
            (row_pid.parse::<u32>().ok()? == pid).then(|| fb.parse::<u64>().ok())?
        })
        .map(|mib| mib * 1024 * 1024)
}

/// Les périphériques graphiques que le processus tient OUVERTS (`/dev/nvidia0`, `/dev/dri/renderD128`),
/// d'après les cibles de ses descripteurs — qui décode ou dessine sur quelle carte se lit là.
pub fn gpu_devices(targets: impl Iterator<Item = String>) -> Vec<String> {
    let mut names: Vec<String> = targets
        .filter_map(|target| {
            let name = target
                .strip_prefix("/dev/dri/")
                .or_else(|| target.strip_prefix("/dev/"))?;
            let wanted = name.starts_with("renderD")
                || name.starts_with("card")
                || (name.starts_with("nvidia") && name[6..].chars().all(|c| c.is_ascii_digit()) && name.len() > 6);
            wanted.then(|| name.to_owned())
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Le pilote d'un nœud DRM (`renderD128` → `amdgpu`), lu dans `/sys`.
fn drm_driver(node: &str) -> Option<String> {
    let link = std::fs::read_link(format!("/sys/class/drm/{node}/device/driver")).ok()?;
    Some(link.file_name()?.to_string_lossy().into_owned())
}

fn open_devices() -> Vec<String> {
    let targets = std::fs::read_dir("/proc/self/fd")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| std::fs::read_link(entry.path()).ok())
        .map(|target| target.to_string_lossy().into_owned());
    gpu_devices(targets)
        .into_iter()
        .map(|name| match drm_driver(&name) {
            Some(driver) => format!("{name} ({driver})"),
            None => name,
        })
        .collect()
}

/// La VRAM par `fdinfo` : un client DRM ne se compte qu'une fois (plusieurs descripteurs le partagent).
fn fdinfo_vram() -> Option<(u64, String)> {
    let mut clients: BTreeMap<(String, u64), u64> = BTreeMap::new();
    for entry in std::fs::read_dir("/proc/self/fdinfo").ok()?.flatten() {
        if let Some((client, driver, vram)) = std::fs::read_to_string(entry.path())
            .ok()
            .as_deref()
            .and_then(parse_fdinfo)
        {
            clients.insert((driver, client), vram);
        }
    }
    let driver = clients.keys().next()?.0.clone();
    Some((clients.values().sum(), format!("fdinfo ({driver})")))
}

/// La VRAM chez NVIDIA : `nvidia-smi` (≈ 30 ms, hors du fil de l'interface).
fn nvidia_vram() -> Option<(u64, String)> {
    if !std::path::Path::new("/sys/module/nvidia").exists() {
        return None;
    }
    let output = std::process::Command::new("nvidia-smi")
        .args(["pmon", "-c", "1", "-s", "m"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    Some((parse_nvidia_pmon(&text, std::process::id())?, "nvidia-smi".to_owned()))
}

pub fn sample() -> MemorySample {
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_default();
    let mut process = parse_smaps_rollup(&read("/proc/self/smaps_rollup"));
    (process.peak, process.threads) = parse_status(&read("/proc/self/status"));
    // Les deux sources s'additionnent sur un poste à deux cartes (dessin NVIDIA, décodage VA-API AMD).
    let sources: Vec<(u64, String)> = [nvidia_vram(), fdinfo_vram().filter(|(bytes, _)| *bytes > 0)]
        .into_iter()
        .flatten()
        .collect();
    let gpu = GpuMemory {
        vram: (!sources.is_empty()).then(|| sources.iter().map(|(bytes, _)| bytes).sum()),
        source: sources
            .iter()
            .map(|(_, source)| source.as_str())
            .collect::<Vec<_>>()
            .join(" + "),
        devices: open_devices(),
    };
    MemorySample { process, gpu }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROLLUP: &str = "560685938000-7fffe2031000 ---p 00000000 00:00 0    [rollup]\n\
        Rss:              512000 kB\nPss:              420000 kB\nPss_Dirty:        300000 kB\n\
        Pss_Anon:         290000 kB\nPss_File:         120000 kB\nPss_Shmem:         10000 kB\n\
        Shared_Clean:     100000 kB\nShared_Dirty:       2000 kB\nPrivate_Clean:     60000 kB\n\
        Private_Dirty:    350000 kB\nSwap:                 16 kB\nSwapPss:              0 kB\n";

    #[test]
    fn the_rollup_gives_resident_proportional_private_and_shared() {
        let memory = parse_smaps_rollup(ROLLUP);
        assert_eq!(memory.resident, Some(512_000 * 1024));
        assert_eq!(memory.proportional, Some(420_000 * 1024));
        assert_eq!(memory.private, Some(410_000 * 1024));
        assert_eq!(memory.shared, Some(102_000 * 1024));
        assert_eq!(memory.anonymous, Some(290_000 * 1024));
        assert_eq!(memory.file_backed, Some(120_000 * 1024));
        assert_eq!(memory.swap, Some(16 * 1024));
        // `Pss` ne se confond pas avec `Pss_Anon`, ni `Swap` avec `SwapPss`.
        assert_eq!(parse_smaps_rollup("").resident, None);
    }

    #[test]
    fn the_status_gives_the_peak_and_the_threads() {
        let status = "Name:\ttentacle-gpui\nVmHWM:\t  620000 kB\nVmRSS:\t  512000 kB\nThreads:\t48\n";
        assert_eq!(parse_status(status), (Some(620_000 * 1024), Some(48)));
        assert_eq!(parse_status(""), (None, None));
    }

    #[test]
    fn a_drm_descriptor_says_its_client_and_its_video_memory() {
        let amd = "pos:\t0\nflags:\t02100002\ndrm-driver:\tamdgpu\ndrm-client-id:\t42\n\
                   drm-pdev:\t0000:0d:00.0\ndrm-memory-vram:\t131072 KiB\ndrm-memory-gtt:\t2048 KiB\n";
        assert_eq!(parse_fdinfo(amd), Some((42, "amdgpu".to_owned(), 131_072 * 1024)));
        let recent = "drm-driver:\txe\ndrm-client-id:\t7\ndrm-total-vram:\t64 MiB\n";
        assert_eq!(parse_fdinfo(recent), Some((7, "xe".to_owned(), 64 * 1024 * 1024)));
        // Un descripteur ordinaire n'est pas un client DRM.
        assert_eq!(parse_fdinfo("pos:\t0\nflags:\t02\n"), None);
    }

    #[test]
    fn nvidia_smi_gives_the_frame_buffer_of_this_process_only() {
        let pmon = "# gpu         pid   type     fb   ccpm    command \n\
                    # Idx           #    C/G     MB     MB    name \n\
                    \x20   0       4343   C+G    273      0    kwin_wayland   \n\
                    \x20   0      77120     G    412      0    tentacle-gpui  \n";
        assert_eq!(parse_nvidia_pmon(pmon, 77120), Some(412 * 1024 * 1024));
        assert_eq!(parse_nvidia_pmon(pmon, 1), None);
        // Un processus sans mémoire lue (« - ») ne donne rien.
        assert_eq!(parse_nvidia_pmon("    0   12   G   -   -   x\n", 12), None);
    }

    #[test]
    fn open_gpu_devices_are_named_once() {
        let targets = [
            "/dev/nvidia0",
            "/dev/nvidiactl",
            "/dev/nvidia0",
            "/dev/dri/renderD128",
            "/dev/null",
            "socket:[1234]",
            "/dev/nvidia-uvm",
        ];
        assert_eq!(
            gpu_devices(targets.into_iter().map(str::to_owned)),
            ["nvidia0", "renderD128"]
        );
    }
}
