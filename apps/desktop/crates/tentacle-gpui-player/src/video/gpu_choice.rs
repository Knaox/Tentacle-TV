//! La CARTE de la lecture (Linux) : mpv dessine ET décode sur la carte où GPUI dessine la page —
//! les images décodées ne quittent jamais sa mémoire vidéo.
//!
//! Sans rien dire, chacun choisit seul : GPUI prend la carte du compositeur (`gpui-pre-wgpu`,
//! `sort_adapters`), libplacebo la carte « discrète ». Sur un poste à une carte, ou quand l'écran
//! est branché sur la carte discrète, ce sont les mêmes ; ailleurs (un portable hybride, l'écran
//! sur le circuit intégré), mpv prendrait la seconde carte. Le lecteur lit donc la carte de GPUI
//! (`Window::gpu_specs`, le nom Vulkan de l'adaptateur) et la donne à mpv (`vulkan-device`). mpv
//! VALIDE ce nom à la pose (il énumère les cartes) : un nom qu'il ne connaît pas est refusé, et il
//! garde son choix d'office — jamais une lecture sans image.
//!
//! Éprouvé le 3 déc. 2026 sur un poste RTX 5090 + iGPU AMD : page sur la NVIDIA, mpv sur la
//! NVIDIA ; page forcée sur l'iGPU (`ZED_DEVICE_ID`), mpv sur l'iGPU — HEVC, AV1, VP9 4K 10 bits et
//! H.264 décodés par Vulkan Video (RADV), images dans sa mémoire vidéo, la NVIDIA intacte.
//!
//! La liste du décodage en découle (`hardware_decoding.rs`) : le décodage Vulkan d'abord (il décode
//! sur le périphérique même où mpv dessine) ; VA-API seulement hors NVIDIA — mpv l'ouvre sur la
//! carte du compositeur, celle de la page.

use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Card {
    /// Le nom Vulkan de l'adaptateur (`VkPhysicalDeviceProperties::deviceName`).
    name: String,
    /// Le pilote propriétaire de NVIDIA (`driverName` : « NVIDIA »).
    nvidia: bool,
}

static CARD: OnceLock<Option<Card>> = OnceLock::new();

/// À la naissance du premier lecteur, sur le fil de l'interface : la carte de la fenêtre.
pub(crate) fn remember(window: &gpui::Window) {
    CARD.get_or_init(|| {
        let card = window
            .gpu_specs()
            .and_then(|specs| card_of(&specs.device_name, &specs.driver_name, specs.is_software_emulated));
        match &card {
            Some(card) => eprintln!("[lecteur] carte de la lecture : {} (celle de la page)", card.name),
            None => eprintln!("[lecteur] carte de la page inconnue : mpv choisit la sienne"),
        }
        card
    });
}

/// Une carte que mpv peut reprendre : nommée, matérielle. Un rendu logiciel (llvmpipe) ou un
/// adaptateur sans pilote dit (le repli OpenGL de GPUI) ne s'impose pas à mpv.
fn card_of(name: &str, driver: &str, software: bool) -> Option<Card> {
    if software || name.trim().is_empty() || driver.trim().is_empty() {
        return None;
    }
    Some(Card {
        name: name.to_owned(),
        nvidia: driver.eq_ignore_ascii_case("nvidia"),
    })
}

/// La carte de la page est-elle servie par le pilote NVIDIA ? `None` : pas encore connue.
pub(crate) fn nvidia() -> Option<bool> {
    CARD.get().and_then(Option::as_ref).map(|card| card.nvidia)
}

/// La carte de la page : son nom Vulkan et son pilote (NVIDIA ou non) — X11 : le périphérique EGL
/// où mpv rend (`surface/linux_render/device.rs`).
pub(crate) fn card() -> Option<(&'static str, bool)> {
    CARD.get()?.as_ref().map(|card| (card.name.as_str(), card.nvidia))
}

/// `vulkan-device` pour mpv : la carte de la page — seulement s'il y a un CHOIX (plusieurs cartes).
/// Sur un poste à une carte, rien : mpv n'a pas à valider un nom (il crée une instance Vulkan pour
/// cela, à chaque cœur).
pub(crate) fn mpv_device() -> Option<&'static str> {
    let card = CARD.get()?.as_ref()?;
    (render_nodes() >= 2).then_some(card.name.as_str())
}

/// Le nombre de cartes du poste : ses nœuds de rendu DRM (`/sys/class/drm/renderD*`).
fn render_nodes() -> usize {
    std::fs::read_dir("/sys/class/drm").map_or(0, |entries| {
        entries
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("renderD"))
            .count()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hardware_card_is_taken_with_its_vendor() {
        let nvidia = card_of("NVIDIA GeForce RTX 5090", "NVIDIA", false).expect("une carte");
        assert!(nvidia.nvidia);
        let amd = card_of("AMD Radeon Graphics (RADV RAPHAEL_MENDOCINO)", "radv", false).expect("une carte");
        assert!(!amd.nvidia);
        assert_eq!(amd.name, "AMD Radeon Graphics (RADV RAPHAEL_MENDOCINO)");
        // Le pilote libre de Mesa pour NVIDIA (NVK) n'est pas le pilote propriétaire.
        assert!(
            !card_of("NVIDIA GeForce RTX 3060 (NVK)", "NVK", false)
                .expect("une carte")
                .nvidia
        );
    }

    #[test]
    fn a_software_or_unnamed_adapter_is_never_forced_on_mpv() {
        assert_eq!(card_of("llvmpipe (LLVM 23.1.5, 256 bits)", "llvmpipe", true), None);
        assert_eq!(card_of("", "radv", false), None);
        // Le repli OpenGL de GPUI ne dit pas de pilote : son nom n'est pas un nom Vulkan.
        assert_eq!(card_of("Mesa Intel(R) UHD Graphics", "", false), None);
    }
}
