//! Le nom d'un side-car de sous-titres, `media/<item>/subs/<index>-<lang>.<ext>`,
//! dit tout ce que le lecteur doit savoir : l'index Jellyfin d'origine, la
//! langue, et les drapeaux forcé / malentendants. Aucune base à consulter.
//!
//! Portage à l'identique de `playback/sideCarNames.ts` (offline-core).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineParsedSideCar {
    /// Index Jellyfin d'origine (celui du nom de fichier).
    pub jf_index: f64,
    pub lang: String,
    pub forced: bool,
    pub sdh: bool,
    pub format: String,
}

/// `3-fre-forced.srt` → index 3, français, forcé. Le gabarit :
/// `^(\d+)-([a-z0-9-]+)\.(srt|ass|vtt)$`, sans égard à la casse.
pub fn parse_side_car_file_name(file_name: &str) -> Option<OfflineParsedSideCar> {
    let digits = file_name.bytes().take_while(u8::is_ascii_digit).count();
    let (index, rest) = file_name.split_at(digits);
    let (name, extension) = rest.strip_prefix('-')?.rsplit_once('.')?;
    let plain = !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    let format = extension.to_ascii_lowercase();
    if index.is_empty() || !plain || !["srt", "ass", "vtt"].contains(&format.as_str()) {
        return None;
    }
    let mut parts = name.split('-');
    let lang = parts.next().unwrap_or("und").to_owned();
    let suffixes: Vec<String> = parts.map(str::to_lowercase).collect();
    Some(OfflineParsedSideCar {
        // `Number("…")` d'une suite de chiffres : le flottant le plus proche.
        jf_index: index.parse().unwrap_or(f64::INFINITY),
        lang,
        forced: suffixes.iter().any(|suffix| suffix == "forced"),
        sdh: suffixes.iter().any(|suffix| suffix == "sdh"),
        format,
    })
}
