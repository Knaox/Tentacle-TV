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
/// Linux : le décodage VULKAN d'abord — il décode sur le périphérique même où mpv dessine, la trame
/// ne quitte jamais la carte. La chaîne du fork n'a pas NVDEC (VA-API et Vulkan seulement :
/// `packaging/linux/deps.sh`) : `nvdec` en tête échouait toujours, et VA-API ouvrait le PREMIER
/// GPU venu — sur un poste à deux cartes, l'iGPU AMD, d'où chaque image passait vers la carte
/// NVIDIA par la mémoire système. Mesuré au banc (mire 4K HDR10, RTX 5090 + iGPU AMD) : 852 → 553
/// Mo en lecture, première image 850 → 610 ms, HDR intact. Sans décodage Vulkan, VA-API.
pub(crate) fn mpv_hwdec_value() -> &'static str {
    match current() {
        HardwareDecoding::Off => "no",
        HardwareDecoding::Copy if cfg!(target_os = "macos") => "videotoolbox-copy",
        HardwareDecoding::Copy => "auto-safe-copy",
        HardwareDecoding::Auto if cfg!(target_os = "macos") => "videotoolbox,videotoolbox-copy",
        HardwareDecoding::Auto if cfg!(target_os = "linux") => "vulkan,vaapi,auto-safe",
        HardwareDecoding::Auto => "auto-safe",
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
    fn only_no_means_the_processor() {
        assert!(decoder_is_software(Some("no")));
        assert!(!decoder_is_software(Some("d3d11va")));
        assert!(!decoder_is_software(None));
    }
}
