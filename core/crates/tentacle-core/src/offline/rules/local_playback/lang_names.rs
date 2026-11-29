//! Noms de langues sans `Intl.DisplayNames`.
//!
//! Portage à l'identique de `playback/langNames.ts` (offline-core). Hermes
//! (l'app mobile) n'a pas `Intl.DisplayNames` : le menu des pistes du lecteur
//! local montrait « FRE — Forced ». Une table statique, français et anglais,
//! pour les langues de `LANGUAGE_CODE_GROUPS` et les régions les plus
//! courantes. Les chaînes reproduisent celles d'`Intl.DisplayNames`
//! (majuscule comprise).

use super::lang_subtags::primary_lang_subtag;
use crate::text::js_trim;

/// `(clé, français, anglais)`. Clé : sous-tag primaire ISO 639-1 (« fr »),
/// éventuellement suivi d'une région (« fr-BE ») ou d'une écriture (« zh-Hant »).
pub const LANGUAGE_NAMES: [(&str, &str, &str); 76] = [
    ("ja", "Japonais", "Japanese"),
    ("fr", "Français", "French"),
    ("en", "Anglais", "English"),
    ("de", "Allemand", "German"),
    ("es", "Espagnol", "Spanish"),
    ("it", "Italien", "Italian"),
    ("pt", "Portugais", "Portuguese"),
    ("ru", "Russe", "Russian"),
    ("zh", "Chinois", "Chinese"),
    ("ko", "Coréen", "Korean"),
    ("ar", "Arabe", "Arabic"),
    ("nl", "Néerlandais", "Dutch"),
    ("pl", "Polonais", "Polish"),
    ("cs", "Tchèque", "Czech"),
    ("hu", "Hongrois", "Hungarian"),
    ("ro", "Roumain", "Romanian"),
    ("el", "Grec", "Greek"),
    ("tr", "Turc", "Turkish"),
    ("he", "Hébreu", "Hebrew"),
    ("th", "Thaï", "Thai"),
    ("vi", "Vietnamien", "Vietnamese"),
    ("hi", "Hindi", "Hindi"),
    ("uk", "Ukrainien", "Ukrainian"),
    ("sv", "Suédois", "Swedish"),
    ("no", "Norvégien", "Norwegian"),
    ("da", "Danois", "Danish"),
    ("fi", "Finnois", "Finnish"),
    ("hr", "Croate", "Croatian"),
    ("sk", "Slovaque", "Slovak"),
    ("sr", "Serbe", "Serbian"),
    ("bg", "Bulgare", "Bulgarian"),
    ("sl", "Slovène", "Slovenian"),
    ("is", "Islandais", "Icelandic"),
    ("cy", "Gallois", "Welsh"),
    ("eu", "Basque", "Basque"),
    ("sq", "Albanais", "Albanian"),
    ("hy", "Arménien", "Armenian"),
    ("ka", "Géorgien", "Georgian"),
    ("mk", "Macédonien", "Macedonian"),
    ("ms", "Malais", "Malay"),
    ("my", "Birman", "Burmese"),
    ("fa", "Persan", "Persian"),
    ("bo", "Tibétain", "Tibetan"),
    ("la", "Latin", "Latin"),
    ("nb", "Norvégien bokmål", "Norwegian Bokmål"),
    ("nn", "Norvégien nynorsk", "Norwegian Nynorsk"),
    ("ta", "Tamoul", "Tamil"),
    ("te", "Télougou", "Telugu"),
    ("id", "Indonésien", "Indonesian"),
    ("ca", "Catalan", "Catalan"),
    ("lt", "Lituanien", "Lithuanian"),
    ("lv", "Letton", "Latvian"),
    ("et", "Estonien", "Estonian"),
    ("ml", "Malayalam", "Malayalam"),
    ("bn", "Bengali", "Bengali"),
    ("ur", "Ourdou", "Urdu"),
    ("tl", "Tagalog", "Tagalog"),
    ("sw", "Swahili", "Swahili"),
    ("af", "Afrikaans", "Afrikaans"),
    ("fr-BE", "Français (Belgique)", "French (Belgium)"),
    ("fr-CA", "Français (Canada)", "French (Canada)"),
    ("fr-CH", "Français (Suisse)", "French (Switzerland)"),
    ("pt-BR", "Portugais (Brésil)", "Portuguese (Brazil)"),
    ("pt-PT", "Portugais (Portugal)", "Portuguese (Portugal)"),
    ("en-GB", "Anglais (Royaume-Uni)", "English (United Kingdom)"),
    ("en-US", "Anglais (États-Unis)", "English (United States)"),
    ("en-AU", "Anglais (Australie)", "English (Australia)"),
    ("es-MX", "Espagnol (Mexique)", "Spanish (Mexico)"),
    ("es-419", "Espagnol (Amérique latine)", "Spanish (Latin America)"),
    ("zh-Hans", "Chinois (simplifié)", "Chinese (Simplified)"),
    ("zh-Hant", "Chinois (traditionnel)", "Chinese (Traditional)"),
    ("zh-CN", "Chinois (Chine)", "Chinese (China)"),
    ("zh-TW", "Chinois (Taïwan)", "Chinese (Taiwan)"),
    ("de-AT", "Allemand (Autriche)", "German (Austria)"),
    ("de-CH", "Allemand (Suisse)", "German (Switzerland)"),
    ("nl-BE", "Néerlandais (Belgique)", "Dutch (Belgium)"),
];

fn letters(part: &str, count: usize) -> bool {
    part.len() == count && part.bytes().all(|byte| byte.is_ascii_alphabetic())
}

/// « fre » → « Français » / « French » ; « fr-BE » → « Français (Belgique) » ;
/// « zh-Hant » → « Chinois (traditionnel) » ; une région inconnue retombe sur
/// la langue seule ; un code inconnu → `None`.
pub fn language_display_name(tag: Option<&str>, locale: &str) -> Option<&'static str> {
    let raw = tag.map(js_trim).filter(|raw| !raw.is_empty())?;
    let mut parts = raw.split(['-', '_']);
    let base = parts.next().filter(|base| !base.is_empty())?;
    let rest: Vec<&str> = parts.collect();
    let primary = primary_lang_subtag(Some(base)).unwrap_or_else(|| base.to_lowercase());
    let script = rest.iter().find(|part| letters(part, 4));
    let region = rest
        .iter()
        .find(|part| letters(part, 2) || (part.len() == 3 && part.bytes().all(|byte| byte.is_ascii_digit())));
    let french = locale.to_lowercase().starts_with("fr");

    let mut keys: Vec<String> = Vec::new();
    if let Some(script) = script {
        let (first, others) = script.split_at(1);
        keys.push(format!(
            "{primary}-{}{}",
            first.to_ascii_uppercase(),
            others.to_ascii_lowercase()
        ));
    }
    if let Some(region) = region {
        keys.push(format!("{primary}-{}", region.to_ascii_uppercase()));
    }
    keys.push(primary);
    keys.iter().find_map(|key| {
        let (_, fr, en) = LANGUAGE_NAMES.iter().find(|(known, _, _)| known == key)?;
        Some(if french { *fr } else { *en })
    })
}
