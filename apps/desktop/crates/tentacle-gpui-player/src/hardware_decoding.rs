//! Le DÉCODAGE MATÉRIEL, réglage de l'APPAREIL (`lib/hardwareDecoding.ts` de la référence) : c'est
//! son matériel qui décide, pas le compte. Trois choix — « auto » (la liste du système : l'import
//! direct, puis la copie, jamais le logiciel sans le dire), « copie mémoire » (plus aucun partage de
//! trame entre pilotes, une copie par image), « logiciel » — appliqués à la lecture SUIVANTE, sans
//! relance. Et le décodeur RÉELLEMENT employé à la dernière lecture (`hwdec-current` : mpv retombe
//! en logiciel en silence quand le matériel ne sait pas lire le flux), gardé parce que le réglage
//! se consulte APRÈS la lecture. Les clés de stockage sont celles du web (`tentacle_hw_decode`,
//! `tentacle_hw_decode_active`) : elles traversent, elles ne se renomment jamais.
//! L'API publique sert l'écran Réglages › Lecture (zone `comptes`).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use gpui::App;
use tentacle_gpui_kit::device;

const KEY: &str = "tentacle_hw_decode";
const ACTIVE_KEY: &str = "tentacle_hw_decode_active";

/// Le choix de l'appareil.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HardwareDecoding {
    #[default]
    Auto,
    Copy,
    Off,
}

impl HardwareDecoding {
    fn from_stored(raw: Option<&str>) -> Self {
        match raw {
            Some("copy") => Self::Copy,
            Some("off") => Self::Off,
            _ => Self::Auto,
        }
    }

    fn stored(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Copy => "copy",
            Self::Off => "off",
        }
    }
}

/// Le choix lu à l'installation, puis tenu à jour : les options de mpv (`video/options.rs`) le
/// lisent sans contexte, au moment où un cœur naît.
static CHOICE: AtomicU8 = AtomicU8::new(0);
/// Le dernier décodeur gardé, pour ne pas réécrire la même valeur à chaque pas du lecteur.
static REMEMBERED: Mutex<Option<String>> = Mutex::new(None);

fn encode(choice: HardwareDecoding) -> u8 {
    match choice {
        HardwareDecoding::Auto => 0,
        HardwareDecoding::Copy => 1,
        HardwareDecoding::Off => 2,
    }
}

fn current() -> HardwareDecoding {
    match CHOICE.load(Ordering::Relaxed) {
        1 => HardwareDecoding::Copy,
        2 => HardwareDecoding::Off,
        _ => HardwareDecoding::Auto,
    }
}

/// À l'installation du lecteur : le choix gardé par l'appareil.
pub(crate) fn install(cx: &App) {
    let choice = HardwareDecoding::from_stored(device::get(KEY, cx).as_deref());
    CHOICE.store(encode(choice), Ordering::Relaxed);
}

/// `hardwareDecodingChoice`.
pub fn hwdec_choice(cx: &App) -> HardwareDecoding {
    HardwareDecoding::from_stored(device::get(KEY, cx).as_deref())
}

/// `setHardwareDecoding` : pris à la prochaine lecture.
pub fn set_hwdec_choice(choice: HardwareDecoding, cx: &App) {
    device::set(KEY, choice.stored(), cx);
    CHOICE.store(encode(choice), Ordering::Relaxed);
}

/// `activeDecoder` : le décodeur de la dernière lecture (`no` : le processeur) ; `None` tant
/// qu'aucune lecture n'a eu lieu sur cet appareil.
pub fn last_active_decoder(cx: &App) -> Option<String> {
    device::get(ACTIVE_KEY, cx).filter(|value| !value.is_empty())
}

/// `decoderIsSoftware` : mpv rend `no` quand c'est le processeur qui décode.
pub fn decoder_is_software(value: Option<&str>) -> bool {
    matches!(value, Some("no" | ""))
}

/// `rememberActiveDecoder` : le décodeur qu'une lecture vient de prendre.
pub(crate) fn remember_active_decoder(value: &str, cx: &App) {
    if value.is_empty() {
        return;
    }
    let mut remembered = REMEMBERED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if remembered.as_deref() == Some(value) {
        return;
    }
    *remembered = Some(value.to_owned());
    device::set(ACTIVE_KEY, value, cx);
}

/// `mpvHwdecValue` : la valeur de l'option `hwdec` de mpv pour le choix en cours. macOS n'a qu'UN
/// décodeur (`videotoolbox`), deux chemins de remise de la trame : sa liste lui est propre.
///
/// « Copie mémoire » : les noms de mpv sont `auto-copy-safe` et `<décodeur>-copy` — l'ancien
/// `auto-safe-copy` n'en était pas un, et mpv décodait alors en LOGICIEL sans le dire.
pub(crate) fn mpv_hwdec_value() -> &'static str {
    match current() {
        HardwareDecoding::Off => "no",
        HardwareDecoding::Copy if cfg!(target_os = "macos") => "videotoolbox-copy",
        HardwareDecoding::Copy if cfg!(target_os = "linux") => "vulkan-copy,vaapi-copy,auto-copy-safe",
        HardwareDecoding::Copy => "auto-copy-safe",
        HardwareDecoding::Auto if cfg!(target_os = "macos") => "videotoolbox,videotoolbox-copy",
        HardwareDecoding::Auto if cfg!(target_os = "linux") => linux_list(page_card_is_nvidia()),
        HardwareDecoding::Auto => "auto-safe",
    }
}

/// La carte de la page est-elle servie par le pilote NVIDIA (`video/gpu_choice.rs`) ? `None` :
/// pas encore connue (aucune fenêtre), ou hors Linux.
fn page_card_is_nvidia() -> Option<bool> {
    #[cfg(target_os = "linux")]
    return crate::video::gpu_choice::nvidia();
    #[cfg(not(target_os = "linux"))]
    None
}

/// Linux : le décodage VULKAN d'abord — il décode sur le périphérique même où mpv dessine (la
/// carte de la page), la trame ne quitte jamais sa mémoire vidéo : H.264, HEVC, AV1 et VP9 chez
/// NVIDIA comme chez AMD (RADV), prouvé au banc `mem` le 3 déc. 2026. Ensuite :
/// - pilote NVIDIA : RIEN d'autre. Il n'a pas de VA-API à lui : celle que mpv trouvait était
///   `nvidia-vaapi-driver` (NVDEC derrière VA-API, quand il est installé) — un second contexte de
///   décodage, les images repassées par dmabuf : pour un VP9 4K, 786 Mo résidents et 1 738 Mo de
///   mémoire vidéo, contre 417 et 524 par Vulkan. Un codec que le décodage Vulkan ne prend pas
///   (MPEG-2, VC-1, MPEG-4) se décode en logiciel, et cela se DIT (`hwdec-current` = `no`,
///   Réglages › Lecture) ;
/// - AMD, Intel : VA-API, que mpv ouvre sur la carte du compositeur — celle de la page ;
/// - carte inconnue : la liste d'avant, la sélection sûre de mpv en dernier.
fn linux_list(nvidia: Option<bool>) -> &'static str {
    match nvidia {
        Some(true) => "vulkan",
        Some(false) => "vulkan,vaapi",
        None => "vulkan,vaapi,auto-safe",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_stored_value_is_auto() {
        assert_eq!(HardwareDecoding::from_stored(None), HardwareDecoding::Auto);
        assert_eq!(HardwareDecoding::from_stored(Some("copy")), HardwareDecoding::Copy);
        assert_eq!(HardwareDecoding::from_stored(Some("off")), HardwareDecoding::Off);
        assert_eq!(HardwareDecoding::from_stored(Some("COPY")), HardwareDecoding::Auto);
    }

    #[test]
    fn linux_decodes_on_the_page_card_and_never_through_a_copy() {
        assert_eq!(linux_list(Some(true)), "vulkan");
        // Hors NVIDIA, VA-API suit le décodage Vulkan ; jamais une copie quand le direct marche.
        assert_eq!(linux_list(Some(false)), "vulkan,vaapi");
        assert!(linux_list(None).starts_with("vulkan,"));
        for list in [linux_list(Some(true)), linux_list(Some(false)), linux_list(None)] {
            assert!(!list.contains("copy"), "{list}");
        }
    }

    #[test]
    fn only_no_means_the_processor() {
        assert!(decoder_is_software(Some("no")));
        assert!(!decoder_is_software(Some("d3d11va")));
        assert!(!decoder_is_software(None));
    }
}
