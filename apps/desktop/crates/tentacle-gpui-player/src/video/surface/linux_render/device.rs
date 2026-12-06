//! Les règles PURES du rendu : le PÉRIPHÉRIQUE EGL où mpv rend : la carte où GPUI dessine la page — mpv y rend,
//! GPUI y renvoie l'image ; sur un portable hybride, l'autre carte ferait traverser chaque image
//! deux fois le bus. Jamais un OpenGL LOGICIEL (llvmpipe) : mesuré le 6 déc. 2026, 135 ms de
//! processeur par image 960×540 et 4 cœurs pleins dans l'app, contre 15 ms par image 1080p et 74 %
//! d'un cœur pour le rendu logiciel de mpv — qui prend alors le relais (`worker.rs`).

/// Ce qu'EGL dit d'un périphérique.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DeviceInfo {
    /// `EGL_MESA_device_software` : llvmpipe.
    pub(super) software: bool,
    /// Le pilote propriétaire de NVIDIA (`EGL_NV_device_cuda`, ou son nom de fabricant).
    pub(super) nvidia: bool,
    /// `EGL_RENDERER_EXT` (Mesa récent) : vide quand EGL ne le dit pas.
    pub(super) renderer: String,
}

impl DeviceInfo {
    pub(super) fn label(&self) -> String {
        let kind = match (self.software, self.nvidia) {
            (true, _) => "logiciel",
            (_, true) => "NVIDIA",
            _ => "Mesa",
        };
        if self.renderer.is_empty() {
            kind.to_owned()
        } else {
            format!("{kind} · {}", self.renderer)
        }
    }
}

/// Le nom d'une carte sans sa parenthèse de pilote : « AMD Radeon RX 7900 XTX (RADV NAVI31) » →
/// « amd radeon rx 7900 xtx » (Vulkan et OpenGL ne disent pas la même parenthèse).
fn stem(name: &str) -> String {
    name.split(" (").next().unwrap_or(name).trim().to_lowercase()
}

/// Un rendu OpenGL de processeur, d'après son nom (`GL_RENDERER`) : la plateforme « surfaceless »
/// peut y tomber sans le dire.
pub(super) fn software_renderer(renderer: &str) -> bool {
    let name = renderer.to_lowercase();
    ["llvmpipe", "softpipe", "swrast", "lavapipe", "swiftshader"]
        .iter()
        .any(|soft| name.contains(soft))
}

/// Les périphériques MATÉRIELS à essayer, du meilleur au pire. `card` : la carte de la page (son nom
/// Vulkan, NVIDIA ou non), `None` si elle n'est pas connue.
pub(super) fn ranked(devices: &[DeviceInfo], card: Option<(&str, bool)>) -> Vec<usize> {
    let score = |device: &DeviceInfo| -> i32 {
        let mut score = 0;
        if let Some((name, nvidia)) = card {
            if device.nvidia == nvidia {
                score += 10;
            }
            let (name, renderer) = (stem(name), device.renderer.to_lowercase());
            if !name.is_empty() && renderer.contains(&name) {
                score += 5;
            }
        }
        score
    };
    let mut order: Vec<usize> = (0..devices.len()).filter(|&index| !devices[index].software).collect();
    // Tri stable : à score égal, l'ordre d'EGL.
    order.sort_by_key(|&index| std::cmp::Reverse(score(&devices[index])));
    order
}

/// Le rendu logiciel ne dépasse pas l'aire d'un 1080p (ratio tenu) : GPUI agrandit l'image.
pub(super) fn software_size(width: u32, height: u32) -> (u32, u32) {
    const MAX_AREA: f64 = 1920.0 * 1080.0;
    let area = f64::from(width) * f64::from(height);
    if area <= MAX_AREA {
        return (width, height);
    }
    let k = (MAX_AREA / area).sqrt();
    (
        ((f64::from(width) * k).round() as u32).max(2),
        ((f64::from(height) * k).round() as u32).max(2),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(software: bool, nvidia: bool, renderer: &str) -> DeviceInfo {
        DeviceInfo {
            software,
            nvidia,
            renderer: renderer.to_owned(),
        }
    }

    #[test]
    fn the_page_card_comes_first_and_software_never() {
        // Le poste de Damien : RTX 5090 (page) + circuit AMD + llvmpipe.
        let devices = [
            device(false, false, "AMD Radeon Graphics (radeonsi, raphael_mendocino)"),
            device(true, false, "llvmpipe (LLVM 21.1.5, 256 bits)"),
            device(false, true, ""),
        ];
        assert_eq!(ranked(&devices, Some(("NVIDIA GeForce RTX 5090", true))), [2, 0]);
        // Page forcée sur le circuit AMD : lui d'abord, la NVIDIA ensuite.
        let amd = Some(("AMD Radeon Graphics (RADV RAPHAEL_MENDOCINO)", false));
        assert_eq!(ranked(&devices, amd), [0, 2]);
    }

    #[test]
    fn two_cards_of_the_same_vendor_are_told_apart_by_their_name() {
        let devices = [
            device(false, false, "AMD Radeon Graphics (radeonsi, raphael_mendocino)"),
            device(false, false, "AMD Radeon RX 7900 XTX (radeonsi, navi31)"),
        ];
        let card = Some(("AMD Radeon RX 7900 XTX (RADV NAVI31)", false));
        assert_eq!(ranked(&devices, card)[0], 1);
    }

    #[test]
    fn without_a_known_card_the_order_of_egl_holds_hardware_first() {
        let devices = [
            device(true, false, "llvmpipe"),
            device(false, false, ""),
            device(false, true, ""),
        ];
        assert_eq!(ranked(&devices, None), [1, 2]);
        // Une machine virtuelle : llvmpipe seul n'est pas un choix (le rendu logiciel de mpv l'est).
        assert!(ranked(&[device(true, false, "llvmpipe")], None).is_empty());
        assert!(ranked(&[], None).is_empty());
    }

    #[test]
    fn a_software_opengl_is_told_by_its_name() {
        assert!(software_renderer("llvmpipe (LLVM 23.1.5, 256 bits)"));
        assert!(software_renderer("softpipe"));
        assert!(!software_renderer("NVIDIA GeForce RTX 5090/PCIe/SSE2"));
        assert!(!software_renderer(
            "AMD Radeon RX 7900 XTX (radeonsi, navi31, LLVM 19.1.7, DRM 3.61)"
        ));
    }

    #[test]
    fn a_device_says_what_it_is() {
        assert_eq!(device(false, true, "").label(), "NVIDIA");
        assert_eq!(device(true, false, "llvmpipe").label(), "logiciel · llvmpipe");
    }

    #[test]
    fn software_rendering_stays_within_the_area_of_a_1080p() {
        assert_eq!(software_size(1920, 1080), (1920, 1080));
        assert_eq!(software_size(1280, 720), (1280, 720));
        assert_eq!(software_size(3840, 2160), (1920, 1080));
        let (w, h) = software_size(3440, 1440);
        assert!(w * h <= 1920 * 1080 + 4000, "{w}×{h}");
        assert!((f64::from(w) / f64::from(h) - 3440.0 / 1440.0).abs() < 0.01);
    }
}
