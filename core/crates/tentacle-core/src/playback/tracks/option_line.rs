//! La LIGNE d'une piste dans le panneau du lecteur du bureau (`trackLabel.ts` › `parseTrackLabel`,
//! `TrackSelector.tsx` › `TrackOption` de l'ancien web) : le nom d'abord, puis, à droite et en
//! encre discrète, la langue et le codec (« FR · AC3 ») — ils précisent, ils ne concurrencent pas
//! le nom. Portage à l'identique : le libellé de Jellyfin (`DisplayTitle`) coupé sur « - », un
//! dernier morceau de 2 à 8 lettres ou chiffres est un codec, la langue se lit dans le premier.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// La ligne d'une piste : le nom, et ce qui le précise (`None` : rien).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackTrackLine")]
pub struct TrackLine {
    pub title: String,
    #[ts(optional = nullable)]
    pub meta: Option<String>,
}

/// Les langues que l'ancien web reconnaît dans un libellé (`LANG_MAP`, dans son ordre : le
/// premier mot trouvé l'emporte). Une langue « indéterminée » ne se dit pas.
const LANG_MAP: &[(&str, &str)] = &[
    ("french", "FR"),
    ("français", "FR"),
    ("francais", "FR"),
    ("fre", "FR"),
    ("fra", "FR"),
    ("english", "EN"),
    ("anglais", "EN"),
    ("eng", "EN"),
    ("japanese", "JP"),
    ("japonais", "JP"),
    ("jpn", "JP"),
    ("german", "DE"),
    ("allemand", "DE"),
    ("ger", "DE"),
    ("deu", "DE"),
    ("spanish", "ES"),
    ("espagnol", "ES"),
    ("spa", "ES"),
    ("undetermined", ""),
    ("und", ""),
];

fn extract_lang(text: &str) -> Option<&'static str> {
    let lower = text.trim().to_lowercase();
    LANG_MAP
        .iter()
        .find(|(key, _)| lower.contains(key))
        .and_then(|(_, code)| (!code.is_empty()).then_some(*code))
}

/// `/^[A-Z0-9]{2,8}$/i`.
fn is_codec(part: &str) -> bool {
    (2..=8).contains(&part.chars().count()) && part.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Le nom, la langue et le codec d'un libellé (`parseTrackLabel`).
pub fn parse_track_label(raw: &str) -> (String, Option<&'static str>, Option<String>) {
    let parts: Vec<&str> = raw.split(" - ").collect();
    if parts.len() >= 2 {
        let last = parts[parts.len() - 1].trim();
        let codec = is_codec(last).then(|| last.to_owned());
        let kept = if codec.is_some() { parts.len() - 1 } else { parts.len() };
        return (parts[..kept].join(" - "), extract_lang(parts[0]), codec);
    }
    (raw.to_owned(), extract_lang(raw), None)
}

/// La ligne du panneau pour un libellé ; `None` sans libellé (l'écran dit « Piste N »).
pub fn track_line(label: Option<&str>) -> Option<TrackLine> {
    let (title, lang, codec) = parse_track_label(label?);
    let meta: Vec<&str> = [lang, codec.as_deref()].into_iter().flatten().collect();
    Some(TrackLine {
        title,
        meta: (!meta.is_empty()).then(|| meta.join(" · ")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(title: &str, meta: Option<&str>) -> Option<TrackLine> {
        Some(TrackLine {
            title: title.to_owned(),
            meta: meta.map(str::to_owned),
        })
    }

    #[test]
    fn the_name_first_then_language_and_codec() {
        assert_eq!(track_line(Some("French - AC3")), line("French", Some("FR · AC3")));
        // Le dernier morceau a la forme d'un codec (2 à 8 lettres) : il passe à droite, même un
        // drapeau — l'ancien web fait de même.
        assert_eq!(
            track_line(Some("French - Dolby Digital - 5.1 - Default")),
            line("French - Dolby Digital - 5.1", Some("FR · Default"))
        );
        assert_eq!(
            track_line(Some("English - SUBRIP - External")),
            line("English - SUBRIP", Some("EN · External"))
        );
        // Il n'en a pas la forme : tout reste dans le nom.
        assert_eq!(
            track_line(Some("Français - Dolby Digital+ - 5.1")),
            line("Français - Dolby Digital+ - 5.1", Some("FR"))
        );
        assert_eq!(track_line(Some("Anglais - SRT")), line("Anglais", Some("EN · SRT")));
    }

    #[test]
    fn a_label_without_dash_or_language_says_only_its_name() {
        assert_eq!(track_line(Some("Commentaire")), line("Commentaire", None));
        assert_eq!(
            track_line(Some("Undetermined - AAC")),
            line("Undetermined", Some("AAC"))
        );
        assert_eq!(track_line(Some("日本語")), line("日本語", None));
        assert_eq!(track_line(None), None);
    }

    #[test]
    fn the_first_known_word_wins_as_in_the_reference() {
        // « fre » est dans « Frequency » : l'ancien web le prend pour du français, à l'identique.
        assert_eq!(track_line(Some("Frequency")), line("Frequency", Some("FR")));
    }
}
