//! La langue d'une piste face à une préférence, et les VARIANTES d'une langue
//! (« fre-vff », « fre-vfq »).
//!
//! Portage à l'identique de `langMatches`, `parseVariant` et
//! `variantMatchesTitle` (`preferences.ts`, shared). Jellyfin rend des codes
//! disparates (ISO 639-1, 639-2/B et /T, noms en toutes lettres) : chaque
//! langue a son groupe d'alias.

/// ISO 639-1, ISO 639-2/B et /T, noms d'affichage.
const LANG_GROUPS: [&[&str]; 45] = [
    &["fr", "fre", "fra", "french", "français", "francais"],
    &["en", "eng", "english"],
    &["ja", "jp", "jpn", "jap", "japanese", "japonais"],
    &["de", "ger", "deu", "german", "allemand"],
    &["es", "spa", "spanish", "espagnol"],
    &["it", "ita", "italian", "italien"],
    &["pt", "por", "portuguese", "portugais"],
    &["ru", "rus", "russian", "russe"],
    &["ko", "kor", "korean", "coréen"],
    &["zh", "chi", "zho", "chinese", "chinois"],
    &["ar", "ara", "arabic", "arabe"],
    &["pl", "pol", "polish", "polonais"],
    &["nl", "dut", "nld", "dutch", "néerlandais"],
    &["cs", "cze", "ces", "czech", "tchèque"],
    &["hi", "hin", "hindi"],
    &["th", "tha", "thai"],
    &["sv", "swe", "swedish", "suédois"],
    &["no", "nor", "nob", "nno", "norwegian", "norvégien"],
    &["fi", "fin", "finnish", "finnois"],
    &["tr", "tur", "turkish", "turc"],
    &["hu", "hun", "hungarian", "hongrois"],
    &["ro", "ron", "rum", "romanian", "roumain"],
    &["el", "gre", "ell", "greek", "grec"],
    &["da", "dan", "danish", "danois"],
    &["he", "heb", "hebrew", "hébreu"],
    &["vi", "vie", "vietnamese", "vietnamien"],
    &["id", "ind", "indonesian", "indonésien"],
    &["ms", "may", "msa", "malay", "malais"],
    &["uk", "ukr", "ukrainian", "ukrainien"],
    &["bg", "bul", "bulgarian", "bulgare"],
    &["hr", "hrv", "croatian", "croate"],
    &["sr", "srp", "scc", "serbian", "serbe"],
    &["ca", "cat", "catalan"],
    &["ta", "tam", "tamil", "tamoul"],
    &["te", "tel", "telugu", "télougou"],
    &["fa", "per", "fas", "persian", "persan"],
    &["sk", "slo", "slk", "slovak", "slovaque"],
    &["sl", "slv", "slovenian", "slovène"],
    &["lt", "lit", "lithuanian", "lituanien"],
    &["lv", "lav", "latvian", "letton"],
    &["et", "est", "estonian", "estonien"],
    &["ml", "mal", "malayalam"],
    &["bn", "ben", "bengali"],
    &["ur", "urd", "urdu"],
    &["tl", "fil", "tagalog", "filipino"],
];

/// Le groupe d'un alias. La table d'origine est une `Map` remplie groupe après
/// groupe : un alias de deux groupes garderait le DERNIER (aucun aujourd'hui).
fn alias_group(alias: &str) -> Option<&'static [&'static str]> {
    LANG_GROUPS.iter().rev().find(|group| group.contains(&alias)).copied()
}

/// La langue d'une piste est-elle celle de la préférence ? Sans égard à la
/// casse ; une piste sans langue ne répond à aucune préférence.
pub fn lang_matches(track_lang: Option<&str>, pref_lang: &str) -> bool {
    let Some(track_lang) = track_lang.filter(|lang| !lang.is_empty()) else {
        return false;
    };
    let track = track_lang.to_lowercase();
    let pref = pref_lang.to_lowercase();
    track == pref || alias_group(&pref).is_some_and(|group| group.contains(&track.as_str()))
}

/// Sépare un code à variante : « fre-vff » → (« fre », « vff »), « jpn » → (« jpn », rien).
pub fn parse_variant(code: &str) -> (&str, Option<&str>) {
    match code.split_once('-') {
        Some((base, variant)) => (base, Some(variant)),
        None => (code, None),
    }
}

/// Les alias d'une variante : les titres de piste de Jellyfin disent parfois
/// le nom entier (« Français (France) ») plutôt que l'étiquette (« VFF »).
/// ⚠️ « vf  » finit par un blanc : « VF 5.1 » en est, « VFQ » non.
const VARIANT_ALIASES: [(&str, &[&str]); 4] = [
    ("vff", &["vff", "france", "français (france)", "french (france)", "vf "]),
    (
        "vfq",
        &[
            "vfq",
            "québec",
            "quebec",
            "québécois",
            "quebecois",
            "canada",
            "canadien",
            "français (canada)",
            "french (canada)",
        ],
    ),
    ("vfi", &["vfi", "international"]),
    ("vf", &["vf"]),
];

/// Le titre d'une piste dit-il cette variante ? Par ses alias ; une variante
/// inconnue se cherche telle quelle dans le titre.
pub fn variant_matches_title(title: Option<&str>, variant: &str) -> bool {
    let Some(title) = title.filter(|title| !title.is_empty()) else {
        return false;
    };
    let lower = title.to_lowercase();
    let variant = variant.to_lowercase();
    match VARIANT_ALIASES.iter().find(|(tag, _)| *tag == variant) {
        Some((_, aliases)) => aliases.iter().any(|alias| lower.contains(alias)),
        None => lower.contains(&variant),
    }
}
