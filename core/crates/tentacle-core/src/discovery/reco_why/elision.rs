//! L'ÉLISION et la CONTRACTION du français, posées APRÈS la traduction — portage de
//! `frenchElision.ts` : c'est le titre cité qui décide (« Du réalisateur d'Iron Man », « qu'Alien »,
//! « du Prestige » pour « de Le Prestige », « des Évadés » pour « de Les Évadés »). Seuls « de » et
//! « que » s'élident, devant une voyelle (accentuée comprise) ; ni le h ni le y.
//!
//! Les deux expressions du web se rejouent à la main (le cœur n'embarque pas `regex`), avec leur
//! règle : le séparateur qui précède le mot fait partie de la correspondance — une correspondance
//! qui vient de le consommer empêche la suivante de s'en servir.

const VOWELS: &str = "aeiouàâäæéèêëîïôöœùûüAEIOUÀÂÄÆÉÈÊËÎÏÔÖŒÙÛÜ";

/// `[\s(«"“]` : ce qui peut précéder le mot.
fn separates(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | '«' | '"' | '“')
}

/// Un passage global : à chaque position où `(^|séparateur)` tient, `rule` peut remplacer ce qui suit.
fn replace_all(text: &str, rule: impl Fn(&[char]) -> Option<(usize, String)>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    // Le début du texte non encore consommé : un séparateur avant lui ne compte plus.
    let mut consumed = 0;
    let mut index = 0;
    while index < chars.len() {
        let boundary = index == 0 || (index > consumed && separates(chars[index - 1]));
        if boundary && let Some((length, replacement)) = rule(&chars[index..]) {
            out.push_str(&replacement);
            index += length;
            consumed = index;
            continue;
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

fn starts_with(chars: &[char], word: &str) -> bool {
    let mut count = 0;
    for (index, expected) in word.chars().enumerate() {
        if chars.get(index) != Some(&expected) {
            return false;
        }
        count += 1;
    }
    count > 0
}

/// `CONTRACTION` : « de Le » → « du », « de Les » → « des » (et leurs capitales).
fn contraction(chars: &[char]) -> Option<(usize, String)> {
    let de = ["de ", "De "].into_iter().find(|de| starts_with(chars, de))?;
    let rest = &chars[3..];
    let article = ["Les ", "les ", "Le ", "le "]
        .into_iter()
        .find(|article| starts_with(rest, article))?;
    let plural = article.trim().eq_ignore_ascii_case("les");
    let word = match (de == "De ", plural) {
        (true, true) => "Des",
        (true, false) => "Du",
        (false, true) => "des",
        (false, false) => "du",
    };
    Some((3 + article.chars().count(), format!("{word} ")))
}

/// `ELISION` : « de », « que » devant une voyelle → « d' », « qu' ».
fn elision(chars: &[char]) -> Option<(usize, String)> {
    let (word, elided) = [("de ", "d'"), ("De ", "D'"), ("que ", "qu'"), ("Que ", "Qu'")]
        .into_iter()
        .find(|(word, _)| starts_with(chars, word))?;
    let length = word.chars().count();
    chars.get(length).filter(|next| VOWELS.contains(**next))?;
    Some((length, elided.to_owned()))
}

pub fn french_elision(text: &str) -> String {
    replace_all(&replace_all(text, contraction), elision)
}

/// `localeText` : la phrase finale dans la langue de l'interface — seul le français s'élide.
pub fn locale_text(text: &str, locale: Option<&str>) -> String {
    if locale.is_some_and(|locale| locale.to_lowercase().starts_with("fr")) {
        french_elision(text)
    } else {
        text.to_owned()
    }
}
