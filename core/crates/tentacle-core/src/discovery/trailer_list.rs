//! Les règles de LISTE des bandes-annonces — portage à l'identique de
//! `packages/shared/src/trailers/trailerList.ts` : ce qu'un libellé dit d'une
//! vidéo (bande-annonce, teaser, bonus ; doublée, sous-titrée ; son rang), et
//! l'identifiant YouTube d'une adresse (`trailer_youtube_id.rs`). Avec un
//! serveur, c'est LUI qui les applique ; en connexion directe, le cœur
//! (`trailer_library`). Parité : `core/parity/discovery/trailerList*.cases.json`.
//!
//! Aucune expression régulière : chaque motif de la source est une liste de
//! mots cherchée dans le libellé « ramené à des mots ».

use unicode_normalization::UnicodeNormalization;

pub use super::trailer_youtube_id::parse_youtube_id;

/// Le libellé ramené à des mots (`nameWords`) : minuscules, sans accents,
/// ponctuation → espaces, un espace de garde à chaque bout.
pub fn name_words(name: Option<&str>) -> String {
    let plain: String = name
        .unwrap_or("")
        .to_lowercase()
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect();
    let mut words = String::with_capacity(plain.len() + 2);
    words.push(' ');
    for c in plain.chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            words.push(c);
        } else if !words.ends_with(' ') {
            words.push(' ');
        }
    }
    if !words.ends_with(' ') || words.len() == 1 {
        words.push(' ');
    }
    words
}

/// Le libellé porte-t-il l'un de ces mots (entiers) ?
fn has_any(words: &str, list: &[&str]) -> bool {
    list.iter().any(|word| words.contains(&format!(" {word} ")))
}

/// Sous-titres FRANÇAIS : VOST, VOSTFR, « VO STFR », « sous-titré »…
const FRENCH_SUBTITLE_WORDS: &[&str] = &[
    "vost",
    "vostf",
    "vostfr",
    "vo st",
    "vo stfr",
    "v o st",
    "v o st fr",
    "v o stfr",
    "stfr",
];
/// Version ORIGINALE dite.
const ORIGINAL_WORDS: &[&str] = &["vo", "v o", "version originale", "original version"];
const FRENCH_KEYWORDS: &[&str] = &[
    "vf",
    "vff",
    "vfq",
    "vfi",
    "version francaise",
    "francais",
    "french",
    "truefrench",
];
const ENGLISH_KEYWORDS: &[&str] = &["english", "official trailer", "us trailer", "uk trailer"];

fn french_subtitle_mark(words: &str) -> bool {
    has_any(words, FRENCH_SUBTITLE_WORDS) || words.contains("sous titr")
}

fn subtitle_mark(words: &str) -> bool {
    words.contains("subtitled") || words.contains("subbed")
}

/// Le libellé dit-il « sous-titré » (`hasSubtitleMark`) ?
pub fn has_subtitle_mark(name: Option<&str>) -> bool {
    let words = name_words(name);
    french_subtitle_mark(&words) || subtitle_mark(&words)
}

/// Ce qu'une vidéo est pour la langue visée (`TrailerLangFit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LangFit {
    Dubbed,
    Subtitled,
    Other,
}

/// `slice(0, 2).toLowerCase()` d'un code de langue.
fn two_letters(lang: &str) -> String {
    lang.chars().take(2).collect::<String>().to_lowercase()
}

/// La vidéo face à la langue `lang` (`trailerLangFit`) : le LIBELLÉ passe avant
/// le code ISO (`tagged`), qui n'est cru qu'à défaut de marque.
pub fn trailer_lang_fit(name: Option<&str>, tagged: Option<&str>, lang: Option<&str>) -> LangFit {
    let code = two_letters(lang.unwrap_or(""));
    if code.is_empty() {
        return LangFit::Other;
    }
    let words = name_words(name);
    let tagged = tagged.filter(|tag| !tag.is_empty()).map(two_letters);
    let fit = |matches: bool, fit| if matches { fit } else { LangFit::Other };
    if french_subtitle_mark(&words) {
        return fit(code == "fr", LangFit::Subtitled);
    }
    if subtitle_mark(&words) {
        return fit(tagged.as_ref().is_none_or(|tag| *tag == code), LangFit::Subtitled);
    }
    if has_any(&words, ORIGINAL_WORDS) {
        return LangFit::Other;
    }
    if let Some(tag) = tagged {
        return fit(tag == code, LangFit::Dubbed);
    }
    let keywords = match code.as_str() {
        "fr" => FRENCH_KEYWORDS,
        "en" => ENGLISH_KEYWORDS,
        _ => &[],
    };
    fit(has_any(&words, keywords), LangFit::Dubbed)
}

/// Un bonus dit par son libellé (`EXTRA_NAME`, pluriels dépliés) : il l'emporte
/// sur le type que la source donne.
const EXTRA_WORDS: &[&str] = &[
    "featurette",
    "featurettes",
    "behind the scene",
    "behind the scenes",
    "making of",
    "coulisses",
    "interview",
    "interviews",
    "entretien",
    "entretiens",
    "bloopers",
    "gag reel",
    "b roll",
    "betisier",
    "betisiers",
    "clip",
    "clips",
    "extrait",
    "extraits",
    "reaction",
    "reactions",
    "react",
    "reacts",
    "review",
    "reviews",
    "critique",
    "critiques",
    "recap",
    "resume",
    "explained",
    "explication",
    "analyse",
    "analysis",
    "breakdown",
    "easter egg",
    "easter eggs",
    "q a",
    "press conference",
    "conference de presse",
    "red carpet",
    "tapis rouge",
    "junket",
    "commentary",
    "commentaire",
    "podcast",
    "vlog",
    "unboxing",
    "opening credits",
    "generique",
    "soundtrack",
    "bande originale",
    "music video",
    "lyric",
    "lyrics",
    "fan made",
    "fanmade",
    "concept trailer",
    "parody",
    "parodie",
    "honest trailer",
    "honest trailers",
    "pitch meeting",
    "scene coupee",
    "scenes coupees",
    "deleted scene",
    "deleted scenes",
];

/// Ce qu'est une vidéo (`trailerKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailerKind {
    Trailer,
    Teaser,
    Other,
}

/// Le libellé sans les noms du titre (`wordsWithoutTitle`) : « The Interview -
/// Official Trailer » n'est pas une interview.
fn words_without_title(name: Option<&str>, title_names: &[String]) -> String {
    let mut words = name_words(name);
    for title in title_names {
        let plain = name_words(Some(title));
        let plain = plain.trim();
        if !plain.is_empty() {
            words = words.split(&format!(" {plain} ")).collect::<Vec<_>>().join(" ");
        }
    }
    words
}

/// Bande-annonce, teaser ou autre chose : un mot de bonus (hors noms du titre)
/// en fait TOUJOURS autre chose, « teaser » TOUJOURS un teaser ; sinon le type
/// de la source ; sans type (Jellyfin), le libellé seul, et une vidéo sans
/// mot-clé vaut bande-annonce.
pub fn trailer_kind(name: Option<&str>, kind: Option<&str>, title_names: &[String]) -> TrailerKind {
    let words = words_without_title(name, title_names);
    if has_any(&words, EXTRA_WORDS) {
        return TrailerKind::Other;
    }
    if words.contains(" teaser ") {
        return TrailerKind::Teaser;
    }
    let kind = kind.unwrap_or("").to_lowercase();
    match kind.as_str() {
        "trailer" => return TrailerKind::Trailer,
        "teaser" => return TrailerKind::Teaser,
        _ => {}
    }
    if has_any(&words, &["bande annonce", "trailer"]) || kind.is_empty() {
        TrailerKind::Trailer
    } else {
        TrailerKind::Other
    }
}

/// Une bande-annonce « finale » vient après les numérotées.
const FINAL_ORDINAL: f64 = 50.0;
const FINAL_WORDS: &[&str] = &[
    "final trailer",
    "finale trailer",
    "final bande annonce",
    "finale bande annonce",
    "bande annonce final",
    "bande annonce finale",
    "trailer final",
    "trailer finale",
];

/// Le numéro que `ORDINAL_RE` capture à partir de `rest` (ce qui suit le mot
/// « bande annonce », « trailer » ou « teaser ») : ses groupes facultatifs
/// essayés dans l'ordre de l'expression, le premier qui aboutit.
fn ordinal_after(rest: &str) -> Option<f64> {
    const OFFICIAL: &[&str] = &[" officielle", " officiel", " official", ""];
    const NUMBER: &[&str] = &[" n", " no", ""];
    for official in OFFICIAL {
        let Some(rest) = rest.strip_prefix(official) else {
            continue;
        };
        for number in NUMBER {
            let Some(rest) = rest.strip_prefix(number).and_then(|rest| rest.strip_prefix(' ')) else {
                continue;
            };
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count().min(2);
            // `\d{1,2}` gourmand, puis un espace : deux chiffres, sinon un seul.
            for taken in (1..=digits).rev() {
                if rest[taken..].starts_with(' ') {
                    return rest[..taken].parse().ok();
                }
            }
        }
    }
    None
}

/// Le rang d'une bande-annonce dans sa série (`trailerOrdinal`) : 1 pour la
/// principale, 2 pour « Trailer 2 », « Bande-annonce (2) »… ; une « finale »
/// après les numérotées. Un numéro de SAISON ne compte pas.
pub fn trailer_ordinal(name: Option<&str>) -> f64 {
    let words = name_words(name);
    let numbered = words.char_indices().find_map(|(at, _)| {
        [" bande annonce", " trailer", " teaser"]
            .iter()
            .find_map(|word| words[at..].strip_prefix(word).and_then(ordinal_after))
    });
    let value = numbered.unwrap_or(1.0);
    if has_any(&words, FINAL_WORDS) {
        return value.max(FINAL_ORDINAL);
    }
    if (1.0..=20.0).contains(&value) { value } else { 1.0 }
}
